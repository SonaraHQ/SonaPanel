use std::{fmt::Write, sync::LazyLock};

use aws_lc_rs::digest::{Context, SHA256};
use axum::{
	extract::Path,
	http::{
		StatusCode,
		header::{CACHE_CONTROL, CONTENT_TYPE},
	},
	response::IntoResponse,
};
use serde_json::json;

const STYLE: &[u8] = include_bytes!("assets/style.css");
const SCRIPT: &[u8] = include_bytes!("assets/script.js");
const LOGO: &[u8] = include_bytes!("assets/logo.svg");
const TOUCH: &[u8] = include_bytes!("assets/touch.webp");
const FONT: &[u8] = include_bytes!("assets/archivo.woff2");

/* In the address of every file: browsers keep them for a year, and a change gives them another address */
static VERSION: LazyLock<String> = LazyLock::new(|| {
	let mut content = Context::new(&SHA256);

	for file in [STYLE, SCRIPT, LOGO, TOUCH, FONT] {
		content.update(file);
	}

	content.finish().as_ref().iter().take(6).fold(String::new(), |mut version, byte| {
		write!(version, "{byte:02x}").ok();
		version
	})
});

pub fn address(name: &str) -> String {
	format!("/assets/{}/{name}", *VERSION)
}

pub async fn file(Path((version, name)): Path<(String, String)>) -> Result<impl IntoResponse, StatusCode> {
	if version != *VERSION {
		return Err(StatusCode::NOT_FOUND);
	}

	let (kind, content) = match name.as_str() {
		"style.css" => ("text/css; charset=utf-8", STYLE),
		"script.js" => ("text/javascript; charset=utf-8", SCRIPT),
		"logo.svg" => ("image/svg+xml", LOGO),
		"touch.webp" => ("image/webp", TOUCH),
		"archivo.woff2" => ("font/woff2", FONT),
		_ => return Err(StatusCode::NOT_FOUND),
	};

	Ok(([(CONTENT_TYPE, kind), (CACHE_CONTROL, "public, max-age=31536000, immutable")], content))
}

/* Lets a phone keep the panel on its home screen, in a window of its own */
pub async fn manifest() -> impl IntoResponse {
	let content = json!({
		"name": "SonaPanel",
		"start_url": "/",
		"display": "standalone",
		"background_color": "#141416",
		"theme_color": "#0f0f11",
		"icons": [
			{ "src": address("touch.webp"), "sizes": "180x180", "type": "image/webp" },
			{ "src": address("logo.svg"), "sizes": "any", "type": "image/svg+xml" },
		],
	});

	([(CONTENT_TYPE, "application/manifest+json")], content.to_string())
}
