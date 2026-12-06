package com.cpotify.app.myspoti;

import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import androidx.test.ext.junit.runners.AndroidJUnit4;
import org.junit.Test;
import org.junit.runner.RunWith;

@RunWith(AndroidJUnit4.class)
public class RustAdGuardInstrumentedTest {
    @Test
    public void loadsNativeLibraryAndBlocksAdUrls() {
        assertTrue(RustAdGuard.isNativeAvailable());
        assertTrue(RustAdGuard.isBlocked("https://audio-ads.spotify.com/v1/ad"));
        assertTrue(RustAdGuard.isBlocked("https://spclient.wg.spotify.com/ad-logic/v1/ads"));
        assertTrue(AdBlockRules.isBlocked("https://audio-ads.spotify.com/v1/ad"));
        assertFalse(RustAdGuard.isBlocked("https://api.spotify.com/v1/tracks/123"));
    }

    @Test
    public void classifiesAdTracksInNativeLibrary() {
        assertTrue(RustAdGuard.isNativeAvailable());
        assertTrue(RustAdGuard.isAdTrack("ad", "", "", ""));
        assertTrue(RustAdGuard.isAdTrack("track", "spotify:ad:123", "", ""));
        assertFalse(RustAdGuard.isAdTrack("track", "spotify:track:123", "", "spotify"));
        assertTrue(RustAdGuard.shouldRestart(10_000, 0, 15_000));
        assertFalse(RustAdGuard.shouldRestart(10_000, 14_000, 15_000));
    }
}
