/* Every sentence of the panel. A language that lacks one does not compile */

use std::{convert::Infallible, future::ready};

use axum::{
	extract::FromRequestParts,
	http::{header::ACCEPT_LANGUAGE, request::Parts},
};

mod de;
mod en;
mod es;
mod fr;
mod it;
mod nl;
mod pl;
mod pt;

pub struct Text {
	pub code: &'static str,
	pub sign_in: &'static str,
	pub sign_out: &'static str,
	pub panel_password: &'static str,
	pub wrong_password: &'static str,
	pub too_many_tries: &'static str,
	pub yaml_lines: &'static str,
	pub yaml_note: &'static str,
	pub nothing: &'static str,
	pub not_valid: fn(&str) -> String,
	pub nodes: &'static str,
	pub address: &'static str,
	pub refresh: &'static str,
	pub unreadable: &'static str,
	pub hidden_in_yaml: &'static str,
	pub back_to_yaml: &'static str,
	pub is_back: &'static str,
	pub different: fn(&str) -> String,
	pub discard: &'static str,
	pub apply_to: fn(&str) -> String,
	pub apply_to_all: fn(usize) -> String,
	pub applied: &'static str,
	pub applied_to_all: fn(usize) -> String,
	pub sound: &'static str,
	pub sources: &'static str,
	pub music: &'static str,
	pub lyrics: &'static str,
	pub sources_off: fn(usize) -> String,
	pub sources_off_note: &'static str,
	pub was_off: &'static str,
	pub file_only: &'static str,
	pub is_set: &'static str,
	pub not_set: &'static str,
	pub clear: &'static str,
	pub forgotten: fn(&str) -> String,
	pub search_order: &'static str,
	pub key_label: &'static str,
	pub answered_sources: &'static str,
	pub sonara_api: &'static str,
	pub anonymous_token: &'static str,
	pub token_provider: &'static str,
	pub api_address: &'static str,
	pub hifi_apis: &'static str,
	pub country: &'static str,
	pub spoken_language: &'static str,
	pub playlist_pages: &'static str,
	pub album_pages: &'static str,
	pub artist_pages: &'static str,
	pub recommendation_pages: &'static str,
	pub search_results: &'static str,
	pub artist_tracks: &'static str,
	pub user_tracks: &'static str,
	pub artist_pictures: &'static str,
	pub local_files: &'static str,
	pub formats: &'static str,
	pub qualities: &'static str,
	pub user_token: &'static str,
	pub access_token: &'static str,
	pub master_key: &'static str,
	pub decryption_algorithm: &'static str,
	pub decryption_mode: &'static str,
	pub decryption_key: &'static str,
	pub proxy_address: &'static str,
	pub proxy_user: &'static str,
	pub proxy_password: &'static str,
	pub ffmpeg_program: &'static str,
	pub ytdlp_program: &'static str,
	pub load_arguments: &'static str,
	pub playback_arguments: &'static str,
	pub voice: &'static str,
	pub translate: &'static str,
	pub silence: &'static str,
	pub speed: &'static str,
	pub audio_format: &'static str,
	pub search_order_hint: &'static str,
	pub sona_meta_hint: &'static str,
	pub sonara_api_hint: &'static str,
	pub one_per_line_hint: &'static str,
	pub one_of: fn(&str) -> String,
	pub proxy_hint: &'static str,
	pub no_sonara_src: &'static str,
	pub unreachable: &'static str,
	pub timeout: &'static str,
	pub wrong_node_password: &'static str,
	pub wrong_config_password: &'static str,
	pub config_closed: &'static str,
	pub no_config_password: &'static str,
	pub metrics: &'static str,
	pub config: &'static str,
	pub reading_metrics: &'static str,
	pub players: &'static str,
	pub playing: &'static str,
	pub connected: &'static str,
	pub processor: &'static str,
	pub this_node: &'static str,
	pub whole_machine: &'static str,
	pub memory: &'static str,
	pub used: &'static str,
	pub maximum: &'static str,
	pub up_since: fn(&str) -> String,
	pub cores: fn(&str) -> String,
	pub node_playing: fn(&str) -> String,
	pub now: &'static str,
	pub day: &'static str,
	pub decimal_point: &'static str,
	pub percent: &'static str,
	pub megabytes: &'static str,
	pub gigabytes: &'static str,
	pub ago: fn(&str) -> String,
}

static LANGUAGES: [&Text; 8] = [&de::TEXT, &en::TEXT, &es::TEXT, &fr::TEXT, &it::TEXT, &nl::TEXT, &pl::TEXT, &pt::TEXT];

/* The sentences in the first language of the browser that the panel speaks, or in English */
pub struct Language(pub &'static Text);

impl<S: Sync> FromRequestParts<S> for Language {
	type Rejection = Infallible;

	fn from_request_parts(parts: &mut Parts, _: &S) -> impl Future<Output = Result<Self, Infallible>> {
		let accepted = parts.headers.get(ACCEPT_LANGUAGE).and_then(|value| value.to_str().ok());

		ready(Ok(Self(first_known(accepted.unwrap_or_default()))))
	}
}

/* Browsers send the languages from the most to the least wanted */
pub fn first_known(accepted: &str) -> &'static Text {
	let mut codes = accepted.split(',').filter_map(|language| language.trim().split(['-', ';']).next());

	codes
		.find_map(|code| LANGUAGES.into_iter().find(|text| text.code.eq_ignore_ascii_case(code)))
		.unwrap_or(&en::TEXT)
}

#[cfg(test)]
mod tests {
	use super::first_known;

	#[test]
	fn the_first_language_the_panel_speaks_wins() {
		assert_eq!(first_known("fr-FR,fr;q=0.9,en-US;q=0.8").code, "fr");
		assert_eq!(first_known("sv-SE, pl;q=0.8, en;q=0.7").code, "pl");
		assert_eq!(first_known("ja").code, "en");
		assert_eq!(first_known("").code, "en");
	}
}
