package dev.trickcal.player;

import static org.junit.Assert.assertArrayEquals;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public class ReleaseUpdateTest {
    private static final String HEX = "ab".repeat(32);

    private static String release(String tag, String name, String url, String digestField) {
        return "{\"tag_name\":\"" + tag + "\",\"assets\":[{\"name\":\"other.zip\",\"browser_download_url\":\"https://x/o.zip\"},"
            + "{\"name\":\"" + name + "\",\"browser_download_url\":\"" + url + "\",\"size\":123" + digestField + "}]}";
    }

    @Test
    public void parsesVersions() {
        assertArrayEquals(new int[]{0, 1, 10}, ReleaseUpdate.parseVersion("v0.1.10-alpha"));
        assertArrayEquals(new int[]{1, 2, 3}, ReleaseUpdate.parseVersion("1.2.3"));
        assertNull(ReleaseUpdate.parseVersion("v1.2"));
        assertNull(ReleaseUpdate.parseVersion("nightly"));
        assertNull(ReleaseUpdate.parseVersion(null));
        assertNull(ReleaseUpdate.parseVersion("v1.x.3"));
    }

    @Test
    public void comparesNumerically() {
        assertTrue(ReleaseUpdate.isNewer("v0.1.11-alpha", "0.1.10-alpha"));
        assertTrue(ReleaseUpdate.isNewer("v0.1.10", "0.1.9"));
        assertTrue(ReleaseUpdate.isNewer("v1.0.0", "0.99.99"));
        assertFalse(ReleaseUpdate.isNewer("v0.1.10-beta", "0.1.10-alpha"));
        assertFalse(ReleaseUpdate.isNewer("v0.1.9", "0.1.10-alpha"));
        assertFalse(ReleaseUpdate.isNewer("garbage", "0.1.10-alpha"));
        assertFalse(ReleaseUpdate.isNewer("v0.2.0", "garbage"));
    }

    @Test
    public void offersNewerRelease() {
        String json = release("v0.1.11-alpha", "trickcal-player-0.1.11-alpha.apk",
            "https://github.com/x/y/trickcal-player-0.1.11-alpha.apk", ",\"digest\":\"sha256:" + HEX + "\"");
        ReleaseUpdate u = ReleaseUpdate.parse(json, "0.1.10-alpha");
        assertNotNull(u);
        assertEquals("v0.1.11-alpha", u.version);
        assertEquals(123L, u.size);
        assertEquals(HEX, u.sha256);
    }

    @Test
    public void ignoresSameOrOlderRelease() {
        String json = release("v0.1.10-alpha", "trickcal-player-0.1.10-alpha.apk", "https://h/a.apk",
            ",\"digest\":\"sha256:" + HEX + "\"");
        assertNull(ReleaseUpdate.parse(json, "0.1.10-alpha"));
    }

    @Test
    public void skipsWithoutDigestOrApkOrHttps() {
        assertNull(ReleaseUpdate.parse(release("v0.2.0", "trickcal-player-0.2.0.apk", "https://h/a.apk", ""), "0.1.10-alpha"));
        assertNull(ReleaseUpdate.parse(release("v0.2.0", "trickcal-player-0.2.0.apk", "https://h/a.apk", ",\"digest\":null"), "0.1.10-alpha"));
        assertNull(ReleaseUpdate.parse(release("v0.2.0", "trickcal-player-0.2.0.apk", "https://h/a.apk", ",\"digest\":\"sha256:zz\""), "0.1.10-alpha"));
        assertNull(ReleaseUpdate.parse(release("v0.2.0", "trickcal-admin-0.2.0.apk", "https://h/a.apk", ",\"digest\":\"sha256:" + HEX + "\""), "0.1.10-alpha"));
        assertNull(ReleaseUpdate.parse(release("v0.2.0", "trickcal-player-0.2.0.apk", "http://h/a.apk", ",\"digest\":\"sha256:" + HEX + "\""), "0.1.10-alpha"));
    }

    @Test
    public void malformedJsonIsNoUpdate() {
        assertNull(ReleaseUpdate.parse("not json", "0.1.10-alpha"));
        assertNull(ReleaseUpdate.parse("{}", "0.1.10-alpha"));
    }

    @Test
    public void listSkipsDraftsAndReleasesWithoutPlayerApk() {
        String d = "\"digest\":\"sha256:" + "a".repeat(64) + "\"";
        String json = "[{\"draft\":true,\"tag_name\":\"v0.9.0\",\"assets\":[{\"name\":\"trickcal-player-v0.9.0.apk\",\"browser_download_url\":\"https://x/a.apk\"," + d + "}]},"
            + "{\"tag_name\":\"v0.3.0\",\"assets\":[{\"name\":\"trickcal-admin-0.3.apk\"}]},"
            + "{\"prerelease\":true,\"tag_name\":\"v0.2.0-alpha\",\"assets\":[{\"name\":\"trickcal-player-v0.2.0-alpha.apk\",\"size\":5,\"browser_download_url\":\"https://x/p.apk\"," + d + "}]}]";
        ReleaseUpdate u = ReleaseUpdate.parseList(json, "0.1.10-alpha");
        org.junit.Assert.assertNotNull(u);
        org.junit.Assert.assertEquals("v0.2.0-alpha", u.version);
        assertNull(ReleaseUpdate.parseList(json, "0.2.0"));
    }
}
