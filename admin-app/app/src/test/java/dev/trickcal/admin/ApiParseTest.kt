package dev.trickcal.admin

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ApiParseTest {
    @Test
    fun parsesPairingQr() {
        val token = "a".repeat(40)
        val p = Pairing.parse("""{"url":"http://100.64.0.1:8790/","token":"$token"}""")
        assertEquals(Pairing(listOf("http://100.64.0.1:8790"), token), p)
        assertNull(Pairing.parse("""{"url":"http://x","token":"short"}"""))
        assertNull(Pairing.parse("not json"))
    }

    @Test
    fun parsesNewPairingQrWithUrls() {
        val token = "a".repeat(40)
        val p = Pairing.parse("""{"url":"http://pc.ts.net:8790","urls":["http://pc.ts.net:8790","http://100.64.0.1:8790/"],"token":"$token"}""")
        assertEquals(listOf("http://pc.ts.net:8790", "http://100.64.0.1:8790"), p!!.urls)
        assertEquals("http://pc.ts.net:8790", p.url)
    }

    @Test
    fun migratesStoredPrefs() {
        val token = "a".repeat(40)
        assertEquals(Pairing(listOf("http://1.2.3.4:8790"), token), Pairing.fromStored(null, "http://1.2.3.4:8790", token))
        assertEquals(listOf("http://a:1", "http://b:1"), Pairing.fromStored("""["http://a:1","http://b:1"]""", null, token)!!.urls)
        assertNull(Pairing.fromStored(null, null, token))
    }

    @Test
    fun mergeUrlsDedupesAndCaps() {
        assertEquals(listOf("http://n:1", "http://a:1", "http://b:1"), mergeUrls(listOf("http://n:1", "http://a:1/"), listOf("http://a:1", "http://b:1")))
        assertEquals(4, mergeUrls(listOf("http://1:1", "http://2:1", "http://3:1"), listOf("http://4:1", "http://5:1")).size)
    }

    @Test
    fun parsesRunningStatus() {
        val s = Status.parse(JSONObject("""
            {"state":"running","url":"https://a-b.trycloudflare.com","uptime_s":12,"last_error":null,
             "processes":[{"name":"server","alive":true}],
             "game":{"connections":3,"rooms":1,"max_connections":32,"max_rooms":8,"uptime_s":10,"version":"0.1.0"},
             "pc":{"cpu_percent":12.5,"mem_used_mb":1000,"mem_total_mb":16000},"commit":"abc1234 fix"}
        """))
        assertEquals("running", s.state)
        assertEquals("https://a-b.trycloudflare.com", s.url)
        assertEquals(3, s.connections)
        assertEquals(32, s.maxConnections)
        assertEquals(listOf("server" to true), s.processes)
        assertEquals("abc1234 fix", s.commit)
    }

    @Test
    fun parsesStoppedStatusWithNulls() {
        val s = Status.parse(JSONObject("""{"state":"stopped","url":null,"uptime_s":null,"last_error":null,"processes":[],"game":null,"pc":{}}"""))
        assertNull(s.url)
        assertNull(s.uptimeS)
        assertNull(s.connections)
    }
}
