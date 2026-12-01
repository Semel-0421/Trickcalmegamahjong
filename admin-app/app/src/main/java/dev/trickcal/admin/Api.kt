package dev.trickcal.admin

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.net.ConnectException
import java.net.HttpURLConnection
import java.net.SocketTimeoutException
import java.net.UnknownHostException
import java.net.URL

const val MAX_URLS = 4

private fun normalizeUrl(u: String) = u.trim().trimEnd('/')

private fun validUrl(u: String) = u.startsWith("http://") || u.startsWith("https://")

/** New urls first, then the old ones; deduped, at most [MAX_URLS]. */
fun mergeUrls(fresh: List<String>, old: List<String>): List<String> =
    (fresh + old).map(::normalizeUrl).filter(::validUrl).distinct().take(MAX_URLS)

data class Pairing(val urls: List<String>, val token: String) {
    /** First (preferred) address, for display. */
    val url: String get() = urls.first()

    companion object {
        /** QR payload: {"url": "...", "urls": ["..."], "token": "..."}; "urls" is optional (old daemons). */
        fun parse(text: String): Pairing? = runCatching {
            val o = JSONObject(text)
            val listed = o.optJSONArray("urls")?.let { a -> (0 until a.length()).map { a.getString(it) } } ?: emptyList()
            val single = if (o.has("url")) listOf(o.getString("url")) else emptyList()
            val urls = mergeUrls(if (listed.isNotEmpty()) listed else single, emptyList())
            val token = o.getString("token")
            require(urls.isNotEmpty())
            require(token.length >= 32)
            Pairing(urls, token)
        }.getOrNull()

        /** Stored prefs: a JSON array string under "urls", or the legacy single "url". */
        fun fromStored(urlsJson: String?, legacyUrl: String?, token: String?): Pairing? = runCatching {
            val urls = if (urlsJson != null) {
                val a = JSONArray(urlsJson)
                mergeUrls((0 until a.length()).map { a.getString(it) }, emptyList())
            } else mergeUrls(listOfNotNull(legacyUrl), emptyList())
            if (urls.isEmpty() || token == null) null else Pairing(urls, token)
        }.getOrNull()
    }
}

data class Status(
    val state: String,
    val url: String?,
    val uptimeS: Long?,
    val lastError: String?,
    val processes: List<Pair<String, Boolean>>,
    val connections: Int?,
    val rooms: Int?,
    val maxConnections: Int?,
    val maxRooms: Int?,
    val cpuPercent: Double,
    val memUsedMb: Long,
    val memTotalMb: Long,
    val commit: String? = null,
    /** RFC 3339 time of the last good database backup; null if none yet. */
    val backupAt: String? = null,
    val backupError: String? = null,
    /** null when an older daemon does not report it. */
    val backupConfigured: Boolean? = null,
) {
    companion object {
        fun parse(o: JSONObject): Status {
            val game = o.optJSONObject("game")
            val pc = o.optJSONObject("pc") ?: JSONObject()
            val procs = o.optJSONArray("processes") ?: JSONArray()
            return Status(
                state = o.optString("state", "unknown"),
                url = o.optStringOrNull("url"),
                uptimeS = if (o.isNull("uptime_s")) null else o.optLong("uptime_s"),
                lastError = o.optStringOrNull("last_error"),
                processes = (0 until procs.length()).map {
                    val p = procs.getJSONObject(it)
                    p.optString("name") to p.optBoolean("alive")
                },
                connections = game?.optIntOrNull("connections"),
                rooms = game?.optIntOrNull("rooms"),
                maxConnections = game?.optIntOrNull("max_connections"),
                maxRooms = game?.optIntOrNull("max_rooms"),
                cpuPercent = pc.optDouble("cpu_percent", 0.0),
                memUsedMb = pc.optLong("mem_used_mb"),
                memTotalMb = pc.optLong("mem_total_mb"),
                commit = o.optStringOrNull("commit"),
                backupAt = o.optStringOrNull("last_backup_at"),
                backupError = o.optStringOrNull("last_backup_error"),
                backupConfigured = when {
                    !o.isNull("backup_enabled") -> o.optBoolean("backup_enabled")
                    !o.isNull("backup_configured") -> o.optBoolean("backup_configured")
                    else -> null
                },
            )
        }
    }
}

/** One-line backup state for the dashboard. [nowMs] is injectable for tests. */
fun backupLine(s: Status, nowMs: Long = System.currentTimeMillis()): String {
    s.backupError?.let { return "백업 오류: $it" }
    val at = s.backupAt?.let { parseUtcMillis(it) }
    if (at != null) {
        val min = ((nowMs - at) / 60_000).coerceAtLeast(0)
        val ago = when {
            min < 1 -> "방금"
            min < 60 -> "${min}분 전"
            min < 24 * 60 -> "${min / 60}시간 전"
            else -> java.text.SimpleDateFormat("M월 d일 HH:mm", java.util.Locale.KOREA).format(java.util.Date(at))
        }
        return "백업: $ago"
    }
    return if (s.backupConfigured == true) "백업: 대기 중" else "백업: 설정 안 됨"
}

/** `2026-12-01T09:45:00Z` to epoch millis; null if it does not parse. */
internal fun parseUtcMillis(text: String): Long? = try {
    val f = java.text.SimpleDateFormat("yyyy-MM-dd'T'HH:mm:ss'Z'", java.util.Locale.US)
    f.timeZone = java.util.TimeZone.getTimeZone("UTC")
    f.parse(text)?.time
} catch (e: java.text.ParseException) {
    null
}

data class Event(val at: Long, val kind: String, val detail: String)

