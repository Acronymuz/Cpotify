package com.cpotify.app;

import com.cpotify.app.myspoti.RustAdGuard;

/** Decides when a sustained, unskippable ad warrants a player reload. */
public final class AdRestartPolicy {
    private AdRestartPolicy() {}

    public static boolean shouldRestart(long adFirstSeenAt, long lastRestartAt, long now) {
        return RustAdGuard.shouldRestart(adFirstSeenAt, lastRestartAt, now);
    }
}