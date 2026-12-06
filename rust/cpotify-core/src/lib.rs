//! Shared Cpotify ad-blocking decisions.
//!
//! The Android app still needs its WebView and injected JavaScript for Spotify's
//! proprietary player. Rust owns the deterministic URL, track, and restart rules.

use url::Url;

pub const AD_RESTART_DEBOUNCE_MS: i64 = 4_000;
pub const AD_RESTART_COOLDOWN_MS: i64 = 60_000;

const AD_HOSTS: &[&str] = &[
    "ads.spotify.com",
    "audio-ads.spotify.com",
    "audio-ads-eu.spotify.com",
    "audio-ads-us.spotify.com",
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "adservice.google.com",
    "amazon-adsystem.com",
    "ads.tremorhub.com",
    "adnxs.com",
    "rubiconproject.com",
    "pubmatic.com",
    "openx.net",
    "criteo.com",
    "spotxchange.com",
    "moatads.com",
    "serving-sys.com",
    "mediamath.com",
    "turn.com",
    "casalemedia.com",
    "advertising.com",
    "adtechus.com",
    "adroll.com",
    "quantserve.com",
    "scorecardresearch.com",
    "outbrain.com",
    "taboola.com",
    "revcontent.com",
    "mgid.com",
    "popads.net",
    "propellerads.com",
    "adsterra.com",
    "connect.facebook.net",
    "bat.bing.com",
    "c.bing.com",
    "ads.yahoo.com",
    "adserver.yahoo.com",
    "analytics.twitter.com",
    "ads.tiktok.com",
    "unityads.unity3d.com",
    "applovin.com",
    "ironsrc.com",
    "vungle.com",
    "chartboost.com",
    "fyber.com",
    "tapjoy.com",
    "adcolony.com",
    "inmobi.com",
    "smaato.net",
    "pubnative.net",
    "admost.com",
    "startappnetwork.com",
    "admob.com",
    "admobapi.com",
];

const AD_PATH_PREFIXES: &[&str] = &[
    "/ad-logic/",
    "/ads/",
    "/audio-ad/",
    "/adserver/",
    "/gampad/",
    "/pagead/",
    "/vast",
    "/vmap",
    "/prebid/",
    "/header-bidding/",
];

/// Returns true when a request URL belongs to a known ad host or ad-serving path.
pub fn is_blocked_url(input: &str) -> bool {
    let Ok(url) = Url::parse(input) else {
        return false;
    };
    let Some(host) = url.host_str() else {
        return false;
    };
    let host = host.to_ascii_lowercase();

    if AD_HOSTS.iter().any(|rule| {
        host == *rule
            || host
                .strip_suffix(rule)
                .is_some_and(|prefix| prefix.ends_with('.'))
    }) {
        return true;
    }

    has_ad_path(url.path())
}

fn has_ad_path(path: &str) -> bool {
    if !path.contains('%') {
        return AD_PATH_PREFIXES
            .iter()
            .any(|prefix| path.starts_with(prefix));
    }

    let decoded = decode_percent_path(path);
    AD_PATH_PREFIXES
        .iter()
        .any(|prefix| decoded.starts_with(prefix.as_bytes()))
}

fn decode_percent_path(path: &str) -> Vec<u8> {
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
            {
                decoded.push((high << 4) | low);
                index += 3;
                continue;
            }
        }

        decoded.push(bytes[index]);
        index += 1;
    }

    decoded
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Detects an advertising item from the fields exposed by Spotify's player.
pub fn is_ad_track(
    kind: Option<&str>,
    uri: Option<&str>,
    advertiser: Option<&str>,
    provider: Option<&str>,
) -> bool {
    kind.is_some_and(|value| value.eq_ignore_ascii_case("ad"))
        || uri.is_some_and(|value| value.starts_with("spotify:ad:"))
        || provider.is_some_and(|value| value.eq_ignore_ascii_case("ad"))
        || advertiser.is_some_and(|value| !value.trim().is_empty())
}

/// Decides when a sustained ad warrants reloading the player.
/// The caller persists `last_restart_at`, so cooldown survives process death.
pub fn should_restart(ad_first_seen_at: i64, last_restart_at: i64, now: i64) -> bool {
    if ad_first_seen_at <= 0 || now - ad_first_seen_at < AD_RESTART_DEBOUNCE_MS {
        return false;
    }
    if last_restart_at > 0 && now - last_restart_at < AD_RESTART_COOLDOWN_MS {
        return false;
    }
    true
}

#[cfg(target_os = "android")]
mod android {
    use jni::errors::ThrowRuntimeExAndDefault;
    use jni::objects::{JClass, JString};
    use jni::sys::{jboolean, jlong};
    use jni::EnvUnowned;

