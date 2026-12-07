package dev.trickcal.player;

import org.json.JSONArray;
import org.json.JSONObject;

import java.util.Locale;

/** A newer player APK offered by the latest GitHub release. Pure logic, no Android types. */
final class ReleaseUpdate {
    final String version;
    final String url;
    final long size;
    final String sha256;

    private ReleaseUpdate(String version, String url, long size, String sha256) {
        this.version = version;
        this.url = url;
        this.size = size;
        this.sha256 = sha256;
    }

    /** Numeric MAJOR.MINOR.PATCH from "v0.1.10-alpha" or "0.1.10"; suffix ignored. Null if unparsable. */
    static ReleaseUpdate restore(String version, String url, long size, String sha256) {
        if (parseVersion(version) == null || url == null || !url.startsWith("https://")
            || sha256 == null || !sha256.matches("[0-9a-f]{64}")) return null;
        return new ReleaseUpdate(version, url, size, sha256);
    }

    static int[] parseVersion(String text) {
        if (text == null) return null;
        String s = text.trim();
        if (s.startsWith("v") || s.startsWith("V")) s = s.substring(1);
        int cut = s.indexOf('-');
        if (cut >= 0) s = s.substring(0, cut);
        String[] parts = s.split("\\.", -1);
        if (parts.length != 3) return null;
        int[] out = new int[3];
        for (int i = 0; i < 3; i++) {
            if (!parts[i].matches("[0-9]{1,9}")) return null;
            out[i] = Integer.parseInt(parts[i]);
        }
        return out;
    }

    /** True when {@code candidate} is strictly higher than {@code installed}; false if either is unparsable. */
    static boolean isNewer(String candidate, String installed) {
        int[] a = parseVersion(candidate);
        int[] b = parseVersion(installed);
        if (a == null || b == null) return false;
        for (int i = 0; i < 3; i++) {
            if (a[i] != b[i]) return a[i] > b[i];
        }
        return false;
    }

    /**
     * Reads the releases/latest JSON. Returns null unless it has a parsable tag newer than
     * {@code installedVersion} and a trickcal-player-*.apk asset with an https URL and a sha256 digest.
     */
    static ReleaseUpdate parse(String json, String installedVersion) {
        try {
            JSONObject release = new JSONObject(json);
            String tag = release.optString("tag_name", "");
            if (!isNewer(tag, installedVersion)) return null;
            JSONArray assets = release.optJSONArray("assets");
            if (assets == null) return null;
            for (int i = 0; i < assets.length(); i++) {
                JSONObject asset = assets.optJSONObject(i);
                if (asset == null) continue;
                String name = asset.optString("name", "");
                if (!name.startsWith("trickcal-player-") || !name.endsWith(".apk")) continue;
                String url = asset.optString("browser_download_url", "");
                String digest = asset.optString("digest", "");
                if (!url.startsWith("https://") || !digest.toLowerCase(Locale.ROOT).startsWith("sha256:")) return null;
                String hex = digest.substring("sha256:".length()).toLowerCase(Locale.ROOT);
                if (!hex.matches("[0-9a-f]{64}")) return null;
                return new ReleaseUpdate(tag, url, asset.optLong("size", 0), hex);
            }
        } catch (Exception ignored) {
            // Malformed release data means no update offer.
        }
        return null;
    }

    /**
     * Reads the /releases list (newest first). releases/latest skips prereleases, and every
     * player build so far is a prerelease, so the first non-draft release with a player APK wins.
     */
    static ReleaseUpdate parseList(String json, String installedVersion) {
        try {
            JSONArray releases = new JSONArray(json);
            for (int i = 0; i < releases.length(); i++) {
                JSONObject release = releases.optJSONObject(i);
                if (release == null || release.optBoolean("draft")) continue;
                if (!hasPlayerApk(release)) continue;
                return parse(release.toString(), installedVersion);
            }
        } catch (Exception ignored) {
            // Malformed release data means no update offer.
        }
        return null;
    }

    private static boolean hasPlayerApk(JSONObject release) {
        JSONArray assets = release.optJSONArray("assets");
        if (assets == null) return false;
        for (int i = 0; i < assets.length(); i++) {
            JSONObject asset = assets.optJSONObject(i);
            String name = asset == null ? "" : asset.optString("name", "");
            if (name.startsWith("trickcal-player-") && name.endsWith(".apk")) return true;
        }
        return false;
    }
}
