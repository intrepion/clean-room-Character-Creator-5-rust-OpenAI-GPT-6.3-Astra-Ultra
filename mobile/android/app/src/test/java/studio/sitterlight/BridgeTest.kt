package studio.sitterlight

import java.io.File
import org.junit.Assert.*
import org.junit.Test

class BridgeTest {
    @Test fun editsAreReplayedInTheRealRustLibrary() {
        val original = File(System.getProperty("fixture")).readBytes()
        fun view(bytes: ByteArray) = Bridge.call(bytes, """{"op":"view"}""").decodeToString()
        assertTrue(view(original).contains("500b9782582dd9fa7e39bde664f463166676df8f27315ca485571d9379dce87e"))
        val edit = Bridge.call(original, """{"op":"apply","command":{"op":"edit","id":"jaw","value":44}}""")
        assertTrue(view(edit).contains("\"jaw\":44"))
        val undo = Bridge.call(edit, """{"op":"apply","command":{"op":"undo"}}""")
        assertTrue(view(undo).contains("\"jaw\":-16"))
        assertTrue(view(original).contains("\"jaw\":-16"))
        assertTrue(runCatching { view(byteArrayOf()) }.isFailure)
        val glb = Bridge.call(edit, """{"op":"export"}""")
        assertEquals("glTF", glb.copyOf(4).decodeToString())
    }

    @Test fun privateDraftRejectsConflictsAndBadImports() {
        val directory = kotlin.io.path.createTempDirectory().toFile()
        try {
            val file = File(directory, "current.sitterlight")
            val draft = Draft(file)
            draft.resume()
            assertTrue(draft.dirty)
            draft.save()
            val stale = Draft(file)
            stale.resume()
            val changed = File(System.getProperty("fixture")).readBytes()
            draft.install(changed)
            draft.save()
            assertTrue(runCatching { stale.save() }.isFailure)
            stale.resume()
            assertEquals("Rowan", stale.info.getString("name"))
            assertTrue(runCatching { stale.install(byteArrayOf(0)) }.isFailure)
            assertEquals("Rowan", stale.info.getString("name"))
            stale.recover()
            assertEquals("Untitled", stale.info.getString("name"))
            file.writeBytes(byteArrayOf(0))
            val recovered = Draft(file)
            recovered.resume()
            assertTrue(recovered.dirty)
            assertEquals("Untitled", recovered.info.getString("name"))
            assertTrue(runCatching { recovered.save() }.isFailure)
            assertArrayEquals(byteArrayOf(0), file.readBytes())
            assertTrue(runCatching { Draft.read(ByteArray(2 * 1024 * 1024 + 1).inputStream()) }.isFailure)
        } finally {
            directory.deleteRecursively()
        }
    }
}
