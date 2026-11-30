plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

/** Commits touching admin-app/: grows with every change, so builds never need a manual bump. */
fun gitVersionCode(): Int =
    (findProperty("appVersionCode") as String?)?.toIntOrNull()
        ?: runCatching {
            ProcessBuilder("git", "rev-list", "--count", "HEAD", "--", ".")
                .directory(rootDir).redirectErrorStream(true).start()
                .inputStream.bufferedReader().readText().trim().toInt()
        }.getOrDefault(1)

val appVersionCode = gitVersionCode()

android {
    namespace = "dev.trickcal.admin"
    compileSdk = 35
    defaultConfig {
        applicationId = "dev.trickcal.admin"
        minSdk = 26
        targetSdk = 35
        versionCode = appVersionCode
        versionName = "0.1.$appVersionCode"
    }
    buildFeatures { compose = true; buildConfig = true }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    testOptions { unitTests.isReturnDefaultValues = true }
}

dependencies {
    val bom = platform("androidx.compose:compose-bom:2024.10.01")
    implementation(bom)
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.8.7")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")
    // QR pairing through Google Play services: no camera permission in this app.
    implementation("com.google.android.gms:play-services-code-scanner:16.1.0")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303")
}
