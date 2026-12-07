package dev.trickcal.player;

/** Main-thread state for a user-initiated APK install, independent of the daily release poll. */
final class UpdateFlow {
    enum Action { NONE, ASK_PERMISSION, DOWNLOAD, PERMISSION_DENIED }

    static final class Step {
        private static final Step NONE = new Step(Action.NONE, null);
        final Action action;
        final ReleaseUpdate update;

        private Step(Action action, ReleaseUpdate update) {
            this.action = action;
            this.update = update;
        }
    }

    private ReleaseUpdate pendingPermission;
    private ReleaseUpdate activeDownload;

    UpdateFlow(ReleaseUpdate pendingPermission) {
        this.pendingPermission = pendingPermission;
    }

    ReleaseUpdate pendingPermission() {
        return pendingPermission;
    }

    Step start(ReleaseUpdate update, boolean canInstall) {
        if (pendingPermission != null || activeDownload != null) return Step.NONE;
        if (!canInstall) {
            pendingPermission = update;
            return new Step(Action.ASK_PERMISSION, update);
        }
        activeDownload = update;
        return new Step(Action.DOWNLOAD, update);
    }

    Step resume(boolean canInstall) {
        ReleaseUpdate update = pendingPermission;
        if (update == null) return Step.NONE;
        pendingPermission = null;
        return canInstall ? start(update, true) : new Step(Action.PERMISSION_DENIED, update);
    }

    boolean finishDownload(ReleaseUpdate update) {
        if (activeDownload != update) return false;
        activeDownload = null;
        return true;
    }
}
