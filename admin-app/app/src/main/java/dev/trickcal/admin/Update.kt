package dev.trickcal.admin

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.provider.Settings
import androidx.core.content.FileProvider
import org.json.JSONObject
import java.io.File
import java.security.MessageDigest

/** The phone app build the PC offers at /app/version. */
data class AppUpdate(
    val versionCode: Long?,
    val versionName: String?,
    val size: Long,
    val sha256: String?,
    val building: Boolean,
    val lastError: String?,
) {
    /** True when the PC has a newer build than [installedCode]. */
    fun isNewerThan(installedCode: Long) = versionCode != null && versionCode > installedCode && sha256 != null

    companion object {
        fun parse(o: JSONObject) = AppUpdate(
            versionCode = if (o.isNull("version_code") || !o.has("version_code")) null else o.getLong("version_code"),
            versionName = if (o.isNull("version_name")) null else o.optString("version_name", null),
            size = o.optLong("size"),
            sha256 = if (o.isNull("sha256")) null else o.optString("sha256", null),
            building = o.optBoolean("building"),
            lastError = if (o.isNull("last_error")) null else o.optString("last_error", null),
        )
    }
}

fun sha256Hex(file: File): String {
    val md = MessageDigest.getInstance("SHA-256")
    file.inputStream().use { input ->
        val buf = ByteArray(64 * 1024)
        while (true) {
            val n = input.read(buf)
            if (n < 0) break
            md.update(buf, 0, n)
        }
    }
    return md.digest().joinToString("") { "%02x".format(it) }
}

object Updater {
    fun installedCode(): Long = BuildConfig.VERSION_CODE.toLong()
    fun installedName(): String = BuildConfig.VERSION_NAME

    private fun apkFile(ctx: Context) = File(File(ctx.cacheDir, "update").apply { mkdirs() }, "update.apk")

    /** Downloads and checks the APK. Returns the verified file. */
    suspend fun download(ctx: Context, api: Api, update: AppUpdate, onProgress: (Float) -> Unit): File {
        val file = apkFile(ctx)
        file.delete()
        api.downloadApk(file) { read -> if (update.size > 0) onProgress(read.toFloat() / update.size) }
        val ok = file.length() == update.size && sha256Hex(file).equals(update.sha256, ignoreCase = true)
        if (!ok) {
            file.delete()
            throw ApiError("받은 파일이 손상되었습니다. 다시 시도하세요.")
        }
        return file
    }

    /** Android asks once per app before it lets this app install others. */
    fun canInstall(ctx: Context) = ctx.packageManager.canRequestPackageInstalls()

    fun openInstallPermission(ctx: Context) {
        ctx.startActivity(
            Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${ctx.packageName}"))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
        )
    }

    /** Hands the APK to Android's installer, which shows its own confirm screen. */
    fun install(ctx: Context, file: File) {
        val uri = FileProvider.getUriForFile(ctx, "${ctx.packageName}.updates", file)
        ctx.startActivity(
            Intent(Intent.ACTION_VIEW)
                .setDataAndType(uri, "application/vnd.android.package-archive")
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK),
        )
    }
}
