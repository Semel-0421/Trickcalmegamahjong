package dev.trickcal.admin

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File

class UpdateTest {
    @Test
    fun parsesBuiltVersion() {
        val u = AppUpdate.parse(JSONObject("""{"version_code":7,"version_name":"0.1.7","size":10,"sha256":"ab","built_at":1,"commit":"c","building":false,"last_error":null}"""))
        assertEquals(7L, u.versionCode)
        assertEquals("0.1.7", u.versionName)
        assertNull(u.lastError)
        assertTrue(u.isNewerThan(6))
        assertFalse(u.isNewerThan(7))
    }

    @Test
    fun noBuildYetIsNeverNewer() {
        val u = AppUpdate.parse(JSONObject("""{"version_code":null,"building":true,"last_error":"앱 빌드 실패"}"""))
        assertNull(u.versionCode)
        assertTrue(u.building)
        assertEquals("앱 빌드 실패", u.lastError)
        assertFalse(u.isNewerThan(0))
    }

    @Test
    fun hashesFiles() {
        val f = File.createTempFile("apk", ".bin").apply { writeText("abc"); deleteOnExit() }
        assertEquals("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", sha256Hex(f))
    }
}
