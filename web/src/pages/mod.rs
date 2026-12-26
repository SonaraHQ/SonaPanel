use leptos::prelude::*;

pub mod assets;
pub mod routes;

use crate::{
	door::SignedIn,
	node::{
		Failure, Node,
		config::{CLEAR, Config, Edit, Edits, Kind, NOW, WAS},
		fields::{self, SERVICES, Service},
	},
	text::Text,
};

pub struct Notice {
	text: String,
	is_bad: bool,
}

impl Notice {
	pub fn good(text: impl Into<String>) -> Self {
		Self {
			text: text.into(),
			is_bad: false,
		}
	}

	pub fn bad(text: String) -> Self {
		Self { text, is_bad: true }
	}
}

fn document(text: &Text, title: &str, class: &'static str, content: impl IntoView) -> String {
	let html = view! {
		<!DOCTYPE html>
		<html lang=text.code>
			<head>
				<meta charset="utf-8"/>
				<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover"/>
				<meta name="theme-color" content="#0f0f11"/>
				<title>{title.to_owned()}</title>
				<link rel="icon" href=assets::address("logo.svg")/>
				<link rel="apple-touch-icon" href=assets::address("touch.webp")/>
				<link rel="manifest" href="/panel.webmanifest"/>
				<link rel="preload" href=assets::address("archivo.woff2") r#as="font" type="font/woff2" crossorigin="anonymous"/>
				<link rel="stylesheet" href=assets::address("style.css")/>
				<script src=assets::address("script.js") defer blocking="render"></script>
			</head>
			<body class=class>{content}</body>
		</html>
	};

	html.to_html()
}

fn brand() -> impl IntoView {
	view! {
		<span class="brand">
			<img src=assets::address("logo.svg") alt="" width="18" height="28"/>
			"SonaPanel"
		</span>
	}
}

pub fn door(text: &'static Text, refusal: Option<&'static str>) -> String {
	let content = view! {
		<main>
			{brand()}
			<form method="post" action="/sign-in">
				<label for="password">{text.panel_password}</label>
				<input
					id="password"
					name="password"
					type="password"
					autocomplete="current-password"
					required
					autofocus
					aria-invalid=refusal.map(|_| "true")
					aria-describedby=refusal.map(|_| "refusal")
				/>
				{refusal.map(|refusal| view! { <p id="refusal" class="bad" role="alert">{refusal}</p> })}
				<button class="primary">{text.sign_in}</button>
			</form>
		</main>
	};

	document(text, "SonaPanel", "door", content)
}

/* The page of a node */
pub struct NodePage<'a> {
	pub nodes: &'a [Node],
	pub node: &'a Node,
	pub number: usize,
	pub config: &'a Result<Config, Failure>,
	/* What was typed, when it could not be applied */
	pub edits: &'a Edits,
	pub notice: Option<Notice>,
	pub text: &'static Text,
}

impl NodePage<'_> {
	pub fn html(&self, _: &SignedIn) -> String {
		let Self {
			nodes,
			node,
			number,
			config,
			edits,
			text,
			..
		} = *self;

		let address = format!("/nodes/{number}");

		let links = nodes.iter().zip(1..).map(|(node, other)| {
			view! { <a href=format!("/nodes/{other}") aria-current=(other == number).then_some("page")>{node.name.clone()}</a> }
		});

		let notice = self.notice.as_ref().map(|notice| {
			let role = if notice.is_bad { "alert" } else { "status" };

			view! { <p class="notice" class:bad=notice.is_bad role=role>{notice.text.clone()}</p> }
		});

		let is_changed = config.as_ref().is_ok_and(|config| !config.changed.is_empty());

		let content = match config {
			Ok(config) => Board { config, edits, text }.view(&address, &node.name, nodes.len()).into_any(),
			Err(failure) => view! {
				<section class="card">
					<h2>{text.unreadable}</h2>
					<p>{failure.explain(text).to_owned()}</p>
				</section>
			}
			.into_any(),
		};

		let page = view! {
			<header>
				{brand()}
				<nav aria-label=text.nodes>{links.collect_view()}</nav>
				<form method="post" action="/sign-out"><button class="quiet">{text.sign_out}</button></form>
			</header>
			<main>
				<div class="title">
					<div>
						<h1>{node.name.clone()}</h1>
						<p>{node.address().to_owned()}</p>
					</div>
					<a class="button" href=address.clone()>{text.refresh}</a>
					{is_changed.then(|| view! {
						<form method="post" action=format!("{address}/reset")><button>{text.back_to_yaml}</button></form>
					})}
				</div>
				{notice}
				{content}
			</main>
		};

		document(text, &format!("{} - SonaPanel", node.name), "panel", page)
	}
}

