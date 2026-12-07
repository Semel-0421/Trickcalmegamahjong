import java.net.URI

plugins { id("com.android.application") version "8.7.3" }

val endpoint = providers.gradleProperty("gameUrl").orNull
val emulatorUrl = "http://10.0.2.2:5199/"
if (endpoint != null) {
    val uri = URI(endpoint)
    require(uri.scheme == "https" && uri.host != null && uri.userInfo == null &&
        uri.rawPath in listOf("", "/") && uri.rawQuery == null && uri.rawFragment == null) {
        "gameUrl must be an HTTPS origin, for example https://play.example.org/"
    }
}

android {
    namespace = "dev.trickcal.player"
    compileSdk = 35

    defaultConfig {
        applicationId = "dev.trickcal.player"
        minSdk = 26
        targetSdk = 35
        versionCode = 2
        versionName = "0.1.10-alpha"
        buildConfigField("String", "GAME_URL", "\"${endpoint.orEmpty()}\"")
        manifestPlaceholders["cleartextGame"] = "false"
    }
    buildFeatures { buildConfig = true }
    buildTypes {
        debug {
            applicationIdSuffix = ".debug"
            buildConfigField("String", "GAME_URL", "\"${endpoint ?: emulatorUrl}\"")
            manifestPlaceholders["cleartextGame"] = (endpoint == null).toString()
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation("androidx.core:core:1.13.1")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303")
}

tasks.matching { it.name == "preReleaseBuild" }.configureEach {
    doFirst { check(endpoint != null) { "Set -PgameUrl to the public HTTPS game origin." } }
}
