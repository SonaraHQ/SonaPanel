#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{error::Error, fs, io::ErrorKind, path::PathBuf, time::Duration};

use keyring::Entry;
use reqwest::{Client, Method, StatusCode, Url, redirect::Policy};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Manager, State};

/// The passwords are in the Windows credential store under these names, one per node id. The page never receives them.
const NODE_PASSWORDS: &str = "SonaPanel";
const CONFIG_PASSWORDS: &str = "SonaPanel config";

#[derive(Serialize, Deserialize)]
struct Node {
	id: String,
	name: String,
	url: String,
}

/// What the page shows when a command fails
#[derive(Serialize)]
struct Failure(String);

impl<E: Error> From<E> for Failure {
	fn from(error: E) -> Self {
		Self(error.to_string())
	}
}

fn file(app: &AppHandle) -> Result<PathBuf, Failure> {
	Ok(app.path().app_config_dir()?.join("nodes.json"))
}

fn write(app: &AppHandle, nodes: &[Node]) -> Result<(), Failure> {
	let file = file(app)?;

	if let Some(folder) = file.parent() {
		fs::create_dir_all(folder)?;
	}

	let written = file.with_extension("tmp");
	fs::write(&written, serde_json::to_vec_pretty(nodes)?)?;
	fs::rename(written, file)?;

	Ok(())
}

#[tauri::command]
fn nodes(app: AppHandle) -> Result<Vec<Node>, Failure> {
	match fs::read(file(&app)?) {
		Ok(content) => Ok(serde_json::from_slice(&content)?),
		Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
		Err(error) => Err(error.into()),
	}
}

#[tauri::command]
fn save_node(app: AppHandle, mut node: Node, password: Option<String>, config_password: Option<String>) -> Result<Vec<Node>, Failure> {
	let url = Url::parse(&node.url)?;

	if !matches!(url.scheme(), "http" | "https") {
		return Err(Failure("The address must start with http:// or https://".to_owned()));
	}

	node.url = url.as_str().trim_end_matches('/').to_owned();

	let mut nodes = nodes(app.clone())?;

	for (store, password) in [(NODE_PASSWORDS, password), (CONFIG_PASSWORDS, config_password)] {
		if let Some(password) = password {
			Entry::new(store, &node.id)?.set_password(&password)?;
		}
	}

	if let Some(known) = nodes.iter_mut().find(|known| known.id == node.id) {
		*known = node;
	} else {
		nodes.push(node);
	}

	write(&app, &nodes)?;

	Ok(nodes)
}

#[tauri::command]
fn remove_node(app: AppHandle, id: &str) -> Result<Vec<Node>, Failure> {
	let mut nodes = nodes(app.clone())?;
	nodes.retain(|node| node.id != id);
	write(&app, &nodes)?;

	for store in [NODE_PASSWORDS, CONFIG_PASSWORDS] {
		match Entry::new(store, id)?.delete_credential() {
			Ok(()) | Err(keyring::Error::NoEntry) => {}
			Err(error) => return Err(error.into()),
		}
	}

	Ok(nodes)
}

#[tauri::command]
async fn read_config(app: AppHandle, client: State<'_, Client>, id: String) -> Result<Value, Failure> {
	ask(app, &client, &id, Method::GET, None).await
}

#[tauri::command]
async fn change_config(app: AppHandle, client: State<'_, Client>, id: String, changes: Value) -> Result<Value, Failure> {
	ask(app, &client, &id, Method::PATCH, Some(changes)).await
}

#[tauri::command]
async fn reset_config(app: AppHandle, client: State<'_, Client>, id: String) -> Result<Value, Failure> {
	ask(app, &client, &id, Method::DELETE, None).await
}

async fn ask(app: AppHandle, client: &Client, id: &str, method: Method, changes: Option<Value>) -> Result<Value, Failure> {
	let Some(node) = nodes(app)?.into_iter().find(|node| node.id == id) else {
		return Err(Failure("This node is not in the list any more".to_owned()));
	};

	let password = Entry::new(NODE_PASSWORDS, id)?.get_password()?;

	let config_password = match Entry::new(CONFIG_PASSWORDS, id)?.get_password() {
		Err(keyring::Error::NoEntry) => return Err(Failure("Add the config password of this node with \"Edit node\"".to_owned())),
		password => password?,
	};

	let mut request = client
		.request(method, format!("{}/v4/sonara/config", node.url))
		.header("Authorization", password.as_bytes())
		.header("Sonara-Config-Password", config_password.as_bytes());

	if let Some(changes) = changes {
		request = request.json(&changes);
	}

	let response = match request.send().await {
		Ok(response) => response,
		Err(error) if error.is_timeout() => return Err(Failure("The node did not answer within 10 seconds".to_owned())),
		Err(_) => return Err(Failure("Nothing answers at this address. Is the node running?".to_owned())),
	};

	match response.status() {
		StatusCode::OK => Ok(response.json().await?),
		StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED => Err(Failure("This node has no SonaraSrc, or a version before 1.5.0".to_owned())),
		status => {
			let answer: Value = response.json().await.unwrap_or_default();

			Err(Failure(match answer.get("message").and_then(Value::as_str) {
				Some(message) => message.to_owned(),
				None if matches!(status, StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) => "Wrong node password".to_owned(),
				None => format!("The node answered {status}"),
			}))
		}
	}
}

fn main() -> Result<(), Box<dyn Error>> {
	// Following a redirect could send the password to another server
	let client = Client::builder().timeout(Duration::from_secs(10)).redirect(Policy::none()).build()?;

	tauri::Builder::default()
		.manage(client)
		.invoke_handler(tauri::generate_handler![
			nodes,
			save_node,
			remove_node,
			read_config,
			change_config,
			reset_config
		])
		.run(tauri::generate_context!())?;

	Ok(())
}
