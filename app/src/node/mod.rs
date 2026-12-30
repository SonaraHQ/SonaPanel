//! The nodes of the user: their list on disk, their passwords in the system, and the requests they answer.

pub mod config;
pub mod fields;
pub mod stats;

use std::{env, error::Error, fs, io::ErrorKind, path::PathBuf, time::Duration};

use keyring::Entry;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use ureq::{
	Agent,
	http::{HeaderValue, Method, Request, StatusCode},
	tls::{RootCerts, TlsConfig, TlsProvider},
};

use self::{config::Config, stats::Stats};
use crate::text::{self, Text};

/// The passwords are in the credential store of the system under these names, one per node id
const NODE_PASSWORDS: &str = "SonaPanel";
const CONFIG_PASSWORDS: &str = "SonaPanel config";

#[derive(Serialize, Deserialize, Clone)]
pub struct Node {
	pub id: String,
	pub name: String,
	pub url: String,
}

#[derive(Clone, Debug)]
pub enum Failure {
	BadAddress,
	NoConfigPassword,
	NoSonaraSrc,
	Unreachable,
	Timeout,
	WrongNodePassword,
	WrongConfigPassword,
	ConfigClosed,
	/// The words of the system or of the node
	Other(String),
}

impl<E: Error> From<E> for Failure {
	fn from(error: E) -> Self {
		Self::Other(error.to_string())
	}
}

impl Failure {
	pub fn explain<'a>(&'a self, text: &Text) -> &'a str {
		match self {
			Self::BadAddress => text.bad_address,
			Self::NoConfigPassword => text.no_config_password,
			Self::NoSonaraSrc => text.no_sonara_src,
			Self::Unreachable => text.unreachable,
			Self::Timeout => text.timeout,
			Self::WrongNodePassword => text.wrong_node_password,
			Self::WrongConfigPassword => text.wrong_config_password,
			Self::ConfigClosed => text.config_closed,
			Self::Other(words) => words,
		}
	}
}

/// The folder of the app
pub struct Store {
	folder: PathBuf,
}

impl Store {
	pub fn open() -> Result<Self, env::VarError> {
		let settings = if cfg!(windows) {
			env::var("APPDATA")?.into()
		} else {
			env::var("XDG_CONFIG_HOME").map_or_else(|_| Ok(PathBuf::from(env::var("HOME")?).join(".config")), |folder| Ok(folder.into()))?
		};

		Ok(Self::at(settings.join("dev.sonarahq.sonapanel")))
	}

	pub fn at(folder: PathBuf) -> Self {
		Self { folder }
	}

	pub fn nodes(&self) -> Result<Vec<Node>, Failure> {
		match fs::read(self.folder.join("nodes.json")) {
			Ok(content) => Ok(serde_json::from_slice(&content)?),
			Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
			Err(error) => Err(error.into()),
		}
	}

	fn write(&self, nodes: &[Node]) -> Result<(), Failure> {
		fs::create_dir_all(&self.folder)?;

		let written = self.folder.join("nodes.tmp");
		fs::write(&written, serde_json::to_vec_pretty(nodes)?)?;
		fs::rename(written, self.folder.join("nodes.json"))?;

		Ok(())
	}

	/// An empty password keeps the one that is stored
	pub fn save(&self, node: Node, password: &str, config_password: &str) -> Result<Vec<Node>, Failure> {
		let mut nodes = self.nodes()?;

		for (store, password) in [(NODE_PASSWORDS, password), (CONFIG_PASSWORDS, config_password)] {
			if !password.is_empty() {
				Entry::new(store, &node.id)?.set_password(password)?;
			}
		}

		match nodes.iter_mut().find(|known| known.id == node.id) {
			Some(known) => *known = node,
			None => nodes.push(node),
		}

		self.write(&nodes)?;

		Ok(nodes)
	}

	pub fn remove(&self, id: &str) -> Result<Vec<Node>, Failure> {
		let mut nodes = self.nodes()?;
		nodes.retain(|node| node.id != id);
		self.write(&nodes)?;

		for store in [NODE_PASSWORDS, CONFIG_PASSWORDS] {
			match Entry::new(store, id)?.delete_credential() {
				Ok(()) | Err(keyring::Error::NoEntry) => {}
				Err(error) => return Err(error.into()),
			}
		}

		Ok(nodes)
	}

