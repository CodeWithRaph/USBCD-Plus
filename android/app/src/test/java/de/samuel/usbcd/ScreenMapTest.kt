package de.samuel.usbcd

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Anordnung der Bildschirme in den Einstellungen (Gegenstück: host/src/screen.rs). */
class ScreenMapTest {
    private val main = DesktopRect(0, 0, 2560, 1440)
    private val left = DesktopRect(-2000, 240, 2000, 1200)

    @Test
    fun everythingFitsWithMargin() {
        val f = MapFit(listOf(main, left), 780f, 420f)
        for (r in listOf(main, left)) {
            assertTrue(f.viewX(r.x) > 50 && f.viewX(r.x + r.w) < 730)
            assertTrue(f.viewY(r.y) > 50 && f.viewY(r.y + r.h) < 370)
        }
    }

    @Test
    fun dropReturnsDesktopPixels() {
        val f = MapFit(listOf(main, left), 780f, 420f)
        assertEquals(-2000.0, f.desktopX(f.viewX(-2000)).toDouble(), 1.0)
        assertEquals(240.0, f.desktopY(f.viewY(240)).toDouble(), 1.0)
    }
}
