/* The settings a node answers, and the changes typed on top of them */

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Map, Number, Value};

use super::fields;

/* The start of the name of an input, before the name of its setting: what the page showed, what it holds now, and the box that empties a secret */
pub const WAS: &str = "was:";
pub const NOW: &str = "now:";
pub const CLEAR: &str = "clear:";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
	pub settings: BTreeMap<String, Value>,
	/* The node never answers a secret, only whether it is filled */
	pub secrets: BTreeMap<String, bool>,
	pub file_only: Vec<String>,
	pub changed: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
	Flag,
	Whole,
	Decimal,
	List,
	Text,
	Secret { is_set: bool },
}

pub enum Edit {
	Flag(bool),
	/* As typed: a list has one value per line */
	Typed(String),
	/* Empties a secret */
	Clear,
}

pub type Edits = BTreeMap<String, Edit>;

impl Config {
	pub fn kind(&self, name: &str) -> Kind {
		if let Some(is_set) = self.secrets.get(name) {
			return Kind::Secret { is_set: *is_set };
		}

		match self.settings.get(name) {
			Some(Value::Bool(_)) => Kind::Flag,
			Some(Value::Number(number)) if number.is_f64() => Kind::Decimal,
			Some(Value::Number(_)) => Kind::Whole,
			Some(Value::Array(_)) => Kind::List,
			_ if fields::LISTS.contains(&name) => Kind::List,
			_ => Kind::Text,
		}
	}

	pub fn is_file_only(&self, name: &str) -> bool {
		self.file_only.iter().any(|known| known == name)
	}

	pub fn is_on(&self, name: &str) -> bool {
		self.settings.get(name).and_then(Value::as_bool).unwrap_or_default()
	}

	/* The value of a setting as its field shows it */
	pub fn shown(&self, name: &str) -> String {
		match self.settings.get(name) {
			None | Some(Value::Null) => String::new(),
			Some(Value::String(text)) => text.clone(),
			Some(Value::Array(values)) => values.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n"),
			Some(value) => value.to_string(),
		}
	}

	/* Only what differs from the page that was sent: a field nobody touched never reaches a node, even when its value changed there since */
	pub fn edits(&self, form: &BTreeMap<String, String>) -> Edits {
		let field = |start: &str, name: &str| form.get(&format!("{start}{name}"));
		let mut edits = Edits::new();

		for name in self.settings.keys().chain(self.secrets.keys()) {
			if self.is_file_only(name) {
				continue;
			}

			let now = field(NOW, name);

			let edit = match self.kind(name) {
				Kind::Secret { .. } if field(CLEAR, name).is_some() => Some(Edit::Clear),
				Kind::Secret { .. } => now.filter(|typed| !typed.is_empty()).map(|typed| Edit::Typed(typed.clone())),
				/* A box that is not ticked is missing from the form */
				Kind::Flag => field(WAS, name)
					.filter(|was| (*was == "true") != now.is_some())
					.map(|_| Edit::Flag(now.is_some())),
				_ => field(WAS, name)
					.zip(now)
					.filter(|(was, now)| !was.trim().lines().eq(now.trim().lines()))
					.map(|(_, now)| Edit::Typed(now.clone())),
			};

			if let Some(edit) = edit {
				edits.insert(name.clone(), edit);
			}
		}

		edits
	}

	/* What the node receives for an edit, or nothing when it is not a valid number */
	pub fn value(&self, name: &str, edit: &Edit) -> Option<Value> {
		let typed = match edit {
			Edit::Flag(on) => return Some(Value::Bool(*on)),
			Edit::Clear => return Some(Value::String(String::new())),
			Edit::Typed(typed) => typed,
		};

		match self.kind(name) {
			Kind::Whole => {
				let number: u32 = typed.trim().parse().ok()?;

				(number >= fields::minimum(name)).then(|| number.into())
			}
			Kind::Decimal => {
				let number: f64 = typed.trim().replace(',', ".").parse().ok()?;

				(number > 0.0).then(|| Number::from_f64(number).map(Value::Number)).flatten()
			}
			Kind::List => Some(typed.lines().map(str::trim).filter(|line| !line.is_empty()).collect()),
			/* A space can be part of a password */
			Kind::Secret { .. } => Some(typed.as_str().into()),
			Kind::Flag | Kind::Text => Some(typed.trim().into()),
		}
	}