	/// The language chosen in the app, nothing when it was never changed
	pub fn language(&self) -> Option<&'static Text> {
		text::known(fs::read_to_string(self.folder.join("language")).ok()?.trim())
	}

	pub fn set_language(&self, code: &str) -> Result<(), Failure> {
		fs::create_dir_all(&self.folder)?;
		fs::write(self.folder.join("language"), code)?;

		Ok(())
	}
}

/// The address as it is kept, without the final slash
pub fn address(typed: &str) -> Result<String, Failure> {
	let typed = typed.trim().trim_end_matches('/');
	let uri: ureq::http::Uri = typed.parse().map_err(|_| Failure::BadAddress)?;

	match uri.scheme_str() {
		Some("http" | "https") if uri.query().is_none() => Ok(typed.to_owned()),
		_ => Err(Failure::BadAddress),
	}
}

/// The certificates are the ones the system trusts. Following a redirect could send the passwords to another server
pub fn agent() -> Agent {
	let tls = TlsConfig::builder()
		.provider(TlsProvider::NativeTls)
		.root_certs(RootCerts::PlatformVerifier)
		.build();

	Agent::config_builder()
		.tls_config(tls)
		.timeout_global(Some(Duration::from_secs(10)))
		.max_redirects(0)
		.http_status_as_error(false)
		.build()
		.into()
}

/// GET reads the config, PATCH changes it, DELETE goes back to application.yml. Each one answers the config
pub fn ask(agent: &Agent, node: &Node, method: Method, changes: Option<&Map<String, Value>>) -> Result<Config, Failure> {
	let password = Entry::new(NODE_PASSWORDS, &node.id)?.get_password()?;

	let config_password = match Entry::new(CONFIG_PASSWORDS, &node.id)?.get_password() {
		Err(keyring::Error::NoEntry) => return Err(Failure::NoConfigPassword),
		password => password?,
	};

	let request = Request::builder()
		.method(method)
		.uri(format!("{}/v4/sonara/config", node.url))
		.header("Authorization", HeaderValue::from_bytes(password.as_bytes())?)
		.header("Sonara-Config-Password", HeaderValue::from_bytes(config_password.as_bytes())?);

	let answer = match changes {
		Some(changes) => agent.run(request.header("Content-Type", "application/json").body(serde_json::to_string(changes)?)?),
		None => agent.run(request.body(())?),
	};

	let mut response = match answer {
		Ok(response) => response,
		Err(ureq::Error::Timeout(_)) => return Err(Failure::Timeout),
		Err(_) => return Err(Failure::Unreachable),
	};

	let status = response.status();

	if status == StatusCode::OK {
		return Ok(response.body_mut().read_json()?);
	}

	let answer: Value = response.body_mut().read_json().unwrap_or_default();

	// Lavalink refuses a password without a word, SonaraSrc says why
	Err(match (status, answer.get("message").and_then(Value::as_str)) {
		(StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED, _) => Failure::NoSonaraSrc,
		(StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN, None) => Failure::WrongNodePassword,
		(StatusCode::UNAUTHORIZED, Some(_)) => Failure::WrongConfigPassword,
		(StatusCode::FORBIDDEN, Some(_)) => Failure::ConfigClosed,
		(_, Some(message)) => Failure::Other(message.to_owned()),
		(status, None) => Failure::Other(status.to_string()),
	})
}

/// Any Lavalink node answers this one, with its own password only
pub fn ask_stats(agent: &Agent, node: &Node) -> Result<Stats, Failure> {
	let password = Entry::new(NODE_PASSWORDS, &node.id)?.get_password()?;

	let request = Request::builder()
		.uri(format!("{}/v4/stats", node.url))
		.header("Authorization", HeaderValue::from_bytes(password.as_bytes())?)
		.body(())?;

	let answer = agent.run(request).and_then(|mut response| match response.status() {
		StatusCode::OK => Ok(Ok(response.body_mut().read_json()?)),
		status => Ok(Err(status)),
	});

	match answer {
		Ok(Ok(stats)) => Ok(stats),
		Ok(Err(StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN)) => Err(Failure::WrongNodePassword),
		// The proxy in front of a node answers this while the node restarts
		Ok(Err(status)) if status.is_server_error() => Err(Failure::Unreachable),
		Ok(Err(status)) => Err(Failure::Other(status.to_string())),
		Err(ureq::Error::Timeout(_)) => Err(Failure::Timeout),
		Err(ureq::Error::Json(error)) => Err(error.into()),
		Err(_) => Err(Failure::Unreachable),
	}
}
