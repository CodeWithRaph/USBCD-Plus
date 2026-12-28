package de.samuel.usbcd

enum class Side { LEFT, RIGHT, ABOVE, BELOW }

enum class Align { START, CENTER, END, FREE }

/**
 * Lage des Tablets an einem anderen Bildschirm – dieselbe Rechnung wie in host/src/screen.rs,
 * damit der Entwurf auf dem Tablet dort landet, wo der PC ihn hinlegt.
 *
 * @param screen Index in [ScreenState.screens]
 * @param offset Versatz entlang der Kante (0 = oben bzw. links bündig)
 */
data class Spot(val screen: Int, val side: Side, val offset: Int) {
    private val upright get() = side == Side.LEFT || side == Side.RIGHT

    fun rect(on: DesktopRect, w: Int, h: Int): DesktopRect = when (side) {
        Side.LEFT -> DesktopRect(on.x - w, on.y + offset, w, h)
        Side.RIGHT -> DesktopRect(on.x + on.w, on.y + offset, w, h)
        Side.ABOVE -> DesktopRect(on.x + offset, on.y - h, w, h)
        Side.BELOW -> DesktopRect(on.x + offset, on.y + on.h, w, h)
    }

    fun align(on: DesktopRect, w: Int, h: Int): Align {
        val free = if (upright) on.h - h else on.w - w
        return when (offset) {
            0 -> Align.START
            free -> Align.END
            free / 2 -> Align.CENTER
            else -> Align.FREE
        }
    }

    /** Neue Größe des Tablets: bündig bleibt bündig. */
    fun resized(on: DesktopRect, old: Pair<Int, Int>, new: Pair<Int, Int>): Spot {
        val free = if (upright) on.h - new.second else on.w - new.first
        val own = if (upright) new.second else new.first
        val moved = when (align(on, old.first, old.second)) {
            Align.START -> 0
            Align.END -> free
            Align.CENTER -> free / 2
            Align.FREE -> offset
        }
        return copy(offset = moved.coerceIn(MIN_CONTACT - own, free + own - MIN_CONTACT))
    }

    companion object {
        /** So viele Pixel Kante teilen sich zwei Bildschirme mindestens. */
        private const val MIN_CONTACT = 64

        private fun overlaps(a: DesktopRect, b: DesktopRect) =
            a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h

        /** Losgelassen bei ([tile].x, [tile].y): nächste freie Kante; fast bündig oder mittig rastet ein. */
        fun nearest(tile: DesktopRect, screens: List<DesktopRect>): Spot? {
            var best: Spot? = null
            var bestDistance = Long.MAX_VALUE
            screens.forEachIndexed { i, on ->
                for (side in Side.entries) {
                    val upright = side == Side.LEFT || side == Side.RIGHT
                    val raw = if (upright) tile.y - on.y else tile.x - on.x
                    val own = if (upright) tile.h else tile.w
                    val other = if (upright) on.h else on.w
                    val offset = (listOf(0, other - own, (other - own) / 2)
                        .filter { Math.abs(raw - it) <= other / 16 }
                        .minByOrNull { Math.abs(raw - it) } ?: raw)
                        .coerceIn(MIN_CONTACT - own, other - MIN_CONTACT)
                    val spot = Spot(i, side, offset)
                    val r = spot.rect(on, tile.w, tile.h)
                    if (screens.any { overlaps(r, it) }) continue
                    val dx = (r.x - tile.x).toLong()
                    val dy = (r.y - tile.y).toLong()
                    if (dx * dx + dy * dy < bestDistance) {
                        bestDistance = dx * dx + dy * dy
                        best = spot
                    }
                }
            }
            return best
        }

        /** Jetzige Lage in Windows: die Kante, die das Tablet berührt. */
        fun of(tile: DesktopRect, screens: List<DesktopRect>): Spot? {
            screens.forEachIndexed { i, on ->
                for (side in Side.entries) {
                    val offset = if (side == Side.LEFT || side == Side.RIGHT) tile.y - on.y else tile.x - on.x
                    val spot = Spot(i, side, offset)
                    val along = if (spot.upright) offset > -tile.h && offset < on.h else offset > -tile.w && offset < on.w
                    if (along && spot.rect(on, tile.w, tile.h) == tile) return spot
                }
            }
            return null
        }
    }
}

/** Einstellungen, die erst mit „Anwenden“ an den PC gehen. */
data class Draft(val size: Pair<Int, Int>, val scale: Int, val spot: Spot?, val locked: Boolean) {
    fun rect(s: ScreenState): DesktopRect =
        spot?.rect(s.screens[spot.screen].rect, size.first, size.second)
            ?: s.tablet.copy(w = size.first, h = size.second)

    fun withSize(s: ScreenState, new: Pair<Int, Int>): Draft =
        copy(size = new, spot = spot?.resized(s.screens[spot.screen].rect, size, new))

    companion object {
        fun of(s: ScreenState) = Draft(
            size = s.tablet.w to s.tablet.h,
            scale = s.scale,
            spot = if (s.movable) Spot.of(s.tablet, s.screens.map { it.rect }) else null,
            locked = s.locked,
        )
    }
}
