# Android updater follow-up: permission return and download retry

- Scope: Android player update flow; no server configuration, live installation, signing key, or release asset changes.
- The Activity retains an updater, saves a pending candidate for recreation, and resumes it once after Android grants install permission. A declined permission does not start a download or reopen Settings automatically.
- Network or APK digest/length failures discard the attempt and offer a retry with the same candidate without changing the daily release-check interval.
- Verification: Gradle `:app:testDebugUnitTest` (16 passed) and `:app:assembleRelease` passed. `apksigner` verified the release fixture with a temporary key. Two isolated APKs were verified to share their test certificate and increase versionCode.
- The existing v0.1.10-alpha GitHub APK was inspected: debug signing and the `dev.trickcal.player.debug` application ID require a first install of the separately signed release app.
- The live download and production-key install-over-existing path are separate from these checks. Before distributing the first production build, verify web metadata, a numerically newer release, matching certificate, and the install flow on a tester device.
