//! The settings a node answers, and the changes typed on top of them.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Map, Number, Value};

use super::fields;

#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Config {
	pub settings: BTreeMap<String, Value>,
	/// The node never answers a secret, only whether it is filled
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

#[derive(Clone)]
pub enum Edit {
	Flag(bool),
	/// As typed: a list has one value per line
	Typed(String),
	/// Empties a secret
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

	/// The value of a setting as its field shows it
	pub fn shown(&self, name: &str) -> String {
		match self.settings.get(name) {
			None | Some(Value::Null) => String::new(),
			Some(Value::String(text)) => text.clone(),
			Some(Value::Array(values)) => values.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("\n"),
			Some(value) => value.to_string(),
		}
	}

	/// What the node receives for an edit, or nothing when it is not a valid number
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
			// A space can be part of a password
			Kind::Secret { .. } => Some(typed.as_str().into()),
			Kind::Flag | Kind::Text => Some(typed.trim().into()),
		}
	}

	/// The body of the request, or nothing while an edit is not valid
	pub fn changes(&self, edits: &Edits) -> Option<Map<String, Value>> {
		edits.iter().map(|(name, edit)| Some((name.clone(), self.value(name, edit)?))).collect()
	}

	/// The lines that make the changes of a node permanent. Of the secrets, only the ones typed here are known
	pub fn yaml(&self, sent: &Map<String, Value>, hidden: &str) -> String {
		// The node lists the secrets apart. Sorted, each section comes once: YAML refuses the same key twice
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

			let value = match self.secrets.get(name) {
				Some(true) => sent.get(name).map(Value::to_string),
				Some(false) => Some("\"\"".to_owned()),
				None => self.settings.get(name).map(Value::to_string),
			};

			lines.push(match value {
				Some(value) => format!("{indent}{key}: {value}"),
				None => format!("{indent}# {key}: {hidden}"),
			});

			open = sections;
		}

		lines.push(String::new());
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
				"deezer.formats": ["FLAC"],
				"flowerytts.silence": 0,
				"flowerytts.speed": 1.0,
				"spotify.countryCode": "FR",
				"spotify.playlistLoadLimit": 6,
				"tidal.hifiApis": null,
				"yandexmusic.proxy.url": "http://proxy",
			},
			"secrets": { "deezer.arl": true, "yandexmusic.accessToken": true, "yandexmusic.proxy.password": false },
			"fileOnly": [],
			"changed": ["deezer.formats", "spotify.countryCode", "yandexmusic.proxy.url", "deezer.arl", "yandexmusic.accessToken", "yandexmusic.proxy.password"],
		}))
	}

	#[test]
	fn yaml_opens_each_section_once() -> Result<(), serde_json::Error> {
		let mut sent = Map::new();
		sent.insert("deezer.arl".to_owned(), "a: \"b\" # c".into());

		let expected = r#"plugins:
  sonara:
    deezer:
      arl: "a: \"b\" # c"
      formats: ["FLAC"]
    spotify:
      countryCode: "FR"
    yandexmusic:
      # accessToken: hidden
      proxy:
        password: ""
        url: "http://proxy"
"#;

		assert_eq!(config()?.yaml(&sent, "hidden"), expected);
		Ok(())
	}

	#[test]
	fn typed_text_becomes_the_type_of_the_setting() -> Result<(), serde_json::Error> {
		let config = config()?;
		let value = |name: &str, typed: &str| config.value(name, &Edit::Typed(typed.to_owned()));

		assert_eq!(value("spotify.playlistLoadLimit", " 12 "), Some(json!(12)));
		assert_eq!(value("spotify.playlistLoadLimit", "0"), None);
		assert_eq!(value("spotify.playlistLoadLimit", "many"), None);
		assert_eq!(value("flowerytts.silence", "0"), Some(json!(0)));
		assert_eq!(value("flowerytts.speed", "1,5"), Some(json!(1.5)));
		assert_eq!(value("flowerytts.speed", "nan"), None);
		assert_eq!(value("tidal.hifiApis", " http://a \n\nhttp://b\n"), Some(json!(["http://a", "http://b"])));
		assert_eq!(value("deezer.formats", ""), Some(json!([])));
		assert_eq!(value("deezer.arl", " kept "), Some(json!(" kept ")));

		Ok(())
	}
}