	/* The body of the request, or the names of the settings whose value is not valid */
	pub fn changes<'a>(&self, edits: &'a Edits) -> Result<Map<String, Value>, Vec<&'a str>> {
		let mut changes = Map::new();
		let mut wrong = Vec::new();

		for (name, edit) in edits {
			match self.value(name, edit) {
				Some(value) => {
					changes.insert(name.clone(), value);
				}
				None => wrong.push(name.as_str()),
			}
		}

		if wrong.is_empty() { Ok(changes) } else { Err(wrong) }
	}

	/* The lines that make the changes of a node permanent */
	pub fn yaml(&self, hidden: &str) -> String {
		/* The node lists the secrets apart. Sorted, each section comes once: YAML refuses the same key twice */
		let mut changed: Vec<&str> = self.changed.iter().map(String::as_str).collect();
		changed.sort_unstable();

		let mut lines = vec!["plugins:".to_owned(), "  sonara:".to_owned()];
		let mut open = Vec::new();

		for name in changed {
			let mut sections: Vec<&str> = name.split('.').collect();
			let Some(key) = sections.pop() else { continue };

			let shared = sections.iter().zip(&open).take_while(|(section, open)| section == open).count();

			for (depth, section) in sections.iter().enumerate().skip(shared) {
				lines.push(format!("{}{section}:", "  ".repeat(depth + 2)));
			}

			let indent = "  ".repeat(sections.len() + 2);

			lines.push(match (self.secrets.get(name), self.settings.get(name)) {
				(Some(false), _) => format!("{indent}{key}: \"\""),
				(None, Some(value)) => format!("{indent}{key}: {value}"),
				_ => format!("{indent}# {key}: {hidden}"),
			});

			open = sections;
		}

		lines.join("\n")
	}
}

#[cfg(test)]
mod tests {
	use serde_json::json;

	use super::*;

	fn config() -> Result<Config, serde_json::Error> {
		serde_json::from_value(json!({
			"settings": {
				"deezer.formats": ["FLAC", "MP3_320"],
				"flowerytts.speed": 1.0,
				"sources.deezer": true,
				"sources.gaana": false,
				"spotify.countryCode": "FR",
				"spotify.playlistLoadLimit": 6,
				"yandexmusic.proxy.url": "http://proxy",
				"ytdlp.path": "yt-dlp",
			},
			"secrets": { "deezer.arl": true, "yandexmusic.accessToken": true, "yandexmusic.proxy.password": false },
			"fileOnly": ["ytdlp.path"],
			"changed": ["deezer.formats", "spotify.countryCode", "yandexmusic.proxy.url", "deezer.arl", "yandexmusic.accessToken", "yandexmusic.proxy.password"],
		}))
	}

	fn form(fields: &[(&str, &str)]) -> BTreeMap<String, String> {
		fields.iter().map(|&(name, value)| (name.to_owned(), value.to_owned())).collect()
	}

	#[test]
	fn an_untouched_form_changes_nothing() -> Result<(), serde_json::Error> {
		let untouched = form(&[
			("was:deezer.formats", "FLAC\r\nMP3_320"),
			("now:deezer.formats", "FLAC\r\nMP3_320\r\n"),
			("was:sources.deezer", "true"),
			("now:sources.deezer", "on"),
			("was:sources.gaana", "false"),
			/* The page showed another value than the one of the node today */
			("was:spotify.countryCode", "US"),
			("now:spotify.countryCode", "US"),
			("now:deezer.arl", ""),
		]);

		assert!(config()?.edits(&untouched).is_empty());

		Ok(())
	}

	#[test]
	fn only_the_touched_fields_are_sent() -> Result<(), serde_json::Error> {
		let config = config()?;

		let edits = config.edits(&form(&[
			("was:sources.deezer", "true"),
			("was:sources.gaana", "false"),
			("now:sources.gaana", "on"),
			("was:spotify.playlistLoadLimit", "6"),
			("now:spotify.playlistLoadLimit", " 12 "),
			("was:spotify.countryCode", "FR"),
			("now:spotify.countryCode", "FR"),
			("now:deezer.arl", " kept "),
			("clear:yandexmusic.accessToken", "on"),
			("was:ytdlp.path", "yt-dlp"),
			("now:ytdlp.path", "/bin/sh"),
		]));

		let expected = json!({
			"deezer.arl": " kept ",
			"sources.deezer": false,
			"sources.gaana": true,
			"spotify.playlistLoadLimit": 12,
			"yandexmusic.accessToken": "",
		});

		assert_eq!(config.changes(&edits).map(Value::Object), Ok(expected));

		Ok(())
	}

	#[test]
	fn a_wrong_number_is_named() -> Result<(), serde_json::Error> {
		let config = config()?;

		for (name, typed) in [
			("spotify.playlistLoadLimit", "0"),
			("spotify.playlistLoadLimit", "many"),
			("flowerytts.speed", "nan"),
		] {
			let edits = Edits::from([(name.to_owned(), Edit::Typed(typed.to_owned()))]);

			assert_eq!(config.changes(&edits), Err(vec![name]));
		}

		Ok(())
	}

	#[test]
	fn yaml_opens_each_section_once() -> Result<(), serde_json::Error> {
		let expected = r#"plugins:
  sonara:
    deezer:
      # arl: hidden
      formats: ["FLAC","MP3_320"]
    spotify:
      countryCode: "FR"
    yandexmusic:
      # accessToken: hidden
      proxy:
        password: ""
        url: "http://proxy""#;

		assert_eq!(config()?.yaml("hidden"), expected);

		Ok(())
	}
}
