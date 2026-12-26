/* What the panel knows of each setting. The names are the ones the node answers */

use crate::text::Text;

pub struct Service {
	pub id: &'static str,
	pub title: &'static str,
	/* The setting that turns its music on, empty when it has none */
	pub music: &'static str,
	/* The setting that turns its lyrics on, empty when it has none */
	pub lyrics: &'static str,
}

const fn service(id: &'static str, title: &'static str, music: &'static str, lyrics: &'static str) -> Service {
	Service { id, title, music, lyrics }
}

pub static SERVICES: [Service; 18] = [
	service("spotify", "Spotify", "sources.spotify", "lyrics-sources.spotify"),
	service("deezer", "Deezer", "sources.deezer", "lyrics-sources.deezer"),
	service("applemusic", "Apple Music", "sources.appleMusic", ""),
	service("youtube", "YouTube", "sources.youtube", "lyrics-sources.youtube"),
	service("soundcloud", "SoundCloud", "sources.soundcloud", ""),
	service("tidal", "Tidal", "sources.tidal", ""),
	service("qobuz", "Qobuz", "sources.qobuz", ""),
	service("amazonmusic", "Amazon Music", "sources.amazonMusic", ""),
	service("yandexmusic", "Yandex Music", "sources.yandexMusic", "lyrics-sources.yandexMusic"),
	service("vkmusic", "VK Music", "sources.vkMusic", "lyrics-sources.vkMusic"),
	service("jiosaavn", "JioSaavn", "sources.jiosaavn", ""),
	service("gaana", "Gaana", "sources.gaana", ""),
	service("audiomack", "Audiomack", "sources.audiomack", ""),
	service("pandora", "Pandora", "sources.pandora", ""),
	service("ytdlp", "yt-dlp", "sources.ytdlp", ""),
	service("flowerytts", "Flowery TTS", "sources.floweryTTS", ""),
	service("lrclib", "LRCLIB", "", "lyrics-sources.lrcLib"),
	service("genius", "Genius", "", "lyrics-sources.genius"),
];

type Label = fn(&Text) -> &'static str;

/* In the order of the page. The words between quotes are the ones of the service, in every language */
static LABELS: [(&str, Label); 75] = [
	("providers", |text| text.search_order),
	("sonameta.url", |text| text.address),
	("sonameta.key", |text| text.key_label),
	("sonameta.sources", |text| text.answered_sources),
	("spotify.clientId", |_| "Client ID"),
	("spotify.clientSecret", |_| "Client secret"),
	("spotify.resolvePlaylistUrl", |text| text.sonara_api),
	("spotify.anonymousTokenUrl", |text| text.anonymous_token),
	("spotify.countryCode", |text| text.country),
	("spotify.playlistLoadLimit", |text| text.playlist_pages),
	("spotify.albumLoadLimit", |text| text.album_pages),
	("spotify.resolveArtistsInSearch", |text| text.artist_pictures),
	("spotify.localFiles", |text| text.local_files),
	("deezer.arl", |_| "ARL"),
	("deezer.masterDecryptionKey", |text| text.master_key),
	("deezer.formats", |text| text.formats),
	("applemusic.mediaAPIToken", |_| "Media API token"),
	("applemusic.musicKitKey", |_| "MusicKit key"),
	("applemusic.keyID", |_| "Key ID"),
	("applemusic.teamID", |_| "Team ID"),
	("applemusic.countryCode", |text| text.country),
	("applemusic.playlistLoadLimit", |text| text.playlist_pages),
	("applemusic.albumLoadLimit", |text| text.album_pages),
	("youtube.countryCode", |text| text.country),
	("youtube.language", |text| text.spoken_language),
	("soundcloud.searchLimit", |text| text.search_results),
	("soundcloud.userTrackLimit", |text| text.user_tracks),
	("soundcloud.ffmpegPath", |text| text.ffmpeg_program),
	("tidal.token", |_| "Token"),
	("tidal.countryCode", |text| text.country),
	("tidal.searchLimit", |text| text.search_results),
	("tidal.hifiApis", |text| text.hifi_apis),
	("tidal.hifiQualities", |text| text.qualities),
	("qobuz.userOauthToken", |text| text.user_token),
	("qobuz.appId", |_| "App ID"),
	("qobuz.appSecret", |_| "App secret"),
	("amazonmusic.apiUrl", |text| text.api_address),
	("amazonmusic.searchLimit", |text| text.search_results),
	("yandexmusic.accessToken", |text| text.access_token),
	("yandexmusic.playlistLoadLimit", |text| text.playlist_pages),
	("yandexmusic.albumLoadLimit", |text| text.album_pages),
	("yandexmusic.artistLoadLimit", |text| text.artist_pages),
	("vkmusic.userToken", |text| text.user_token),
	("vkmusic.playlistLoadLimit", |text| text.playlist_pages),
	("vkmusic.artistLoadLimit", |text| text.artist_pages),
	("vkmusic.recommendationLoadLimit", |text| text.recommendation_pages),
	("jiosaavn.decryption.algorithm", |text| text.decryption_algorithm),
	("jiosaavn.decryption.transformation", |text| text.decryption_mode),
	("jiosaavn.decryption.secretKey", |text| text.decryption_key),
	("gaana.apiUrl", |text| text.api_address),
	("audiomack.searchLimit", |text| text.search_results),
	("audiomack.artistTrackLimit", |text| text.artist_tracks),
	("audiomack.consumerKey", |_| "Consumer key"),
	("audiomack.consumerSecret", |_| "Consumer secret"),
	("pandora.authToken", |_| "Auth token"),
	("pandora.csrfToken", |_| "CSRF token"),
	("pandora.remoteTokenUrl", |text| text.token_provider),
	("ytdlp.path", |text| text.ytdlp_program),
	("ytdlp.searchLimit", |text| text.search_results),
	("ytdlp.customLoadArgs", |text| text.load_arguments),
	("ytdlp.customPlaybackArgs", |text| text.playback_arguments),
	("flowerytts.voice", |text| text.voice),
	("flowerytts.translate", |text| text.translate),
	("flowerytts.silence", |text| text.silence),
	("flowerytts.speed", |text| text.speed),
	("flowerytts.audioFormat", |text| text.audio_format),
	("yandexmusic.proxy.url", |text| text.proxy_address),
	("yandexmusic.proxy.username", |text| text.proxy_user),
	("yandexmusic.proxy.password", |text| text.proxy_password),
	("vkmusic.proxy.url", |text| text.proxy_address),
	("vkmusic.proxy.username", |text| text.proxy_user),
	("vkmusic.proxy.password", |text| text.proxy_password),
	("jiosaavn.proxy.url", |text| text.proxy_address),
	("jiosaavn.proxy.username", |text| text.proxy_user),
	("jiosaavn.proxy.password", |text| text.proxy_password),
];

