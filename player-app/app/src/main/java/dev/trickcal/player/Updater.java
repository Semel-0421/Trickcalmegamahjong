package dev.trickcal.player;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.net.Uri;
import android.provider.Settings;
import android.widget.Toast;

import androidx.core.content.FileProvider;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.MessageDigest;
import java.util.Locale;

/** Checks GitHub Releases for a newer APK, downloads and verifies it, then opens the system installer. */
final class Updater {
    private static final String LATEST =
        "https://api.github.com/repos/Semel-0421/Trickcalmegamahjong/releases?per_page=10";
    private static final String PREFS = "updater";
    private static final String LAST_CHECK = "last_check";
    private static final long DAY_MS = 24L * 60 * 60 * 1000;

    private final Activity activity;

    Updater(Activity activity) {
        this.activity = activity;
    }

    /** Starts a background check at most once a day; never in debug builds. Failures are silent. */
    void checkIfDue() {
        if (BuildConfig.DEBUG) return;
        SharedPreferences prefs = activity.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        long now = System.currentTimeMillis();
        long last = prefs.getLong(LAST_CHECK, 0);
        if (last <= now && now - last < DAY_MS) return;
        new Thread(() -> {
            try {
                String json = fetchText(LATEST);
                prefs.edit().putLong(LAST_CHECK, System.currentTimeMillis()).apply();
                ReleaseUpdate update = ReleaseUpdate.parseList(json, BuildConfig.VERSION_NAME);
                if (update != null) activity.runOnUiThread(() -> offer(update));
            } catch (Exception ignored) {
                // Offline or rate-limited: try again at the next launch.
            }
        }, "update-check").start();
    }

    private boolean alive() {
        return !activity.isFinishing() && !activity.isDestroyed();
    }

    private void offer(ReleaseUpdate update) {
        if (!alive()) return;
        new AlertDialog.Builder(activity)
            .setTitle(R.string.update_title)
            .setMessage(activity.getString(R.string.update_message, update.version))
            .setPositiveButton(R.string.update_now, (d, w) -> start(update))
            .setNegativeButton(R.string.update_later, null)
            .show();
    }

    private void start(ReleaseUpdate update) {
        if (!activity.getPackageManager().canRequestPackageInstalls()) {
            // Android asks once per app. Re-check at the next launch after the user allows it.
            activity.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().remove(LAST_CHECK).apply();
            Toast.makeText(activity, R.string.update_allow_install, Toast.LENGTH_LONG).show();
            activity.startActivity(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.parse("package:" + activity.getPackageName())));
            return;
        }
        Toast.makeText(activity, R.string.update_downloading, Toast.LENGTH_SHORT).show();
        new Thread(() -> {
            File file = apkFile();
            try {
                download(update.url, file);
                if (!verified(file, update)) {
                    file.delete();
                    activity.runOnUiThread(() -> toast(R.string.update_corrupt));
                    return;
                }
                activity.runOnUiThread(() -> install(file));
            } catch (Exception e) {
                file.delete();
                activity.runOnUiThread(() -> toast(R.string.update_failed));
            }
        }, "update-download").start();
    }

    private void toast(int message) {
        if (alive()) Toast.makeText(activity, message, Toast.LENGTH_LONG).show();
    }

    private File apkFile() {
        File dir = new File(activity.getCacheDir(), "update");
        dir.mkdirs();
        return new File(dir, "update.apk");
    }

    private static boolean verified(File file, ReleaseUpdate update) throws Exception {
        if (update.size > 0 && file.length() != update.size) return false;
        return update.sha256.equalsIgnoreCase(sha256Hex(file));
    }

    static String sha256Hex(File file) throws Exception {
        MessageDigest md = MessageDigest.getInstance("SHA-256");
        try (InputStream in = new java.io.FileInputStream(file)) {
            byte[] buf = new byte[64 * 1024];
            int n;
            while ((n = in.read(buf)) >= 0) md.update(buf, 0, n);
        }
        StringBuilder sb = new StringBuilder();
        for (byte b : md.digest()) sb.append(String.format(Locale.ROOT, "%02x", b));
        return sb.toString();
    }

    private void install(File file) {
        if (!alive()) return;
        Uri uri = FileProvider.getUriForFile(activity, activity.getPackageName() + ".updates", file);
        activity.startActivity(new Intent(Intent.ACTION_VIEW)
            .setDataAndType(uri, "application/vnd.android.package-archive")
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION));
    }

    private static HttpURLConnection open(String url) throws Exception {
        HttpURLConnection c = (HttpURLConnection) new URL(url).openConnection();
        c.setConnectTimeout(10_000);
        c.setReadTimeout(30_000);
        c.setRequestProperty("Accept", "application/vnd.github+json");
        c.setRequestProperty("User-Agent", "trickcal-player-app");
        return c;
    }

    private static String fetchText(String url) throws Exception {
        HttpURLConnection c = open(url);
        try {
            if (c.getResponseCode() != 200) throw new java.io.IOException("HTTP " + c.getResponseCode());
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            try (InputStream in = c.getInputStream()) {
                byte[] buf = new byte[8192];
                int n;
                while ((n = in.read(buf)) >= 0) {
                    out.write(buf, 0, n);
                    if (out.size() > 4 * 1024 * 1024) throw new java.io.IOException("too large");
                }
            }
            return out.toString("UTF-8");
        } finally {
            c.disconnect();
        }
    }

    private static void download(String url, File file) throws Exception {
        file.delete();
        HttpURLConnection c = open(url);
        try {
            if (c.getResponseCode() != 200) throw new java.io.IOException("HTTP " + c.getResponseCode());
            try (InputStream in = c.getInputStream(); OutputStream out = new java.io.FileOutputStream(file)) {
                byte[] buf = new byte[64 * 1024];
                int n;
                while ((n = in.read(buf)) >= 0) out.write(buf, 0, n);
            }
        } finally {
            c.disconnect();
        }
    }
}
