package com.cpotify.app.myspoti;

/** JNI bridge to the shared Rust ad guard. */
public final class RustAdGuard {
    private static final long DEBOUNCE_MS = 4000;
    private static final long COOLDOWN_MS = 60000;
    private static final boolean AVAILABLE = loadLibrary();

    private RustAdGuard() {}

    static native boolean nativeIsBlocked(String url);

    static native boolean nativeIsAdTrack(
        String kind,
        String uri,
        String advertiser,
        String provider
    );

    static native boolean nativeShouldRestart(
        long adFirstSeenAt,
        long lastRestartAt,
        long now
    );

    static boolean isNativeAvailable() {
        return AVAILABLE;
    }

    public static boolean isBlocked(String url) {
        if (!AVAILABLE) {
            return AdBlockRulesFallback.isBlocked(url);
        }
        try {
            return nativeIsBlocked(url);
        } catch (UnsatisfiedLinkError ignored) {
            return AdBlockRulesFallback.isBlocked(url);
        }
    }

    public static boolean isAdTrack(
        String kind,
        String uri,
        String advertiser,
        String provider
    ) {
        if (!AVAILABLE) {
            return fallbackIsAdTrack(kind, uri, advertiser, provider);
        }
        try {
            return nativeIsAdTrack(
                valueOrEmpty(kind),
                valueOrEmpty(uri),
                valueOrEmpty(advertiser),
                valueOrEmpty(provider)
            );
        } catch (UnsatisfiedLinkError ignored) {
            return fallbackIsAdTrack(kind, uri, advertiser, provider);
        }
    }

    public static boolean shouldRestart(long adFirstSeenAt, long lastRestartAt, long now) {
        if (!AVAILABLE) {
            return fallbackShouldRestart(adFirstSeenAt, lastRestartAt, now);
        }
        try {
            return nativeShouldRestart(adFirstSeenAt, lastRestartAt, now);
        } catch (UnsatisfiedLinkError ignored) {
            return fallbackShouldRestart(adFirstSeenAt, lastRestartAt, now);
        }
    }

    private static boolean fallbackIsAdTrack(
        String kind,
        String uri,
        String advertiser,
        String provider
    ) {
        return "ad".equalsIgnoreCase(kind)
            || (uri != null && uri.startsWith("spotify:ad:"))
            || "ad".equalsIgnoreCase(provider)
            || (advertiser != null && !advertiser.trim().isEmpty());
    }

    private static boolean fallbackShouldRestart(
        long adFirstSeenAt,
        long lastRestartAt,
        long now
    ) {
        if (adFirstSeenAt <= 0 || now - adFirstSeenAt < DEBOUNCE_MS) {
            return false;
        }
        return lastRestartAt <= 0 || now - lastRestartAt >= COOLDOWN_MS;
    }

    private static boolean loadLibrary() {
        try {
            System.loadLibrary("cpotify_core");
            return true;
        } catch (UnsatisfiedLinkError ignored) {
            return false;
        }
    }

    private static String valueOrEmpty(String value) {
        return value == null ? "" : value;
    }
}