private fun JSONObject.optStringOrNull(k: String) = if (isNull(k)) null else optString(k)
private fun JSONObject.optIntOrNull(k: String) = if (isNull(k) || !has(k)) null else optInt(k)

class ApiError(message: String) : Exception(message)

/** Tailscale addresses: 100.64.0.0/10 (IPv4) and fd7a:115c:a1e0::/48 (IPv6). */
fun isTailnetAddress(b: ByteArray): Boolean = when (b.size) {
    4 -> (b[0].toInt() and 0xff) == 100 && (b[1].toInt() and 0xc0) == 64
    16 -> (b[0].toInt() and 0xff) == 0xfd && (b[1].toInt() and 0xff) == 0x7a &&
        (b[2].toInt() and 0xff) == 0x11 && (b[3].toInt() and 0xff) == 0x5c &&
        (b[4].toInt() and 0xff) == 0xa1 && (b[5].toInt() and 0xff) == 0xe0
    else -> false
}

/**
 * Resolves [base] and connects only to a Tailscale address. With Funnel on, the PC's
 * MagicDNS name also has public DNS records (Funnel relays); without Tailscale DNS the
 * phone would send the token there. Those names count as unreachable.
 */
fun tailnetUrl(base: String, path: String): URL {
    val u = URL(base + path)
    val addr = java.net.InetAddress.getAllByName(u.host).firstOrNull { isTailnetAddress(it.address) }
        ?: throw UnknownHostException("${u.host} is not a Tailscale address")
    val host = addr.hostAddress?.let { if (':' in it) "[${it.substringBefore('%')}]" else it }
    return URL(u.protocol, host, u.port, u.file)
}

class Api(pairing: Pairing, private val onUrlsChanged: (List<String>) -> Unit = {}) {
    private val token = pairing.token
    @Volatile private var urls: List<String> = pairing.urls

    private fun callOne(base: String, method: String, path: String): String {
        val c = tailnetUrl(base, path).openConnection() as HttpURLConnection
        try {
            c.requestMethod = method
            c.connectTimeout = 4_000
            c.readTimeout = 20_000
            c.setRequestProperty("Authorization", "Bearer $token")
            if (method == "POST") { c.doOutput = true; c.outputStream.close() }
            return when (val code = c.responseCode) {
                200 -> c.inputStream.bufferedReader().readText()
                401 -> throw ApiError("인증 실패: QR로 다시 연결하세요")
                else -> throw ApiError("오류 $code")
            }
        } finally {
            c.disconnect()
        }
    }

    /** Tries the last-good url first, then the rest, on connection failures only. */
    private suspend fun <T> withUrls(block: (String) -> T): T = withContext(Dispatchers.IO) {
        val order = urls
        for (base in order) {
            try {
                val result = block(base)
                if (base != order.first()) setUrls(listOf(base) + order.filter { it != base })
                return@withContext result
            } catch (e: ConnectException) {
            } catch (e: SocketTimeoutException) {
            } catch (e: UnknownHostException) {
            }
        }
        throw ApiError("PC에 연결할 수 없습니다. 휴대폰과 PC 모두 Tailscale이 켜져 있는지 확인하세요. 켜져 있는데도 안 되면 휴대폰 Tailscale을 껐다 켜 보세요.")
    }

    private suspend fun call(method: String, path: String): String = withUrls { callOne(it, method, path) }

    /** Latest phone app build on the PC. */
    suspend fun appVersion(): AppUpdate = AppUpdate.parse(JSONObject(call("GET", "/app/version")))

    /** Downloads the APK into [dest]; [onProgress] gets bytes read so far. */
    suspend fun downloadApk(dest: java.io.File, onProgress: (Long) -> Unit) = withUrls { base ->
        val c = tailnetUrl(base, "/app/apk").openConnection() as HttpURLConnection
        try {
            c.connectTimeout = 4_000
            c.readTimeout = 30_000
            c.setRequestProperty("Authorization", "Bearer $token")
            when (val code = c.responseCode) {
                200 -> {}
                401 -> throw ApiError("인증 실패: QR로 다시 연결하세요")
                404 -> throw ApiError("PC에 빌드된 앱이 없습니다")
                else -> throw ApiError("오류 $code")
            }
            c.inputStream.use { input ->
                dest.outputStream().use { out ->
                    val buf = ByteArray(64 * 1024)
                    var total = 0L
                    while (true) {
                        val n = input.read(buf)
                        if (n < 0) break
                        out.write(buf, 0, n)
                        total += n
                        onProgress(total)
                    }
                }
            }
        } finally {
            c.disconnect()
        }
    }

    private fun setUrls(new: List<String>) {
        if (new != urls) { urls = new; onUrlsChanged(new) }
    }

    /** Merge addresses the daemon reports (new first) into the stored list. */
    internal fun mergeRemoteUrls(remote: List<String>) {
        setUrls(mergeUrls(remote, urls))
    }

    suspend fun status(): Status {
        val o = JSONObject(call("GET", "/status"))
        o.optJSONArray("remote_urls")?.let { a -> mergeRemoteUrls((0 until a.length()).map { a.getString(it) }) }
        return Status.parse(o)
    }
    suspend fun start() = Status.parse(JSONObject(call("POST", "/start")))
    suspend fun stop() = Status.parse(JSONObject(call("POST", "/stop")))
    suspend fun restart() = Status.parse(JSONObject(call("POST", "/restart")))
    suspend fun logs(proc: String) = call("GET", "/logs?proc=$proc&lines=200")
    suspend fun events(): List<Event> {
        val a = JSONArray(call("GET", "/events"))
        return (0 until a.length()).map {
            val o = a.getJSONObject(it)
            Event(o.optLong("at"), o.optString("kind"), o.optString("detail"))
        }
    }
}
