package de.samuel.usbcd

import org.json.JSONArray
import org.json.JSONObject

/** Rechteck in Windows-Desktop-Pixeln. */
data class DesktopRect(val x: Int, val y: Int, val w: Int, val h: Int)

data class PcScreen(val rect: DesktopRect, val name: String, val main: Boolean)

/** Stand des Tablet-Monitors in Windows (T_SCREEN, siehe host/src/screen.rs). */
data class ScreenState(
    val tablet: DesktopRect,
    val screens: List<PcScreen>,
    /** Windows spiegelt („Duplizieren“): nichts einstellbar */
    val mirrored: Boolean,
    /** false: gespiegelt oder das Tablet ist selbst der Hauptbildschirm */
    val movable: Boolean,
    val modes: List<Pair<Int, Int>>,
    val scales: List<Int>,
    val scale: Int,
    val recommended: Int,
    val locked: Boolean,
    /** für dieses Tablet schon einmal eingestellt */
    val saved: Boolean,
    /** neue Anzeige auf Probe: Sekunden, bis die alte zurückkommt; null = keine Rückfrage */
    val trial: Int?,
    val brightness: Int,
) {
    companion object {
        fun parse(j: JSONObject): ScreenState {
            fun rect(a: JSONArray) = DesktopRect(a.getInt(0), a.getInt(1), a.getInt(2), a.getInt(3))
            fun <T> JSONArray.items(f: (Int) -> T) = (0 until length()).map(f)
            val screens = j.getJSONArray("screens")
            val modes = j.getJSONArray("modes")
            val scales = j.getJSONArray("scales")
            return ScreenState(
                tablet = rect(j.getJSONArray("tablet")),
                screens = screens.items {
                    val s = screens.getJSONObject(it)
                    PcScreen(rect(s.getJSONArray("rect")), s.optString("name"), s.optBoolean("main"))
                },
                mirrored = j.optBoolean("mirrored"),
                movable = j.optBoolean("movable"),
                modes = modes.items { modes.getJSONArray(it).run { getInt(0) to getInt(1) } },
                scales = scales.items { scales.getInt(it) },
                scale = j.optInt("scale"),
                recommended = j.optInt("recommended"),
                locked = j.optBoolean("locked"),
                saved = j.optBoolean("saved"),
                trial = if (j.isNull("trial")) null else j.getInt("trial"),
                brightness = j.optInt("brightness", 100),
            )
        }
    }
}

/** Abbildung Desktop → Ansicht: alles sichtbar und mittig, mit Rand zum Ablegen auf jeder Seite. */
class MapFit(rects: List<DesktopRect>, viewW: Float, viewH: Float) {
    private val left = rects.minOf { it.x }
    private val top = rects.minOf { it.y }
    private val w = rects.maxOf { it.x + it.w } - left
    private val h = rects.maxOf { it.y + it.h } - top
    val scale: Float = minOf(viewW * (1 - 2 * MARGIN) / w, viewH * (1 - 2 * MARGIN) / h)
    private val dx = (viewW - w * scale) / 2
    private val dy = (viewH - h * scale) / 2

    fun viewX(x: Int): Float = (x - left) * scale + dx
    fun viewY(y: Int): Float = (y - top) * scale + dy
    fun desktopX(v: Float): Int = Math.round((v - dx) / scale) + left
    fun desktopY(v: Float): Int = Math.round((v - dy) / scale) + top

    private companion object {
        const val MARGIN = 0.14f
    }
}
