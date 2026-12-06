package com.cpotify.app.myspoti;

/**
 * Precise host/path ad blocking for the Spotify Web Player.
 * The shared implementation lives in Rust; Java remains as a safe fallback.
 */
public final class AdBlockRules {
    private AdBlockRules() {}

    public static boolean isBlocked(String url) {
        return RustAdGuard.isBlocked(url);
    }
}