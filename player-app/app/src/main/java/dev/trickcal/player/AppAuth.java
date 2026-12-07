package dev.trickcal.player;

import java.net.URI;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.security.SecureRandom;
import java.util.Base64;

/** Pure helpers for the social-login handoff between the Custom Tab and the WebView. */
final class AppAuth {
    static final long NONCE_MAX_AGE_MS = 10 * 60 * 1000L;

    private AppAuth() {}

    /** Result of parsing a trickcal://auth deep link. */
    static final class Callback {
        final String code;
        final boolean error;

        Callback(String code, boolean error) {
            this.code = code;
            this.error = error;
        }
    }

    static String newNonce() {
        byte[] bytes = new byte[32];
        new SecureRandom().nextBytes(bytes);
        return Base64.getUrlEncoder().withoutPadding().encodeToString(bytes);
    }

    /** base64url (no padding) SHA-256 of the nonce, as the server expects in `app=`. */
    static String hashNonce(String nonce) {
        try {
            byte[] digest = MessageDigest.getInstance("SHA-256")
                .digest(nonce.getBytes(StandardCharsets.UTF_8));
            return Base64.getUrlEncoder().withoutPadding().encodeToString(digest);
        } catch (NoSuchAlgorithmException e) {
            throw new IllegalStateException(e);
        }
    }

    static boolean isLoginStartPath(String path) {
        return path != null && path.startsWith("/auth/") && path.endsWith("/start")
            && path.indexOf('/', "/auth/".length()) == path.length() - "/start".length();
    }

    /** `origin` is the game URL with or without a trailing slash; `path` is /auth/{p}/start. */
    static String startUrl(String origin, String path, String nonce) {
        String base = origin.endsWith("/") ? origin.substring(0, origin.length() - 1) : origin;
        return base + path + "?app=" + hashNonce(nonce);
    }

    static String completeUrl(String origin, String code, String nonce) {
        String base = origin.endsWith("/") ? origin.substring(0, origin.length() - 1) : origin;
        return base + "/auth/app/complete?code=" + enc(code) + "&nonce=" + enc(nonce);
    }

    static boolean nonceFresh(long savedAtMs, long nowMs) {
        long age = nowMs - savedAtMs;
        return age >= 0 && age <= NONCE_MAX_AGE_MS;
    }

    /** Returns null unless the link is trickcal://auth with a code or an error. */
    static Callback parseCallback(String link) {
        if (link == null) return null;
        URI uri;
        try {
            uri = URI.create(link);
        } catch (IllegalArgumentException e) {
            return null;
        }
        if (!"trickcal".equals(uri.getScheme()) || !"auth".equals(uri.getHost())) return null;
        String code = null;
        boolean error = false;
        String query = uri.getRawQuery();
        if (query != null) {
            for (String pair : query.split("&")) {
                int eq = pair.indexOf('=');
                String key = eq < 0 ? pair : pair.substring(0, eq);
                String value = eq < 0 ? "" : pair.substring(eq + 1);
                if (key.equals("code") && !value.isEmpty()) code = value;
                if (key.equals("error")) error = true;
            }
        }
        if (code == null && !error) return null;
        return new Callback(code, error && code == null);
    }

    private static String enc(String s) {
        return URLEncoder.encode(s, StandardCharsets.UTF_8);
    }
}
