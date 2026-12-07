package dev.trickcal.player;

import android.annotation.SuppressLint;
import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.view.View;
import android.webkit.JavascriptInterface;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

import java.util.Objects;

public final class MainActivity extends Activity {
    private final Uri game = Uri.parse(BuildConfig.GAME_URL);
    private WebView web;
    private View errorPanel;
    private Updater updater;

    /**
     * Read-only marker bridge for the web client to detect the Android player WebView.
     * WARNING: WebView.addJavascriptInterface is visible to every frame/origin loaded in this
     * WebView. Never add privileged actions (install, file/network access, tokens) here without
     * migrating to AndroidX WebViewCompat.addWebMessageListener with strict origin pinning.
     */
    public static final class PlayerBridge {
        @JavascriptInterface
        public String getVersionName() {
            return BuildConfig.VERSION_NAME;
        }

        @JavascriptInterface
        public int getVersionCode() {
            return BuildConfig.VERSION_CODE;
        }
    }

    static String playerUserAgent(String base) {
        String prefix = base == null ? "" : base.trim();
        String token = "TrickcalPlayerApp/" + BuildConfig.VERSION_NAME + " (code=" + BuildConfig.VERSION_CODE + ")";
        return prefix.isEmpty() ? token : prefix + " " + token;
    }

    static boolean isInAppBlockedDownloadPath(String path) {
        return path != null && (path.equals("/download") || path.startsWith("/download/"));
    }

    @SuppressLint("SetJavaScriptEnabled")
    @Override
    public void onCreate(Bundle state) {
        super.onCreate(state);
        var root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setOnApplyWindowInsetsListener((view, insets) -> {
            view.setPadding(insets.getSystemWindowInsetLeft(), insets.getSystemWindowInsetTop(),
                insets.getSystemWindowInsetRight(), insets.getSystemWindowInsetBottom());
            return insets;
        });

        var error = new LinearLayout(this);
        error.setOrientation(LinearLayout.VERTICAL);
        var message = new TextView(this);
        message.setText(R.string.connection_failed);
        error.addView(message);
        var retry = new Button(this);
        retry.setText(R.string.retry);
        retry.setOnClickListener(view -> loadGame());
        error.addView(retry);
        errorPanel = error;
        root.addView(errorPanel);

        web = new WebView(this);
        if (BuildConfig.DEBUG && "http".equals(game.getScheme())) {
            WebView.setWebContentsDebuggingEnabled(true);
        }
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_NEVER_ALLOW);
        settings.setUserAgentString(playerUserAgent(settings.getUserAgentString()));
        web.addJavascriptInterface(new PlayerBridge(), "TrickcalPlayerApp");
        web.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                if (!request.isForMainFrame()) return false;
                Uri uri = request.getUrl();
                if (sameOrigin(game, uri)) {
                    String path = uri.getPath();
                    if (path != null && path.startsWith("/auth/") && path.endsWith("/start")) {
                        Toast.makeText(MainActivity.this, R.string.guest_login, Toast.LENGTH_LONG).show();
                        return true;
                    }
                    if (isInAppBlockedDownloadPath(path)) {
                        return true;
                    }
                    return false;
                }
                if ("https".equals(uri.getScheme())) {
                    try {
                        startActivity(new Intent(Intent.ACTION_VIEW, uri));
                    } catch (ActivityNotFoundException ignored) {
                        // A device without a browser cannot open external links.
                    }
                }
                return true;
            }

            @Override
            public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
                if (request.isForMainFrame()) showConnectionError();
            }
        });
        root.addView(web, new LinearLayout.LayoutParams(-1, 0, 1));
        setContentView(root);
        loadGame();
        updater = new Updater(this, state);
        updater.checkIfDue();
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (updater != null) updater.onResume();
    }

    @Override
    protected void onSaveInstanceState(Bundle outState) {
        super.onSaveInstanceState(outState);
        if (updater != null) updater.saveState(outState);
    }

    private void loadGame() {
        errorPanel.setVisibility(View.GONE);
        web.setVisibility(View.VISIBLE);
        web.loadUrl(game.toString());
    }

    private void showConnectionError() {
        web.setVisibility(View.GONE);
        errorPanel.setVisibility(View.VISIBLE);
    }

    private static boolean sameOrigin(Uri a, Uri b) {
        return Objects.equals(a.getScheme(), b.getScheme()) &&
            Objects.equals(a.getHost(), b.getHost()) && port(a) == port(b);
    }

    private static int port(Uri uri) {
        return uri.getPort() >= 0 ? uri.getPort() : ("https".equals(uri.getScheme()) ? 443 : 80);
    }

    @Override
    protected void onDestroy() {
        web.destroy();
        super.onDestroy();
    }
}
