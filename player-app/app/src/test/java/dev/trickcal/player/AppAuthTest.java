package dev.trickcal.player;

import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNotEquals;
import static org.junit.Assert.assertNotNull;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public final class AppAuthTest {
    @Test
    public void nonceIs43CharsUrlSafeAndUnique() {
        String a = AppAuth.newNonce();
        assertEquals(43, a.length());
        assertTrue(a.matches("[A-Za-z0-9_-]+"));
        assertNotEquals(a, AppAuth.newNonce());
    }

    @Test
    public void hashMatchesKnownSha256Vector() {
        // sha256("abc") base64url without padding
        assertEquals("ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0", AppAuth.hashNonce("abc"));
        assertEquals(43, AppAuth.hashNonce(AppAuth.newNonce()).length());
    }

    @Test
    public void startUrlCarriesOnlyTheHash() {
        String nonce = "n-o-n-c-e";
        String url = AppAuth.startUrl("https://game.example.com/", "/auth/google/start", nonce);
        assertEquals("https://game.example.com/auth/google/start?app=" + AppAuth.hashNonce(nonce), url);
        assertFalse(url.contains(nonce));
    }

    @Test
    public void loginStartPathMatchesProviderStartOnly() {
        assertTrue(AppAuth.isLoginStartPath("/auth/google/start"));
        assertTrue(AppAuth.isLoginStartPath("/auth/kakao/start"));
        assertFalse(AppAuth.isLoginStartPath("/auth/app/complete"));
        assertFalse(AppAuth.isLoginStartPath("/auth/a/b/start"));
        assertFalse(AppAuth.isLoginStartPath("/auth//start/start"));
        assertFalse(AppAuth.isLoginStartPath(null));
    }

    @Test
    public void completeUrlEncodesParameters() {
        assertEquals("https://g.example/auth/app/complete?code=a-b_c&nonce=x%26y",
            AppAuth.completeUrl("https://g.example", "a-b_c", "x&y"));
    }

    @Test
    public void nonceFreshnessWindow() {
        assertTrue(AppAuth.nonceFresh(1_000, 1_000));
        assertTrue(AppAuth.nonceFresh(0, AppAuth.NONCE_MAX_AGE_MS));
        assertFalse(AppAuth.nonceFresh(0, AppAuth.NONCE_MAX_AGE_MS + 1));
        assertFalse(AppAuth.nonceFresh(5_000, 1_000));
    }

    @Test
    public void parsesCodeAndErrorCallbacks() {
        AppAuth.Callback ok = AppAuth.parseCallback("trickcal://auth?code=abc_DEF-1");
        assertNotNull(ok);
        assertEquals("abc_DEF-1", ok.code);
        assertFalse(ok.error);
        AppAuth.Callback err = AppAuth.parseCallback("trickcal://auth?error=1");
        assertNotNull(err);
        assertNull(err.code);
        assertTrue(err.error);
    }

    @Test
    public void rejectsForeignOrEmptyLinks() {
        assertNull(AppAuth.parseCallback(null));
        assertNull(AppAuth.parseCallback("https://auth?code=x"));
        assertNull(AppAuth.parseCallback("trickcal://other?code=x"));
        assertNull(AppAuth.parseCallback("trickcal://auth"));
        assertNull(AppAuth.parseCallback("trickcal://auth?code="));
        assertNull(AppAuth.parseCallback("trickcal://auth?x=1"));
    }
}
