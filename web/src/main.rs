mod door;
mod node;
mod pages;
mod text;

use std::{env, fs, sync::Arc};

use anyhow::Context;
use axum::{
	Router, middleware,
	response::Redirect,
	routing::{get, post},
};
use reqwest::Client;
use serde::Deserialize;
use tokio::{net::TcpListener, signal, time::sleep};

use crate::{
	door::{Door, lock},
	node::Node,
	pages::{assets, routes},
};

/* sonapanel.toml */
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
	password: String,
	nodes: Vec<Node>,
}

pub struct Site {
	door: Door,
	nodes: Vec<Node>,
	client: Client,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
	tracing_subscriber::fmt().init();

	let file = env::var("SONAPANEL_CONFIG").unwrap_or_else(|_| "sonapanel.toml".to_owned());
	let site = Arc::new(open(&file)?);

	for index in 0..site.nodes.len() {
		let site = Arc::clone(&site);

		tokio::spawn(async move {
			while let Some(node) = site.nodes.get(index) {
				let answer = node.ask_stats(&site.client).await;
				let pause = lock(&node.monitor).receive(answer);

				sleep(pause).await;
			}
		});
	}

	let app = Router::new()
		.route("/", get(Redirect::to("/nodes/1")))
		.route("/sign-in", get(routes::door).post(routes::sign_in))
		.route("/sign-out", post(routes::sign_out))
		.route("/nodes/{number}", get(routes::metrics))
		.route("/nodes/{number}/config", get(routes::show).post(routes::apply))
		.route("/nodes/{number}/config/reset", post(routes::reset))
		.route("/panel.webmanifest", get(assets::manifest))
		.route("/assets/{version}/{name}", get(assets::file))
		.layer(middleware::from_fn(door::guard))
		.with_state(site);

	let address = env::var("HTTP_ADDR").unwrap_or_else(|_| "127.0.0.1:8090".to_owned());
	let listener = TcpListener::bind(&address).await.with_context(|| format!("cannot listen on {address}"))?;

	tracing::info!("listening on http://{}", listener.local_addr()?);
	axum::serve(listener, app).with_graceful_shutdown(stopped()).await?;

	Ok(())
}

fn open(file: &str) -> anyhow::Result<Site> {
	let content = fs::read_to_string(file).with_context(|| format!("cannot read {file}"))?;

	/* The error of the parser quotes the line, which can hold a password */
	let settings: Settings = toml::from_str(&content).map_err(|error| {
		let line = error
			.span()
			.map_or(0, |span| content.bytes().take(span.start).filter(|byte| *byte == b'\n').count() + 1);

		anyhow::anyhow!("{file}, line {line}: {}", error.message())
	})?;

	if settings.password.chars().count() < 12 {
		anyhow::bail!("{file}: the password of the panel needs 12 characters or more");
	}

	if settings.nodes.is_empty() {
		anyhow::bail!("{file}: add a [[nodes]] block for each node");
	}

	for node in &settings.nodes {
		node.check()?;
	}

	Ok(Site {
		door: Door::new(&settings.password),
		nodes: settings.nodes,
		client: node::client()?,
	})
}

/* Docker stops a container with SIGTERM, a terminal with Ctrl+C */
async fn stopped() {
	#[cfg(unix)]
	if let Ok(mut terminate) = signal::unix::signal(signal::unix::SignalKind::terminate()) {
		tokio::select! {
			_ = terminate.recv() => {}
			_ = signal::ctrl_c() => {}
		}
		return;
	}

	if signal::ctrl_c().await.is_err() {
		std::future::pending::<()>().await;
	}
}
