package de.samuel.usbcd

import android.view.KeyEvent
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Tastatur des Tablets: Nachrichtenformat (host/src/keyboard.rs) und hängende Tasten. */
class KeyForwarderTest {
    private val sent = mutableListOf<Pair<List<Byte>, Boolean>>()
    private val keys = KeyForwarder { b, droppable -> sent += b.toList() to droppable }

    private fun down(code: Int, repeat: Int = 0, active: Boolean = true) =
        keys.handle(KeyEvent.ACTION_DOWN, code, repeat, active)

    private fun up(code: Int, active: Boolean = true) = keys.handle(KeyEvent.ACTION_UP, code, 0, active)

    @Test
    fun message() {
        assertArrayEquals(byteArrayOf(3, 1, 0, 30), KeyForwarder.keyBytes(true, 30))
        assertArrayEquals(byteArrayOf(3, 0, 1, 0x64), KeyForwarder.keyBytes(false, 0x164))
    }

    @Test
    fun onlyRepeatsMayBeDropped() {
        assertTrue(down(30))
        assertTrue(down(30, repeat = 1))
        assertTrue(up(30))
        assertEquals(listOf(false, true, false), sent.map { it.second })
    }

    @Test
    fun releaseReachesPcEvenWhenSwitchedOff() {
        down(42)
        assertTrue(up(42, active = false))
        assertEquals(KeyForwarder.keyBytes(false, 42).toList(), sent.last().first)
    }

    @Test
    fun ignoresWhatPcDoesNotKnow() {
        assertFalse(down(30, active = false))
        assertFalse(down(30, repeat = 3)) // vor dem Einschalten gedrückt
        assertFalse(up(30))
        assertFalse(down(0)) // Bildschirmtastatur, Gesten
        assertTrue(sent.isEmpty())
    }

    @Test
    fun focusLossReleasesEverything() {
        down(29)
        down(56)
        sent.clear()
        keys.releaseAll()
        assertEquals(listOf(29, 56).map { KeyForwarder.keyBytes(false, it).toList() }, sent.map { it.first })
        assertFalse(up(29))
    }
}
