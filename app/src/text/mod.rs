//! Every sentence of the app. A language that lacks one does not compile.

mod de;
mod en;
mod es;
mod fr;
mod it;
mod nl;
mod pl;
mod pt;

pub struct Text {
	pub name: &'static str,
	pub language: &'static str,
	pub nodes: &'static str,
	pub add_node: &'static str,
	pub first_node: &'static str,
	pub first_node_help: &'static str,
	pub edit_node: &'static str,
	pub node_name: &'static str,
	pub address: &'static str,
	pub node_password: &'static str,
	pub config_password: &'static str,
	pub optional: &'static str,
	pub unchanged: &'static str,
	pub password_note: &'static str,
	pub add: &'static str,
	pub save: &'static str,
	pub cancel: &'static str,
	pub remove: &'static str,
	pub refresh: &'static str,
	pub reading: &'static str,
	pub unreadable: &'static str,
	pub copy_yaml: &'static str,
	pub copied: &'static str,
	pub hidden_in_yaml: &'static str,
	pub back_to_yaml: &'static str,
	pub is_back: &'static str,
	pub different: fn(&str) -> String,
	pub to_apply: fn(usize) -> String,
	pub changes_to_apply: fn(usize) -> String,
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
	pub will_be_cleared: &'static str,
	pub clear: &'static str,
	pub keep: &'static str,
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
	pub bad_address: &'static str,
	pub no_config_password: &'static str,
	pub no_sonara_src: &'static str,
	pub unreachable: &'static str,
	pub timeout: &'static str,
	pub wrong_node_password: &'static str,
	pub wrong_config_password: &'static str,
	pub config_closed: &'static str,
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
	pub minutes_ago: fn(u64) -> String,
	pub day: &'static str,
	pub decimal_point: &'static str,
	pub percent: &'static str,
	pub megabytes: &'static str,
	pub gigabytes: &'static str,
}

pub static LANGUAGES: [(&str, &Text); 8] = [
	("de", &de::TEXT),
	("en", &en::TEXT),
	("es", &es::TEXT),
	("fr", &fr::TEXT),
	("it", &it::TEXT),
	("nl", &nl::TEXT),
	("pl", &pl::TEXT),
	("pt", &pt::TEXT),
];

/// The sentences of a language, from its code of two letters
pub fn known(code: &str) -> Option<&'static Text> {
	LANGUAGES.iter().find(|(known, _)| *known == code).map(|(_, text)| *text)
}

/// The first language of the PC that the app speaks, or English
pub fn of_the_pc() -> &'static Text {
	first_known(sys_locale::get_locales())
}

fn first_known(locales: impl Iterator<Item = String>) -> &'static Text {
	let mut languages = locales.filter_map(|locale| known(locale.split('-').next()?));
	languages.next().unwrap_or(&en::TEXT)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_first_language_the_app_speaks_wins() {
		let name = |locales: &[&str]| first_known(locales.iter().map(|&locale| locale.to_owned())).name;

		assert_eq!(name(&["fr-FR", "en-US"]), "Français");
		assert_eq!(name(&["sv-SE", "pl", "en-US"]), "Polski");
		assert_eq!(name(&["ja-JP"]), "English");
	}
}
