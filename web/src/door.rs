/* Who may open the panel: its password, the browsers that gave it, and the guard of every request */

use std::{
	fmt::Write,
	future::ready,
	sync::{Arc, Mutex, MutexGuard, PoisonError},
	time::{Duration, Instant},
};

use aws_lc_rs::{
	constant_time::verify_slices_are_equal,
	digest::{Digest, SHA256, digest},
	rand,
};
use axum::{
	extract::{FromRequestParts, Request},
	http::{
		HeaderMap, HeaderName, HeaderValue, Method, StatusCode,
		header::{CACHE_CONTROL, CONTENT_SECURITY_POLICY, COOKIE, HOST, ORIGIN, REFERRER_POLICY, X_CONTENT_TYPE_OPTIONS},
		request::Parts,
	},
	middleware::Next,
	response::{IntoResponse, Redirect, Response},
};

use crate::Site;

const SESSION: &str = "sonapanel";
const SESSION_LIFETIME: Duration = Duration::from_hours(30 * 24);

const TRIES: u32 = 10;
const TRIES_WINDOW: Duration = Duration::from_mins(1);

const POLICY: &str = "default-src 'none'; style-src 'self'; script-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; manifest-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'";

pub struct Door {
	password: Digest,
	/* The hash of the token of each browser. A restart signs everybody out */
	sessions: Mutex<Vec<(Digest, Instant)>>,
	/* The wrong passwords since a moment. For everybody together: behind a tunnel, every visitor has the same address */
	failures: Mutex<(u32, Instant)>,
}

pub enum Refusal {
	WrongPassword,
	TooManyTries,
}

impl Door {
	pub fn new(password: &str) -> Self {
		Self {
			password: digest(&SHA256, password.as_bytes()),
			sessions: Mutex::default(),
			failures: Mutex::new((0, Instant::now())),
		}
	}

	/* The token of a new session */
	pub fn open(&self, password: &str) -> Result<String, Refusal> {
		let mut failures = lock(&self.failures);

		if failures.1.elapsed() >= TRIES_WINDOW {
			*failures = (0, Instant::now());
		}

		if failures.0 >= TRIES {
			return Err(Refusal::TooManyTries);
		}

		let is_right = same(&digest(&SHA256, password.as_bytes()), &self.password);
		let mut random = [0; 32];

		if !is_right || rand::fill(&mut random).is_err() {
			failures.0 += 1;
			return Err(Refusal::WrongPassword);
		}

		let token = random.iter().fold(String::new(), |mut token, byte| {
			write!(token, "{byte:02x}").ok();
			token
		});

		let mut sessions = lock(&self.sessions);
		sessions.retain(|(_, start)| start.elapsed() < SESSION_LIFETIME);
		sessions.push((digest(&SHA256, token.as_bytes()), Instant::now()));

		Ok(token)
	}

	fn is_open(&self, headers: &HeaderMap) -> bool {
		let Some(token) = token(headers) else { return false };
		let token = digest(&SHA256, token.as_bytes());

		lock(&self.sessions)
			.iter()
			.any(|(known, start)| same(known, &token) && start.elapsed() < SESSION_LIFETIME)
	}

	pub fn close(&self, headers: &HeaderMap) {
		if let Some(token) = token(headers) {
			let token = digest(&SHA256, token.as_bytes());
			lock(&self.sessions).retain(|(known, _)| !same(known, &token));
		}
	}
}

fn same(one: &Digest, other: &Digest) -> bool {
	verify_slices_are_equal(one.as_ref(), other.as_ref()).is_ok()
}

pub fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
	value.lock().unwrap_or_else(PoisonError::into_inner)
}

fn token(headers: &HeaderMap) -> Option<&str> {
	let mut cookies = headers.get(COOKIE)?.to_str().ok()?.split("; ").filter_map(|cookie| cookie.split_once('='));

	cookies.find(|(name, _)| *name == SESSION).map(|(_, token)| token)
}

/* An empty token removes the cookie. `Secure` only behind https: a browser drops such a cookie on a plain http address */
pub fn cookie(headers: &HeaderMap, token: &str) -> String {
	let lifetime = if token.is_empty() { 0 } else { SESSION_LIFETIME.as_secs() };
	let is_https = headers.get("x-forwarded-proto").is_some_and(|scheme| scheme == "https");
	let secure = if is_https { "; Secure" } else { "" };

	format!("{SESSION}={token}; Path=/; Max-Age={lifetime}; HttpOnly; SameSite=Lax{secure}")
}

