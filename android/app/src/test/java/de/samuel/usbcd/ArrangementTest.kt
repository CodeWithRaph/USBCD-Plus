package de.samuel.usbcd

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** Lage des Tablets im Entwurf (Gegenstück: Tests in host/src/screen.rs). */
class ArrangementTest {
    private val laptop = DesktopRect(0, 0, 1920, 1080)
    private val dell = DesktopRect(1920, 0, 2560, 1440)

    @Test
    fun snapsLikeThePc() {
        // dieselben Werte wie drop_snaps_to_free_edge in screen.rs
        assertEquals(Spot(0, Side.LEFT, 0), Spot.nearest(DesktopRect(-2100, 40, 2000, 1200), listOf(laptop, dell)))
        assertNull(Spot.nearest(DesktopRect(0, 0, 2000, 1200), emptyList()))
    }

    @Test
    fun keepsAlignmentWhenResized() {
        val spot = Spot(0, Side.LEFT, 1080 - 1200) // unten bündig
        assertEquals(Align.END, spot.align(laptop, 2000, 1200))
        val small = spot.resized(laptop, 2000 to 1200, 1600 to 960)
        assertEquals(DesktopRect(-1600, 120, 1600, 960), small.rect(laptop, 1600, 960))
    }

    @Test
    fun readsCurrentPlacement() {
        for (spot in listOf(Spot(0, Side.LEFT, 33), Spot(1, Side.BELOW, -500), Spot(1, Side.RIGHT, 240))) {
            val on = listOf(laptop, dell)[spot.screen]
            assertEquals(spot, Spot.of(spot.rect(on, 2000, 1200), listOf(laptop, dell)))
        }
        assertNull(Spot.of(DesktopRect(9000, 0, 2000, 1200), listOf(laptop, dell)))
    }
}
