package dev.trickcal.player;

import static dev.trickcal.player.UpdateFlow.Action.ASK_PERMISSION;
import static dev.trickcal.player.UpdateFlow.Action.DOWNLOAD;
import static dev.trickcal.player.UpdateFlow.Action.NONE;
import static dev.trickcal.player.UpdateFlow.Action.PERMISSION_DENIED;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertNull;
import static org.junit.Assert.assertSame;
import static org.junit.Assert.assertTrue;

import java.io.File;
import java.nio.file.Files;

import org.junit.Rule;
import org.junit.Test;
import org.junit.rules.TemporaryFolder;

public class UpdateFlowTest {
    private static final String URL = "https://example.org/trickcal-player-v0.1.12.apk";
    private static final String DIGEST = "ab".repeat(32);
    private static final ReleaseUpdate UPDATE = ReleaseUpdate.restore("v0.1.12-alpha", URL, 3, DIGEST);

    @Rule public final TemporaryFolder tmp = new TemporaryFolder();

    @Test
    public void resumesTheConfirmedDownloadOnceWhenPermissionIsGranted() {
        UpdateFlow flow = new UpdateFlow(null);
        assertEquals(NONE, flow.resume(true).action);
        assertEquals(ASK_PERMISSION, flow.start(UPDATE, false).action);
        assertSame(UPDATE, flow.pendingPermission());
        assertEquals(NONE, flow.start(UPDATE, false).action);
        UpdateFlow.Step resume = flow.resume(true);
        assertEquals(DOWNLOAD, resume.action);
        assertSame(UPDATE, resume.update);
        assertNull(flow.pendingPermission());
        assertEquals(NONE, flow.resume(true).action);
        assertEquals(NONE, flow.start(UPDATE, true).action);
    }

    @Test
    public void recreatedActivityCanResumeThePendingUpdate() {
        UpdateFlow original = new UpdateFlow(null);
        original.start(UPDATE, false);
        ReleaseUpdate saved = original.pendingPermission();
        ReleaseUpdate restored = ReleaseUpdate.restore(saved.version, saved.url, saved.size, saved.sha256);
        UpdateFlow recreated = new UpdateFlow(restored);
        UpdateFlow.Step resume = recreated.resume(true);
        assertEquals(DOWNLOAD, resume.action);
        assertEquals(URL, resume.update.url);
        assertEquals(DIGEST, resume.update.sha256);
        assertEquals(NONE, recreated.resume(true).action);
    }

    @Test
    public void denialDoesNotDownloadOrAutomaticallyReopenSettings() {
        UpdateFlow flow = new UpdateFlow(null);
        flow.start(UPDATE, false);
        UpdateFlow.Step result = flow.resume(false);
        assertEquals(PERMISSION_DENIED, result.action);
        assertSame(UPDATE, result.update);
        assertEquals(NONE, flow.resume(false).action);
        assertEquals(ASK_PERMISSION, flow.start(result.update, false).action);
    }

    @Test
    public void completingARejectedDownloadPermitsImmediateRetryOfTheSameRelease() {
        UpdateFlow flow = new UpdateFlow(null);
        assertEquals(DOWNLOAD, flow.start(UPDATE, true).action);
        assertFalse(flow.finishDownload(ReleaseUpdate.restore(UPDATE.version, URL, 3, DIGEST)));
        assertTrue(flow.finishDownload(UPDATE));
        assertFalse(flow.finishDownload(UPDATE));
        assertEquals(DOWNLOAD, flow.start(UPDATE, true).action);
        assertEquals(NONE, flow.start(UPDATE, true).action);
    }

    @Test
    public void verifiesSizeAndDigestBeforeAnApkCanReachTheInstaller() throws Exception {
        File apk = tmp.newFile("candidate.apk");
        Files.write(apk.toPath(), new byte[]{1, 2, 3});
        String valid = Updater.sha256Hex(apk);
        ReleaseUpdate accepted = ReleaseUpdate.restore(UPDATE.version, URL, 3, valid);
        assertTrue(Updater.verified(apk, accepted));
        assertFalse(Updater.verified(apk, ReleaseUpdate.restore(UPDATE.version, URL, 4, valid)));
        Files.write(apk.toPath(), new byte[]{1, 2, 4});
        assertFalse(Updater.verified(apk, accepted));
    }

    @Test
    public void invalidOrInsecureSavedUpdateIsNotResumed() {
        assertNull(ReleaseUpdate.restore("garbage", URL, 3, DIGEST));
        assertNull(ReleaseUpdate.restore(UPDATE.version, "http://example.org/a.apk", 3, DIGEST));
        assertNull(ReleaseUpdate.restore(UPDATE.version, URL, 3, "missing"));
    }
}