/* Proof that the browser gave the password: a page that takes it cannot be shown without */
pub struct SignedIn(());

impl FromRequestParts<Arc<Site>> for SignedIn {
	type Rejection = Redirect;

	fn from_request_parts(parts: &mut Parts, site: &Arc<Site>) -> impl Future<Output = Result<Self, Redirect>> {
		let is_open = site.door.is_open(&parts.headers);

		ready(is_open.then_some(Self(())).ok_or_else(|| Redirect::to("/sign-in")))
	}
}

/* Another site must not post a form with the session of the visitor, nor show the panel in a frame */
pub async fn guard(request: Request, next: Next) -> Response {
	let is_refused = request.method() == Method::POST && !is_from_the_panel(request.headers());

	let mut response = if is_refused {
		StatusCode::FORBIDDEN.into_response()
	} else {
		next.run(request).await
	};

	let headers = response.headers_mut();
	headers.insert(CONTENT_SECURITY_POLICY, HeaderValue::from_static(POLICY));
	headers.insert(X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
	/* `no-referrer` would also empty the Origin that `is_from_the_panel` reads */
	headers.insert(REFERRER_POLICY, HeaderValue::from_static("same-origin"));
	headers.insert(HeaderName::from_static("x-robots-tag"), HeaderValue::from_static("noindex"));
	headers.entry(CACHE_CONTROL).or_insert(HeaderValue::from_static("no-store"));

	response
}

/* Browsers only send Sec-Fetch-Site to https and localhost addresses */
fn is_from_the_panel(headers: &HeaderMap) -> bool {
	if let Some(site) = headers.get("sec-fetch-site") {
		return site == "same-origin";
	}

	let origin = headers
		.get(ORIGIN)
		.and_then(|origin| origin.to_str().ok())
		.and_then(|origin| origin.split_once("://"));
	let host = headers.get(HOST).and_then(|host| host.to_str().ok());

	origin.map(|(_, origin)| origin) == host && host.is_some()
}

#[cfg(test)]
mod tests {
	use super::*;

	fn headers(fields: &[(&'static str, &str)]) -> HeaderMap {
		fields
			.iter()
			.filter_map(|(name, value)| Some((HeaderName::from_static(name), HeaderValue::from_str(value).ok()?)))
			.collect()
	}

	#[test]
	fn a_session_lasts_until_it_is_closed() {
		let door = Door::new("the right password");
		let token = door.open("the right password").unwrap_or_default();
		let browser = headers(&[("cookie", &format!("other=1; sonapanel={token}"))]);

		assert!(door.is_open(&browser));
		assert!(!door.is_open(&headers(&[("cookie", "sonapanel=")])));
		assert!(!door.is_open(&HeaderMap::new()));

		door.close(&browser);
		assert!(!door.is_open(&browser));
	}

	#[test]
	fn the_right_password_waits_too_after_many_wrong_ones() {
		let door = Door::new("the right password");

		for _ in 0..TRIES {
			assert!(matches!(door.open("a wrong password"), Err(Refusal::WrongPassword)));
		}

		assert!(matches!(door.open("the right password"), Err(Refusal::TooManyTries)));
	}

	#[test]
	fn only_the_forms_of_the_panel_are_accepted() {
		assert!(is_from_the_panel(&headers(&[("sec-fetch-site", "same-origin")])));
		assert!(is_from_the_panel(&headers(&[("origin", "http://10.0.0.2:8090"), ("host", "10.0.0.2:8090")])));

		assert!(!is_from_the_panel(&headers(&[
			("sec-fetch-site", "same-site"),
			("origin", "http://a"),
			("host", "a")
		])));
		assert!(!is_from_the_panel(&headers(&[("origin", "http://10.0.0.2:9000"), ("host", "10.0.0.2:8090")])));
		assert!(!is_from_the_panel(&headers(&[("origin", "null"), ("host", "10.0.0.2:8090")])));
		assert!(!is_from_the_panel(&HeaderMap::new()));
	}
}
