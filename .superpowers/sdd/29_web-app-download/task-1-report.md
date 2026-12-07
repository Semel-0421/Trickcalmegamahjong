# Task 1 Report — `player-app` Release Signing, Semver/Commit Versioning & WebView Guards

## Summary
- Updated `player-app/app/build.gradle.kts` to compute `versionCode` automatically from `git rev-list --count HEAD -- .` in `rootDir` (`maxOf(3, count + 1)`, overridable via `-PappVersionCode`, failing `preReleaseBuild` on missing/shallow git history) and `versionName` via numeric `(major, minor, patch)` comparison over `../docs/releases/v*.ko.md` (`-PappVersionName` override).
- Added `release` `signingConfig` reading `TRICKCAL_KEYSTORE_PATH`, `TRICKCAL_KEYSTORE_PASSWORD`, `TRICKCAL_KEY_ALIAS`, `TRICKCAL_KEY_PASSWORD` (with Gradle property and gitignored `keystore.properties` fallbacks), keeping `isMinifyEnabled = false` and preserving zero-config `./gradlew assembleDebug` / `testDebugUnitTest`.
- Added `TrickcalPlayerApp/<versionName> (code=<versionCode>)` User-Agent token, read-only `public` `PlayerBridge` `@JavascriptInterface` (with origin-exposure security warning), and `sameOrigin` `/download/*` main-frame interception in `MainActivity.java`.
- Updated `player-app/.gitignore` to ignore `keystore.properties`, `*.jks`, `*.keystore`, `*.p12`, `*.apk`, and `*.pass`, and added `PlayerBridgeTest.java`.

## Verification
- Command: `gradlew.bat :app:testDebugUnitTest :app:assembleDebug :app:assembleRelease --no-daemon -PgameUrl=https://usermic-5aoinhp.tail53203b.ts.net/` (with temporary PKCS12 keystore in `%TEMP%`, cleaned up afterwards)
- Result: `BUILD SUCCESSFUL` (`ReleaseUpdateTest` and `PlayerBridgeTest` passed; `output-metadata.json` emitted `applicationId: "dev.trickcal.player"`, `versionCode: 5`, `versionName: "0.1.11-alpha"`, `outputFile: "app-release.apk"`).
