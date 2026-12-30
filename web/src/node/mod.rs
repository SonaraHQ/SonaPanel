/* The nodes of the panel, and the requests they answer */

pub mod config;
pub mod fields;
pub mod stats;

use std::{sync::Mutex, time::Duration};

use reqwest::{
	Certificate, Client, Method, StatusCode, Url,
	header::{AUTHORIZATION, HeaderValue},
	redirect::Policy,
};
use serde::Deserialize;
use serde_json::{Map, Value};
use webpki_root_certs::TLS_SERVER_ROOT_CERTS;

use self::{
	config::Config,
	stats::{Monitor, Stats},
};
use crate::{Site, text::Text};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
	pub name: String,
	url: String,
	password: String,
	/* Without it, the node only shows its metrics */
	#[serde(default)]
	config_password: String,
	#[serde(skip)]
	pub monitor: Mutex<Monitor>,
}

pub enum Failure {
	NoConfigPassword,
	NoSonaraSrc,
	Unreachable,
	Timeout,
	WrongNodePassword,
	WrongConfigPassword,
	ConfigClosed,
	/* The words of the node */
	Other(String),
}

impl Failure {
	pub fn explain<'a>(&'a self, text: &Text) -> &'a str {
		match self {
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

impl From<reqwest::Error> for Failure {
	fn from(error: reqwest::Error) -> Self {
		if error.is_timeout() {
			Self::Timeout
		} else if error.is_decode() {
			Self::NoSonaraSrc
		} else {
			Self::Unreachable
		}
	}
}

/* Following a redirect could send the passwords to another server.
The roots add to the ones of the system, because a small distribution may have none */
pub fn client() -> reqwest::Result<Client> {
	let roots: Vec<Certificate> = TLS_SERVER_ROOT_CERTS.iter().map(|root| Certificate::from_der(root)).collect::<Result<_, _>>()?;

	Client::builder()
		.redirect(Policy::none())
		.timeout(Duration::from_secs(10))
		.tls_certs_merge(roots)
		.build()
}

impl Node {
	pub fn check(&self) -> anyhow::Result<()> {
		let name = &self.name;

		let is_right = Url::parse(&self.url).is_ok_and(|url| ["http", "https"].contains(&url.scheme()) && url.query().is_none());

		if !is_right {
			anyhow::bail!("the url of the node \"{name}\" must start with http:// or https://");
		}

		if self.password.is_empty() {
			anyhow::bail!("the node \"{name}\" needs its password");
		}

		for password in [&self.password, &self.config_password] {
			if HeaderValue::from_bytes(password.as_bytes()).is_err() {
				anyhow::bail!("a password of the node \"{name}\" has a character that cannot be sent");
			}
		}

		Ok(())
	}

	pub fn address(&self) -> &str {
		self.url.trim_end_matches('/')
	}

	pub fn has_config(&self) -> bool {
		!self.config_password.is_empty()
	}

	/* Any Lavalink node answers this one, with its own password only */
	pub async fn ask_stats(&self, client: &Client) -> Result<Stats, Failure> {
		let response = client
			.get(format!("{}/v4/stats", self.address()))
			.header(AUTHORIZATION, self.password.as_bytes())
			.send()
			.await?;

		match response.status() {
			StatusCode::OK => Ok(response.json().await?),
			StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(Failure::WrongNodePassword),
			/* The proxy in front of a node answers this while the node restarts */
			status if status.is_server_error() => Err(Failure::Unreachable),
			status => Err(Failure::Other(status.to_string())),
		}
	}

	/* GET reads the config, PATCH changes it, DELETE goes back to application.yml. Each one answers the config */
	pub async fn ask(&self, client: &Client, method: Method, changes: Option<&Map<String, Value>>) -> Result<Config, Failure> {
		if !self.has_config() {
			return Err(Failure::NoConfigPassword);
		}

		let address = format!("{}/v4/sonara/config", self.address());

		let mut request = client
			.request(method, address)
			.header(AUTHORIZATION, self.password.as_bytes())
			.header("Sonara-Config-Password", self.config_password.as_bytes());

		if let Some(changes) = changes {
			request = request.json(changes);
		}

		let response = request.send().await?;
		let status = response.status();

		if status == StatusCode::OK {
			return Ok(response.json().await?);
		}

		let answer: Value = response.json().await.unwrap_or_default();

		/* Lavalink refuses a password without a word, SonaraSrc says why */
		Err(match (status, answer.get("message").and_then(Value::as_str)) {
			(StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED, _) => Failure::NoSonaraSrc,
			(StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN, None) => Failure::WrongNodePassword,
			(StatusCode::UNAUTHORIZED, Some(_)) => Failure::WrongConfigPassword,
			(StatusCode::FORBIDDEN, Some(_)) => Failure::ConfigClosed,
			(_, Some(message)) => Failure::Other(message.to_owned()),
			(status, None) => Failure::Other(status.to_string()),
		})
	}
}

impl Site {
	/* The first node of the page is the number 1 */
	pub fn node(&self, number: usize) -> Option<&Node> {
		self.nodes.get(number.checked_sub(1)?)
	}
}
