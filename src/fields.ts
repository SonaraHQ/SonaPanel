import { type Text } from './text';

export interface Service {
	id: string;
	title: string;
	audio: string;
	lyrics: string;
};

/* The names are the ones the node answers. An empty one: this service does not do it */
export const services: Service[] = [
	{ id: 'spotify', title: 'Spotify', audio: 'sources.spotify', lyrics: 'lyrics-sources.spotify' },
	{ id: 'deezer', title: 'Deezer', audio: 'sources.deezer', lyrics: 'lyrics-sources.deezer' },
	{ id: 'applemusic', title: 'Apple Music', audio: 'sources.appleMusic', lyrics: '' },
	{ id: 'youtube', title: 'YouTube', audio: 'sources.youtube', lyrics: 'lyrics-sources.youtube' },
	{ id: 'soundcloud', title: 'SoundCloud', audio: 'sources.soundcloud', lyrics: '' },
	{ id: 'tidal', title: 'Tidal', audio: 'sources.tidal', lyrics: '' },
	{ id: 'qobuz', title: 'Qobuz', audio: 'sources.qobuz', lyrics: '' },
	{ id: 'amazonmusic', title: 'Amazon Music', audio: 'sources.amazonMusic', lyrics: '' },
	{ id: 'yandexmusic', title: 'Yandex Music', audio: 'sources.yandexMusic', lyrics: 'lyrics-sources.yandexMusic' },
	{ id: 'vkmusic', title: 'VK Music', audio: 'sources.vkMusic', lyrics: 'lyrics-sources.vkMusic' },
	{ id: 'jiosaavn', title: 'JioSaavn', audio: 'sources.jiosaavn', lyrics: '' },
	{ id: 'gaana', title: 'Gaana', audio: 'sources.gaana', lyrics: '' },
	{ id: 'audiomack', title: 'Audiomack', audio: 'sources.audiomack', lyrics: '' },
	{ id: 'pandora', title: 'Pandora', audio: 'sources.pandora', lyrics: '' },
	{ id: 'ytdlp', title: 'yt-dlp', audio: 'sources.ytdlp', lyrics: '' },
	{ id: 'flowerytts', title: 'Flowery TTS', audio: 'sources.floweryTTS', lyrics: '' },
	{ id: 'lrclib', title: 'LRCLIB', audio: '', lyrics: 'lyrics-sources.lrcLib' },
	{ id: 'genius', title: 'Genius', audio: '', lyrics: 'lyrics-sources.genius' },
];

