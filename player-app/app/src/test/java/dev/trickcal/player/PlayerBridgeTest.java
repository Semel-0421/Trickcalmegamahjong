package dev.trickcal.player;

import org.junit.Test;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertTrue;

public final class PlayerBridgeTest {
    @Test
    public void userAgentAppendsExplicitToken() {
        String ua = MainActivity.playerUserAgent("Mozilla/5.0 (Linux; Android 15; wv)");
        assertTrue(ua.startsWith("Mozilla/5.0 (Linux; Android 15; wv) TrickcalPlayerApp/"));
        assertTrue(ua.contains(BuildConfig.VERSION_NAME));
        assertTrue(ua.contains("(code=" + BuildConfig.VERSION_CODE + ")"));
        assertEquals(
            "TrickcalPlayerApp/" + BuildConfig.VERSION_NAME + " (code=" + BuildConfig.VERSION_CODE + ")",
            MainActivity.playerUserAgent("   ")
        );
    }

    @Test
    public void bridgeExposesBuildVersionReadOnly() {
        MainActivity.PlayerBridge bridge = new MainActivity.PlayerBridge();
        assertEquals(BuildConfig.VERSION_NAME, bridge.getVersionName());
        assertEquals(BuildConfig.VERSION_CODE, bridge.getVersionCode());
        assertTrue("versionCode must exceed pre-Plan-29 code 2", bridge.getVersionCode() >= 5);
        assertNotNull("versionName must be usable by the updater", ReleaseUpdate.parseVersion(bridge.getVersionName()));
    }

    @Test
    public void blocksSameOriginDownloadPathsInsideWebView() {
        assertTrue(MainActivity.isInAppBlockedDownloadPath("/download/trickcal-mahjong.apk"));
        assertTrue(MainActivity.isInAppBlockedDownloadPath("/download/meta.json"));
        assertTrue(MainActivity.isInAppBlockedDownloadPath("/download"));
        assertFalse(MainActivity.isInAppBlockedDownloadPath("/"));
        assertFalse(MainActivity.isInAppBlockedDownloadPath("/auth/google/start"));
        assertFalse(MainActivity.isInAppBlockedDownloadPath(null));
    }
}
