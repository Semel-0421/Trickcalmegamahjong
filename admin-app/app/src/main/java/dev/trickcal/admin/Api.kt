package dev.trickcal.admin

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL

data class Pairing(val url: String, val token: String) {
    companion object {
        /** QR payload from the daemon's /pair page: {"url": "...", "token": "..."}. */
        fun parse(text: String): Pairing? = runCatching {
            val o = JSONObject(text)
            val url = o.getString("url").trimEnd('/')
            val token = o.getString("token")
            require(url.startsWith("http://") || url.startsWith("https://"))
            require(token.length >= 32)
            Pairing(url, token)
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
            )
        }
    }
}

data class Event(val at: Long, val kind: String, val detail: String)

private fun JSONObject.optStringOrNull(k: String) = if (isNull(k)) null else optString(k)
private fun JSONObject.optIntOrNull(k: String) = if (isNull(k) || !has(k)) null else optInt(k)

class ApiError(message: String) : Exception(message)

class Api(private val pairing: Pairing) {
    private suspend fun call(method: String, path: String): String = withContext(Dispatchers.IO) {
        val c = URL(pairing.url + path).openConnection() as HttpURLConnection
        try {
            c.requestMethod = method
            c.connectTimeout = 5_000
            c.readTimeout = 20_000
            c.setRequestProperty("Authorization", "Bearer ${pairing.token}")
            if (method == "POST") { c.doOutput = true; c.outputStream.close() }
            when (val code = c.responseCode) {
                200 -> c.inputStream.bufferedReader().readText()
                401 -> throw ApiError("인증 실패: QR로 다시 연결하세요")
                else -> throw ApiError("오류 $code")
            }
        } finally {
            c.disconnect()
        }
    }

    suspend fun status() = Status.parse(JSONObject(call("GET", "/status")))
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