/* A setting that is missing here still shows, under its own name. The words between quotes are the ones of the service, in every language */
export const labels: Record<string, (text: Text) => string> = {
	'providers': text => text.labels.searchOrder,
	'sonameta.url': text => text.address,
	'sonameta.key': text => text.labels.key,
	'sonameta.sources': text => text.labels.answeredSources,
	'spotify.clientId': () => 'Client ID',
	'spotify.clientSecret': () => 'Client secret',
	'spotify.resolvePlaylistUrl': text => text.labels.sonaraApi,
	'spotify.anonymousTokenUrl': text => text.labels.anonymousToken,
	'spotify.countryCode': text => text.labels.country,
	'spotify.playlistLoadLimit': text => text.labels.playlistPages,
	'spotify.albumLoadLimit': text => text.labels.albumPages,
	'spotify.resolveArtistsInSearch': text => text.labels.artistPictures,
	'spotify.localFiles': text => text.labels.localFiles,
	'deezer.arl': () => 'ARL',
	'deezer.masterDecryptionKey': text => text.labels.masterKey,
	'deezer.formats': text => text.labels.formats,
	'applemusic.mediaAPIToken': () => 'Media API token',
	'applemusic.musicKitKey': () => 'MusicKit key',
	'applemusic.keyID': () => 'Key ID',
	'applemusic.teamID': () => 'Team ID',
	'applemusic.countryCode': text => text.labels.country,
	'applemusic.playlistLoadLimit': text => text.labels.playlistPages,
	'applemusic.albumLoadLimit': text => text.labels.albumPages,
	'youtube.countryCode': text => text.labels.country,
	'youtube.language': text => text.labels.language,
	'soundcloud.searchLimit': text => text.labels.searchResults,
	'soundcloud.userTrackLimit': text => text.labels.userTracks,
	'soundcloud.ffmpegPath': text => text.labels.program('ffmpeg'),
	'tidal.token': () => 'Token',
	'tidal.countryCode': text => text.labels.country,
	'tidal.searchLimit': text => text.labels.searchResults,
	'tidal.hifiApis': text => text.labels.hifiApis,
	'tidal.hifiQualities': text => text.labels.qualities,
	'qobuz.userOauthToken': text => text.labels.userToken,
	'qobuz.appId': () => 'App ID',
	'qobuz.appSecret': () => 'App secret',
	'amazonmusic.apiUrl': text => text.labels.apiAddress,
	'amazonmusic.searchLimit': text => text.labels.searchResults,
	'yandexmusic.accessToken': text => text.labels.accessToken,
	'yandexmusic.playlistLoadLimit': text => text.labels.playlistPages,
	'yandexmusic.albumLoadLimit': text => text.labels.albumPages,
	'yandexmusic.artistLoadLimit': text => text.labels.artistPages,
	'vkmusic.userToken': text => text.labels.userToken,
	'vkmusic.playlistLoadLimit': text => text.labels.playlistPages,
	'vkmusic.artistLoadLimit': text => text.labels.artistPages,
	'vkmusic.recommendationLoadLimit': text => text.labels.recommendationPages,
	'jiosaavn.decryption.algorithm': text => text.labels.decryptionAlgorithm,
	'jiosaavn.decryption.transformation': text => text.labels.decryptionMode,
	'jiosaavn.decryption.secretKey': text => text.labels.decryptionKey,
	'gaana.apiUrl': text => text.labels.apiAddress,
	'audiomack.searchLimit': text => text.labels.searchResults,
	'audiomack.artistTrackLimit': text => text.labels.artistTracks,
	'audiomack.consumerKey': () => 'Consumer key',
	'audiomack.consumerSecret': () => 'Consumer secret',
	'pandora.authToken': () => 'Auth token',
	'pandora.csrfToken': () => 'CSRF token',
	'pandora.remoteTokenUrl': text => text.labels.tokenProvider,
	'ytdlp.path': text => text.labels.program('yt-dlp'),
	'ytdlp.searchLimit': text => text.labels.searchResults,
	'ytdlp.customLoadArgs': text => text.labels.loadArguments,
	'ytdlp.customPlaybackArgs': text => text.labels.playbackArguments,
	'flowerytts.voice': text => text.labels.voice,
	'flowerytts.translate': text => text.labels.translate,
	'flowerytts.silence': text => text.labels.silence,
	'flowerytts.speed': text => text.labels.speed,
	'flowerytts.audioFormat': text => text.labels.audioFormat,
	'yandexmusic.proxy.url': text => text.labels.proxyAddress,
	'yandexmusic.proxy.username': text => text.labels.proxyUser,
	'yandexmusic.proxy.password': text => text.labels.proxyPassword,
	'vkmusic.proxy.url': text => text.labels.proxyAddress,
	'vkmusic.proxy.username': text => text.labels.proxyUser,
	'vkmusic.proxy.password': text => text.labels.proxyPassword,
	'jiosaavn.proxy.url': text => text.labels.proxyAddress,
	'jiosaavn.proxy.username': text => text.labels.proxyUser,
	'jiosaavn.proxy.password': text => text.labels.proxyPassword,
};

export const hints: Record<string, (text: Text) => string> = {
	'providers': text => text.hints.searchOrder,
	'sonameta.url': text => text.hints.sonaMeta,
	'sonameta.sources': text => text.hints.oneOf('spotify, deezer, applemusic'),
	'spotify.resolvePlaylistUrl': text => text.hints.sonaraApi,
	'deezer.formats': text => text.hints.oneOf('FLAC, MP3_320, MP3_256, MP3_128, MP3_64, AAC_64'),
	'tidal.hifiApis': text => text.hints.onePerLine,
	'tidal.hifiQualities': text => text.hints.oneOf('HI_RES_LOSSLESS, LOSSLESS, HIGH, LOW'),
	'yandexmusic.proxy.url': text => text.hints.proxy,
	'vkmusic.proxy.url': text => text.hints.proxy,
	'jiosaavn.proxy.url': text => text.hints.proxy,
};

/* The node forgets these when their address changes, so a new server never receives them */
export const sentTo: Record<string, string[]> = {
	'sonameta.url': ['sonameta.key'],
	'spotify.resolvePlaylistUrl': ['spotify.clientId', 'spotify.clientSecret'],
	'yandexmusic.proxy.url': ['yandexmusic.proxy.username', 'yandexmusic.proxy.password'],
	'vkmusic.proxy.url': ['vkmusic.proxy.username', 'vkmusic.proxy.password'],
	'jiosaavn.proxy.url': ['jiosaavn.proxy.username', 'jiosaavn.proxy.password'],
};

/* The node answers null for these when they are not set, so the value does not tell that they are lists */
export const lists = ['deezer.formats', 'tidal.hifiApis', 'tidal.hifiQualities'];
