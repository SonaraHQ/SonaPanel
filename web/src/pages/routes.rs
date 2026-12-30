use std::{collections::BTreeMap, sync::Arc};

use axum::{
	Form,
	extract::{Path, Query, State},
	http::{HeaderMap, StatusCode, header::SET_COOKIE},
	response::{Html, IntoResponse, Redirect, Response},
};
use reqwest::Method;
use serde::Deserialize;
use tokio::task::JoinSet;

use super::{Menu, NodePage, Notice, metrics::HOURS};
use crate::{
	Site,
	door::{self, Refusal, SignedIn},
	node::{Failure, config::Edits, fields},
	text::Language,
};

#[derive(Deserialize)]
pub struct Password {
	password: String,
}

/* What the page says after a redirect, so that a refresh does not send the form again */
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Done {
	One,
	All,
	Back,
	Nothing,
}

#[derive(Deserialize)]
pub struct Span {
	hours: Option<u32>,
}

#[derive(Deserialize)]
pub struct After {
	done: Option<Done>,
}

pub async fn door(Language(text): Language) -> Html<String> {
	Html(super::door(text, None))
}

pub async fn sign_in(State(site): State<Arc<Site>>, Language(text): Language, headers: HeaderMap, Form(form): Form<Password>) -> Response {
	let (status, refusal) = match site.door.open(&form.password) {
		Ok(token) => return ([(SET_COOKIE, door::cookie(&headers, &token))], Redirect::to("/")).into_response(),
		Err(Refusal::WrongPassword) => (StatusCode::UNAUTHORIZED, text.wrong_password),
		Err(Refusal::TooManyTries) => (StatusCode::TOO_MANY_REQUESTS, text.too_many_tries),
	};

	tracing::warn!("sign-in refused");

	(status, Html(super::door(text, Some(refusal)))).into_response()
}

pub async fn sign_out(State(site): State<Arc<Site>>, headers: HeaderMap) -> impl IntoResponse {
	site.door.close(&headers);

	([(SET_COOKIE, door::cookie(&headers, ""))], Redirect::to("/sign-in"))
}

pub async fn metrics(
	State(site): State<Arc<Site>>,
	signed_in: SignedIn,
	Language(text): Language,
	Path(number): Path<usize>,
	Query(span): Query<Span>,
) -> Response {
	let Some(node) = site.node(number) else {
		return Redirect::to("/").into_response();
	};

	let page = NodePage {
		nodes: &site.nodes,
		node,
		number,
		menu: Menu::Metrics {
			hours: span.hours.filter(|hours| HOURS.contains(hours)).unwrap_or(1),
		},
		notice: None,
		text,
	};

	Html(page.html(&signed_in)).into_response()
}

pub async fn show(
	State(site): State<Arc<Site>>,
	signed_in: SignedIn,
	Language(text): Language,
	Path(number): Path<usize>,
	Query(after): Query<After>,
) -> Response {
	let Some(node) = site.node(number) else {
		return Redirect::to("/").into_response();
	};

	let config = node.ask(&site.client, Method::GET, None).await;

	let notice = after.done.map(|done| match done {
		Done::One => Notice::good(text.applied),
		Done::All => Notice::good((text.applied_to_all)(site.nodes.iter().filter(|node| node.has_config()).count())),
		Done::Back => Notice::good(text.is_back),
		Done::Nothing => Notice::good(text.nothing),
	});

	let page = NodePage {
		nodes: &site.nodes,
		node,
		number,
		menu: Menu::Config {
			config: &config,
			edits: &Edits::new(),
		},
		notice,
		text,
	};

	Html(page.html(&signed_in)).into_response()
}

pub async fn apply(
	State(site): State<Arc<Site>>,
	signed_in: SignedIn,
	Language(text): Language,
	Path(number): Path<usize>,
	Form(form): Form<BTreeMap<String, String>>,
) -> Response {
	let Some(node) = site.node(number) else {
		return Redirect::to("/").into_response();
	};

	/* The type of a setting is only known from the node */
	let config = node.ask(&site.client, Method::GET, None).await;

	let edits = match &config {
		Ok(config) => config.edits(&form),
		Err(_) => Edits::new(),
	};

	let show = |notice: Option<Notice>| {
		let page = NodePage {
			nodes: &site.nodes,
			node,
			number,
			menu: Menu::Config {
				config: &config,
				edits: &edits,
			},
			notice,
			text,
		};

		Html(page.html(&signed_in)).into_response()
	};

	let changes = match config.as_ref().map(|config| config.changes(&edits)) {
		Ok(Ok(changes)) => changes,
		Ok(Err(wrong)) => {
			let labels: Vec<&str> = wrong.iter().map(|name| fields::label(name, text)).collect();

			return show(Some(Notice::bad((text.not_valid)(&labels.join(", ")))));
		}
		Err(_) => return show(None),
	};

	if changes.is_empty() {
		return Redirect::to(&format!("/nodes/{number}/config?done=nothing")).into_response();
	}

	let is_for_all = form.get("to").is_some_and(|to| to == "all");
	let targets = if is_for_all { 1..=site.nodes.len() } else { number..=number };

	let names = edits.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
	let changes = Arc::new(changes);
	let mut requests = JoinSet::new();

	for target in targets {
		let site = Arc::clone(&site);
		let changes = Arc::clone(&changes);
		let names = names.clone();

		requests.spawn(async move {
			let node = site.node(target).filter(|node| node.has_config())?;
			let failure = node.ask(&site.client, Method::PATCH, Some(&changes)).await.err()?;

			tracing::warn!("{}: {names} not changed", node.name);

			Some((target, node.name.clone(), failure))
		});
	}

	let mut failures: Vec<(usize, String, Failure)> = requests.join_all().await.into_iter().flatten().collect();

	tracing::info!("{names} sent to {}", if is_for_all { "all nodes" } else { &node.name });

	if failures.is_empty() {
		let done = if is_for_all { "all" } else { "one" };

		return Redirect::to(&format!("/nodes/{number}/config?done={done}")).into_response();
	}

	failures.sort_unstable_by_key(|(target, ..)| *target);

	let lines: Vec<String> = failures.iter().map(|(_, name, failure)| format!("{name}: {}", failure.explain(text))).collect();

	/* The changes stay in the page, to send them again */
	show(Some(Notice::bad(lines.join("\n"))))
}

pub async fn reset(State(site): State<Arc<Site>>, signed_in: SignedIn, Language(text): Language, Path(number): Path<usize>) -> Response {
	let Some(node) = site.node(number) else {
		return Redirect::to("/").into_response();
	};

	let config = node.ask(&site.client, Method::DELETE, None).await;

	if config.is_ok() {
		tracing::info!("{} is back to its application.yml", node.name);

		return Redirect::to(&format!("/nodes/{number}/config?done=back")).into_response();
	}

	let page = NodePage {
		nodes: &site.nodes,
		node,
		number,
		menu: Menu::Config {
			config: &config,
			edits: &Edits::new(),
		},
		notice: None,
		text,
	};

	Html(page.html(&signed_in)).into_response()
}