/* The node answers null for these when they are not set, so the value does not tell that they are lists */
pub const LISTS: [&str; 3] = ["deezer.formats", "tidal.hifiApis", "tidal.hifiQualities"];

/* A setting the panel does not know yet comes last */
pub fn position(name: &str) -> usize {
	LABELS.iter().position(|(known, _)| *known == name).unwrap_or(LABELS.len())
}

/* A setting the panel does not know yet shows under its own name */
pub fn label<'a>(name: &'a str, text: &Text) -> &'a str {
	match LABELS.iter().find(|(known, _)| *known == name) {
		Some((_, label)) => label(text),
		None => name.split_once('.').map_or(name, |(_, key)| key),
	}
}

pub fn hint(name: &str, text: &Text) -> Option<String> {
	Some(match name {
		"providers" => text.search_order_hint.to_owned(),
		"sonameta.url" => text.sona_meta_hint.to_owned(),
		"sonameta.sources" => (text.one_of)("spotify, deezer, applemusic"),
		"spotify.resolvePlaylistUrl" => text.sonara_api_hint.to_owned(),
		"deezer.formats" => (text.one_of)("FLAC, MP3_320, MP3_256, MP3_128, MP3_64, AAC_64"),
		"tidal.hifiApis" => text.one_per_line_hint.to_owned(),
		"tidal.hifiQualities" => (text.one_of)("HI_RES_LOSSLESS, LOSSLESS, HIGH, LOW"),
		"yandexmusic.proxy.url" | "vkmusic.proxy.url" | "jiosaavn.proxy.url" => text.proxy_hint.to_owned(),
		_ => return None,
	})
}

/* The node forgets these when their address changes, so a new server never receives them */
pub fn sent_to(address: &str) -> &'static [&'static str] {
	match address {
		"sonameta.url" => &["sonameta.key"],
		"spotify.resolvePlaylistUrl" => &["spotify.clientId", "spotify.clientSecret"],
		"yandexmusic.proxy.url" => &["yandexmusic.proxy.username", "yandexmusic.proxy.password"],
		"vkmusic.proxy.url" => &["vkmusic.proxy.username", "vkmusic.proxy.password"],
		"jiosaavn.proxy.url" => &["jiosaavn.proxy.username", "jiosaavn.proxy.password"],
		_ => &[],
	}
}

/* The node keeps the old value of a limit of 0 */
pub fn minimum(name: &str) -> u32 {
	u32::from(name != "flowerytts.silence")
}
