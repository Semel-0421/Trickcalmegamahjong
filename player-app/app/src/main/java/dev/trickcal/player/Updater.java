package dev.trickcal.player;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ActivityNotFoundException;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.net.Uri;
import android.os.Bundle;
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
    private static final String PENDING_INSTALL = "player_pending_install";
    private static final long DAY_MS = 24L * 60 * 60 * 1000;

    private final Activity activity;
    private final UpdateFlow flow;

    Updater(Activity activity, Bundle state) {
        this.activity = activity;
        Bundle pending = state == null ? null : state.getBundle(PENDING_INSTALL);
        ReleaseUpdate restore = pending == null ? null : ReleaseUpdate.restore(
            pending.getString("version"), pending.getString("url"), pending.getLong("size"), pending.getString("sha256"));
        flow = new UpdateFlow(restore != null && ReleaseUpdate.isNewer(restore.version, BuildConfig.VERSION_NAME)
            ? restore : null);
    }

    void saveState(Bundle state) {
        ReleaseUpdate update = flow.pendingPermission();
        if (update == null) return;
        Bundle pending = new Bundle();
        pending.putString("version", update.version);
        pending.putString("url", update.url);
        pending.putLong("size", update.size);
        pending.putString("sha256", update.sha256);
        state.putBundle(PENDING_INSTALL, pending);
    }

    void onResume() {
        if (flow.pendingPermission() != null) {
            act(flow.resume(activity.getPackageManager().canRequestPackageInstalls()));
        }
    }

    /** Starts a background check at most once a day; never in debug builds. Failures are silent. */
    void checkIfDue() {
        if (BuildConfig.DEBUG || flow.pendingPermission() != null) return;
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
        act(flow.start(update, activity.getPackageManager().canRequestPackageInstalls()));
    }

    private void act(UpdateFlow.Step step) {
        switch (step.action) {
            case NONE -> { }
            case ASK_PERMISSION -> requestPermission(step.update);
            case PERMISSION_DENIED -> retry(step.update, R.string.update_permission_denied);
            case DOWNLOAD -> beginDownload(step.update);
        }
    }

    private void requestPermission(ReleaseUpdate update) {
        Toast.makeText(activity, R.string.update_allow_install, Toast.LENGTH_LONG).show();
        try {
            activity.startActivity(new Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                Uri.parse("package:" + activity.getPackageName())));
        } catch (ActivityNotFoundException | SecurityException e) {
            flow.resume(false);
            retry(update, R.string.update_permission_denied);
        }
    }

    private void retry(ReleaseUpdate update, int message) {
        if (!alive()) return;
        new AlertDialog.Builder(activity)
            .setTitle(R.string.update_retry_title)
            .setMessage(message)
            .setPositiveButton(R.string.update_retry, (d, w) -> start(update))
            .setNegativeButton(R.string.update_later, null)
            .show();
    }

    private void beginDownload(ReleaseUpdate update) {
        Toast.makeText(activity, R.string.update_downloading, Toast.LENGTH_SHORT).show();
        new Thread(() -> {
            File file = null;
            try {
                file = apkFile();
                download(update.url, file);
                if (!verified(file, update)) {
                    file.delete();
                    downloadFailed(update, R.string.update_corrupt);
                    return;
                }
                File verifiedApk = file;
                activity.runOnUiThread(() -> completeDownload(update, verifiedApk));
            } catch (Exception e) {
                if (file != null) file.delete();
                downloadFailed(update, R.string.update_failed);
            }
        }, "update-download").start();
    }

    private void downloadFailed(ReleaseUpdate update, int message) {
        activity.runOnUiThread(() -> {
            if (flow.finishDownload(update)) retry(update, message);
        });
    }

    private void completeDownload(ReleaseUpdate update, File file) {
        if (!flow.finishDownload(update) || !alive()) {
            file.delete();
            return;
        }
        try {
            install(file);
        } catch (ActivityNotFoundException | IllegalArgumentException | SecurityException e) {
            file.delete();
            retry(update, R.string.update_installer_failed);
        }
    }

    private File apkFile() throws java.io.IOException {
        File dir = new File(activity.getCacheDir(), "update");
        dir.mkdirs();
        // An older Activity can still be finishing a download after recreation.
        return File.createTempFile("player-", ".apk", dir);
    }

    static boolean verified(File file, ReleaseUpdate update) throws Exception {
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