/* The settings of a node that answered, with what was typed when it could not be applied */
struct Board<'a> {
	config: &'a Config,
	edits: &'a Edits,
	text: &'static Text,
}

impl Board<'_> {
	fn view(&self, address: &str, name: &str, nodes: usize) -> impl IntoView + use<> {
		let text = self.text;
		let config = self.config;

		let changed = (!config.changed.is_empty()).then(|| {
			let yaml = config.yaml(text.hidden_in_yaml);
			let rows = yaml.lines().count();

			view! {
				<details class="card changed">
					<summary>{text.yaml_lines}</summary>
					<p>{(text.different)(&config.changed.join(", "))}</p>
					<textarea readonly rows=rows.to_string() aria-label=text.yaml_lines>{yaml}</textarea>
					<p class="hint">{text.yaml_note}</p>
				</details>
			}
		});

		/* The first button is the one the Enter key presses */
		view! {
			{changed}
			<form class="board" method="post" action=address.to_owned() autocomplete="off" novalidate>
				<section class="card">
					<h2>"SonaMeta"</h2>
					{["sonameta.url", "sonameta.key", "sonameta.sources"].map(|name| self.field(name)).collect_view()}
				</section>
				<section class="card">
					<h2>{text.sound}</h2>
					{self.field("providers")}
				</section>
				{self.sources()}
				<div class="bar">
					<button class="primary">{(text.apply_to)(name)}</button>
					{(nodes > 1).then(|| view! { <button name="to" value="all">{(text.apply_to_all)(nodes)}</button> })}
					<button type="reset" class="quiet">{text.discard}</button>
				</div>
			</form>
		}
	}

	fn sources(&self) -> impl IntoView + use<> {
		let text = self.text;

		let is_off = |service: &&Service| {
			[service.music, service.lyrics]
				.iter()
				.all(|name| name.is_empty() || self.config.is_file_only(name))
		};
		let (off, on): (Vec<&Service>, Vec<&Service>) = SERVICES.iter().partition(is_off);

		view! {
			<section class="card sources">
				<div class="columns">
					<h2>{text.sources}</h2>
					<span aria-hidden="true">{text.music}</span>
					<span aria-hidden="true">{text.lyrics}</span>
				</div>
				{on.into_iter().map(|service| self.source(service)).collect_view()}
				{(!off.is_empty()).then(|| view! {
					<details class="off">
						<summary>{(text.sources_off)(off.len())}</summary>
						<p class="hint">{text.sources_off_note}</p>
						<ul>{off.iter().map(|service| view! { <li>{service.title}</li> }).collect_view()}</ul>
					</details>
				})}
			</section>
		}
	}

	fn source(&self, service: &Service) -> impl IntoView + use<> {
		let config = self.config;

		let mut names: Vec<&str> = config
			.settings
			.keys()
			.chain(config.secrets.keys())
			.map(String::as_str)
			.filter(|name| name.split('.').next() == Some(service.id))
			.collect();

		names.sort_by_key(|name| fields::position(name));

		let is_open = names.iter().any(|name| self.edits.contains_key(*name));

		let title = if names.is_empty() {
			view! { <h3>{service.title}</h3> }.into_any()
		} else {
			view! {
				<details open=is_open>
					<summary>{service.title}</summary>
					{names.into_iter().map(|name| self.field(name)).collect_view()}
				</details>
			}
			.into_any()
		};

		let switches = [(service.music, self.text.music), (service.lyrics, self.text.lyrics)].map(|(name, kind)| {
			let switch = (!name.is_empty()).then(|| self.switch(name, Some(format!("{}: {kind}", service.title))));

			view! { <span>{switch}</span> }
		});

		view! {
			<div class="source">
				{title}
				<div class="switches">{switches.collect_view()}</div>
			</div>
		}
	}

	fn field(&self, name: &str) -> impl IntoView + use<> {
		let text = self.text;
		let is_file_only = self.config.is_file_only(name);

		let note = if is_file_only {
			Some(text.file_only.to_owned())
		} else {
			fields::hint(name, text)
		};

		let forgotten: Vec<&str> = fields::sent_to(name)
			.iter()
			.filter(|secret| self.config.secrets.get(**secret) == Some(&true))
			.map(|secret| fields::label(secret, text))
			.collect();

		view! {
			<div class="field">
				<label for=format!("{NOW}{name}")>{fields::label(name, text).to_owned()}</label>
				{self.control(name, is_file_only)}
				{note.map(|note| view! { <p class="hint">{note}</p> })}
				{(!forgotten.is_empty()).then(|| view! { <p class="hint">{(text.forgotten)(&forgotten.join(", "))}</p> })}
			</div>
		}
	}

	fn control(&self, name: &str, is_file_only: bool) -> AnyView {
		let id = format!("{NOW}{name}");
		let kind = self.config.kind(name);
		let was = self.config.shown(name);

		let edit = self.edits.get(name);
		let is_wrong = edit.is_some_and(|edit| self.config.value(name, edit).is_none()).then_some("true");

		let typed = match edit {
			Some(Edit::Typed(typed)) => Some(typed.clone()),
			_ => None,
		};

		if let Kind::Secret { is_set } = kind {
			let clear = format!("{CLEAR}{name}");
			let is_cleared = matches!(edit, Some(Edit::Clear));

			return view! {
				<div class="secret">
					<input
						id=id.clone()
						name=id
						type="password"
						autocomplete="new-password"
						placeholder=if is_set { self.text.is_set } else { self.text.not_set }
						value=typed
						disabled=is_file_only
					/>
					{(is_set && !is_file_only).then(|| view! {
						<label><input type="checkbox" name=clear checked=is_cleared/>{self.text.clear}</label>
					})}
				</div>
			}
			.into_any();
		}

		if kind == Kind::Flag {
			return self.switch(name, None).into_any();
		}

		let now = typed.unwrap_or_else(|| was.clone());
		let hidden = (!is_file_only).then(|| view! { <input type="hidden" name=format!("{WAS}{name}") value=was/> });

		let input = if kind == Kind::List {
			let rows = now.lines().count().max(2) + 1;

			view! {
				<textarea id=id.clone() name=id rows=rows.to_string() autocapitalize="off" spellcheck="false" disabled=is_file_only>{now}</textarea>
			}
			.into_any()
		} else {
			let keyboard = match kind {
				Kind::Whole => "numeric",
				Kind::Decimal => "decimal",
				_ => "text",
			};

			view! {
				<input
					id=id.clone()
					name=id
					type="text"
					inputmode=keyboard
					autocapitalize="off"
					spellcheck="false"
					value=now
					disabled=is_file_only
					aria-invalid=is_wrong
				/>
			}
			.into_any()
		};

		view! { {hidden} {input} }.into_any()
	}

	/* `was-on` and `was-off` let the style mark the switches that are not applied yet */
	fn switch(&self, name: &str, label: Option<String>) -> impl IntoView + use<> {
		let id = format!("{NOW}{name}");
		let was = self.config.is_on(name);
		let is_file_only = self.config.is_file_only(name);

		let now = match self.edits.get(name) {
			Some(Edit::Flag(on)) => *on,
			_ => was,
		};

		view! {
			{(!is_file_only).then(|| view! { <input type="hidden" name=format!("{WAS}{name}") value=was.to_string()/> })}
			<input
				id=id.clone()
				name=id
				type="checkbox"
				role="switch"
				class=if was { "was-on" } else { "was-off" }
				checked=now
				disabled=is_file_only
				title=is_file_only.then_some(self.text.was_off)
				aria-label=label
			/>
		}
	}
}
