import java.net.URI
import java.util.Properties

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

fun runGit(vararg args: String): String? =
    runCatching {
        val proc = ProcessBuilder(listOf("git") + args)
            .directory(rootDir)
            .redirectErrorStream(true)
            .start()
        val out = proc.inputStream.bufferedReader().readText().trim()
        if (proc.waitFor() == 0) out else null
    }.getOrNull()

val propVersionCode = providers.gradleProperty("appVersionCode").orNull
    ?.trim()?.takeIf { it.isNotEmpty() }?.let {
        val parsed = it.toIntOrNull()
        require(parsed != null && parsed >= 3) { "appVersionCode must be an integer >= 3" }
        parsed
    }
val gitShallow = runGit("rev-parse", "--is-shallow-repository") == "true"
val gitCommitCount = runGit("rev-list", "--count", "HEAD", "--", ".")?.toIntOrNull()
val appVersionCode: Int = propVersionCode ?: maxOf(3, (gitCommitCount ?: 2) + 1)

fun latestReleaseVersionName(): String? {
    val dir = rootDir.resolve("../docs/releases")
    if (!dir.isDirectory) return null
    val pattern = Regex("""^v(\d+)\.(\d+)\.(\d+)(.*)\.ko\.md$""")
    data class SemverEntry(val major: Int, val minor: Int, val patch: Int, val name: String)
    return dir.listFiles()
        ?.mapNotNull { file ->
            val m = pattern.matchEntire(file.name) ?: return@mapNotNull null
            val major = m.groupValues[1].toIntOrNull() ?: return@mapNotNull null
            val minor = m.groupValues[2].toIntOrNull() ?: return@mapNotNull null
            val patch = m.groupValues[3].toIntOrNull() ?: return@mapNotNull null
            val version = "${m.groupValues[1]}.${m.groupValues[2]}.${m.groupValues[3]}${m.groupValues[4]}"
            SemverEntry(major, minor, patch, version)
        }
        ?.maxWithOrNull(compareBy<SemverEntry> { it.major }.thenBy { it.minor }.thenBy { it.patch }.thenBy { it.name })
        ?.name
}

val appVersionName: String = providers.gradleProperty("appVersionName").orNull
    ?.trim()?.takeIf { it.isNotEmpty() }
    ?: latestReleaseVersionName()
    ?: "0.1.$appVersionCode"

val keystoreProps = Properties().apply {
    val propsFile = rootDir.resolve("keystore.properties")
    if (propsFile.isFile) {
        propsFile.inputStream().use { load(it) }
    }
}

fun signingValue(envKey: String, gradleKey: String, propKey: String): String? =
    providers.environmentVariable(envKey).orNull?.trim()?.takeIf { it.isNotEmpty() }
        ?: providers.gradleProperty(gradleKey).orNull?.trim()?.takeIf { it.isNotEmpty() }
        ?: keystoreProps.getProperty(propKey)?.trim()?.takeIf { it.isNotEmpty() }

val releaseKeystorePath = signingValue("TRICKCAL_KEYSTORE_PATH", "keystorePath", "storeFile")
val releaseKeystorePassword = signingValue("TRICKCAL_KEYSTORE_PASSWORD", "keystorePassword", "storePassword")
val releaseKeyAlias = signingValue("TRICKCAL_KEY_ALIAS", "keyAlias", "keyAlias") ?: "trickcal-player"
val releaseKeyPassword = signingValue("TRICKCAL_KEY_PASSWORD", "keyPassword", "keyPassword") ?: releaseKeystorePassword
val hasReleaseSigning = releaseKeystorePath != null && releaseKeystorePassword != null && releaseKeyPassword != null

android {
    namespace = "dev.trickcal.player"
    compileSdk = 35

    defaultConfig {
        applicationId = "dev.trickcal.player"
        minSdk = 26
        targetSdk = 35
        versionCode = appVersionCode
        versionName = appVersionName
        buildConfigField("String", "GAME_URL", "\"${endpoint.orEmpty()}\"")
        manifestPlaceholders["cleartextGame"] = "false"
    }
    signingConfigs {
        if (hasReleaseSigning) {
            create("release") {
                storeFile = rootDir.resolve(releaseKeystorePath!!)
                storePassword = releaseKeystorePassword
                keyAlias = releaseKeyAlias
                keyPassword = releaseKeyPassword
            }
        }
    }
    buildFeatures { buildConfig = true }
    buildTypes {
        debug {
            applicationIdSuffix = ".debug"
            buildConfigField("String", "GAME_URL", "\"${endpoint ?: emulatorUrl}\"")
            manifestPlaceholders["cleartextGame"] = (endpoint == null).toString()
        }
        release {
            isMinifyEnabled = false
            if (hasReleaseSigning) {
                signingConfig = signingConfigs.getByName("release")
            }
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation("androidx.core:core:1.13.1")
    implementation("androidx.browser:browser:1.8.0")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20240303")
}

tasks.matching { it.name == "preReleaseBuild" }.configureEach {
    doFirst {
        check(endpoint != null) { "Set -PgameUrl to the public HTTPS game origin." }
        if (propVersionCode == null) {
            check(!gitShallow && gitCommitCount != null && gitCommitCount >= 1) {
                "Release build requires full git history for versionCode or explicit -PappVersionCode."
            }
        }
        check(hasReleaseSigning) {
            "Release build requires signing credentials (TRICKCAL_KEYSTORE_PATH / TRICKCAL_KEYSTORE_PASSWORD or keystore.properties)."
        }
        check(rootDir.resolve(releaseKeystorePath!!).isFile) {
            "Release keystore file does not exist: $releaseKeystorePath"
        }
    }
}