    #[no_mangle]
    pub extern "system" fn Java_com_cpotify_app_myspoti_RustAdGuard_nativeIsBlocked<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        url: JString<'caller>,
    ) -> jboolean {
        env.with_env(|env| -> jni::errors::Result<jboolean> {
            let url = url.try_to_string(env)?;
            Ok(crate::is_blocked_url(&url))
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    #[no_mangle]
    pub extern "system" fn Java_com_cpotify_app_myspoti_RustAdGuard_nativeIsAdTrack<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        kind: JString<'caller>,
        uri: JString<'caller>,
        advertiser: JString<'caller>,
        provider: JString<'caller>,
    ) -> jboolean {
        env.with_env(|env| -> jni::errors::Result<jboolean> {
            let kind = kind.try_to_string(env)?;
            let uri = uri.try_to_string(env)?;
            let advertiser = advertiser.try_to_string(env)?;
            let provider = provider.try_to_string(env)?;
            let is_ad = crate::is_ad_track(
                Some(kind.as_str()),
                Some(uri.as_str()),
                Some(advertiser.as_str()),
                Some(provider.as_str()),
            );
            Ok(is_ad)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }

    #[no_mangle]
    pub extern "system" fn Java_com_cpotify_app_myspoti_RustAdGuard_nativeShouldRestart<'caller>(
        mut env: EnvUnowned<'caller>,
        _class: JClass<'caller>,
        ad_first_seen_at: jlong,
        last_restart_at: jlong,
        now: jlong,
    ) -> jboolean {
        env.with_env(|_env| -> jni::errors::Result<jboolean> {
            let should_restart =
                crate::should_restart(ad_first_seen_at as i64, last_restart_at as i64, now as i64);
            Ok(should_restart)
        })
        .resolve::<ThrowRuntimeExAndDefault>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_spotify_client_playlist_endpoint() {
        assert!(!is_blocked_url(
            "https://spclient.wg.spotify.com/playlist/v2/playlist/3D5FqBl49VwgUudMIATEOh"
        ));
    }

    #[test]
    fn allows_spotify_api_track_endpoint() {
        assert!(!is_blocked_url(
            "https://api.spotify.com/v1/tracks/11dFghVXanM5MeGBREMvQp"
        ));
    }

    #[test]
    fn allows_open_player_page() {
        assert!(!is_blocked_url(
            "https://open.spotify.com/intl-id/album/3D5FqBl49VwgUudMIATEOh"
        ));
    }

    #[test]
    fn allows_audio_cdn() {
        assert!(!is_blocked_url(
            "https://audio-fa.scdn.co/audio/11dFghVXanM5MeGBREMvQp"
        ));
    }

    #[test]
    fn blocks_spclient_ad_logic_path() {
        assert!(is_blocked_url(
            "https://spclient.wg.spotify.com/ad-logic/v1/ads"
        ));
    }

    #[test]
    fn blocks_percent_encoded_ad_path() {
        assert!(is_blocked_url(
            "https://spclient.wg.spotify.com/%61ds/v1/ads"
        ));
    }

    #[test]
    fn blocks_spotify_audio_ad_host() {
        assert!(is_blocked_url("https://audio-ads.spotify.com/v1/ad"));
    }

    #[test]
    fn blocks_third_party_ad_subdomain() {
        assert!(is_blocked_url(
            "https://pagead2.googlesyndication.com/pagead/js/ads.js"
        ));
    }

    #[test]
    fn does_not_block_host_containing_ad_word_legitimately() {
        assert!(!is_blocked_url(
            "https://notdoubleclick.net.example.com/music"
        ));
    }

    #[test]
    fn does_not_use_userinfo_as_host() {
        assert!(!is_blocked_url("https://doubleclick.net@example.com/music"));
    }

    #[test]
    fn normalizes_host_case_and_keeps_port() {
        assert!(is_blocked_url("https://AUDIO-ADS.SPOTIFY.COM:443/v1/ad"));
    }

    #[test]
    fn malformed_or_relative_urls_are_allowed() {
        assert!(!is_blocked_url("not a url"));
        assert!(!is_blocked_url("/ads/v1"));
    }

    #[test]
    fn detects_every_ad_track_signal() {
        assert!(is_ad_track(Some("ad"), None, None, None));
        assert!(is_ad_track(None, Some("spotify:ad:123"), None, None));
        assert!(is_ad_track(None, None, None, Some("ad")));
        assert!(is_ad_track(None, None, Some("Example advertiser"), None));
        assert!(!is_ad_track(
            Some("track"),
            Some("spotify:track:123"),
            None,
            Some("spotify")
        ));
    }

    #[test]
    fn restarts_only_after_debounce_and_cooldown() {
        assert!(!should_restart(0, 0, 10_000));
        assert!(!should_restart(10_000, 0, 12_000));
        assert!(should_restart(10_000, 0, 15_000));
        assert!(!should_restart(10_000, 14_000, 15_000));
        assert!(should_restart(10_000, 14_000, 80_000));
    }
}
