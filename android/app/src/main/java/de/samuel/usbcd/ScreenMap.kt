package de.samuel.usbcd

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.RectF
import android.text.TextPaint
import android.text.TextUtils
import android.view.MotionEvent
import android.view.View

/**
 * Anordnung der Bildschirme wie in den Windows-Anzeigeeinstellungen. Nur das Tablet lässt sich
 * ziehen; [onDrop] bekommt die losgelassene Stelle in Desktop-Pixeln.
 */
class ScreenMap(
    context: Context,
    private val onDrag: () -> Unit,
    private val onDrop: (x: Int, y: Int) -> Unit,
) : View(context) {
    private val density = resources.displayMetrics.density
    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val textSize = android.util.TypedValue.applyDimension(
        android.util.TypedValue.COMPLEX_UNIT_SP, 13f, resources.displayMetrics
    )
    private val label = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        typeface = Fonts.get(context, 500)
        textAlign = Paint.Align.CENTER
    }
    private val box = RectF()
    private var state: ScreenState? = null
    private var tablet = DesktopRect(0, 0, 0, 0)
    private var fit: MapFit? = null
    /** Tablet in Ansichts-Pixeln */
    private val tile = RectF()
    private var dragging = false
    private var grabX = 0f
    private var grabY = 0f

    /** [tablet]: Lage laut Entwurf */
    fun show(s: ScreenState?, tablet: DesktopRect?) {
        state = s
        if (tablet != null) this.tablet = tablet
        if (!dragging) layoutTiles()
    }

    private fun layoutTiles() {
        val s = state
        fit = if (s == null || width == 0 || height == 0) {
            null
        } else {
            MapFit(s.screens.map { it.rect } + tablet, width.toFloat(), height.toFloat()).also {
                toView(it, tablet, tile)
            }
        }
        invalidate()
    }

    private fun toView(f: MapFit, r: DesktopRect, out: RectF) {
        val x = f.viewX(r.x)
        val y = f.viewY(r.y)
        out.set(x, y, x + r.w * f.scale, y + r.h * f.scale)
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) = layoutTiles()

    override fun onDraw(canvas: Canvas) {
        val s = state ?: return
        val f = fit ?: return
        s.screens.forEachIndexed { i, p ->
            toView(f, p.rect, box)
            val name = p.name.ifEmpty { if (p.main) context.getString(R.string.screen_main) else "" }
            drawTile(canvas, box, Color.rgb(0x4A, 0x4A, 0x4A), Color.rgb(0xF1, 0xF1, 0xF1), "${i + 1}", name)
        }
        if (!s.mirrored) {
            drawTile(
                canvas, tile, Color.rgb(0xFF, 0xC9, 0x6C), Color.rgb(0x1F, 0x1F, 0x1F),
                "", context.getString(R.string.screen_tablet),
            )
        }
    }

    private fun drawTile(canvas: Canvas, r: RectF, color: Int, text: Int, number: String, name: String) {
        val gap = 1.5f * density
        val corner = 6f * density
        fill.color = color
        canvas.drawRoundRect(r.left + gap, r.top + gap, r.right - gap, r.bottom - gap, corner, corner, fill)
        label.color = text
        // lange Namen erst verkleinern, dann kürzen
        val room = r.width() - 12f * density
        label.textSize = textSize
        label.textSize = (textSize * room / label.measureText(name)).coerceIn(textSize * 0.7f, textSize)
        val shown = TextUtils.ellipsize(name, label, room, TextUtils.TruncateAt.END)
        val middle = r.centerY() - (label.ascent() + label.descent()) / 2f
        if (number.isEmpty() || name.isEmpty()) {
            if (name.isEmpty()) label.textSize = textSize * 1.4f
            canvas.drawText(if (name.isEmpty()) number else shown.toString(), r.centerX(), middle, label)
        } else {
            canvas.drawText(shown.toString(), r.centerX(), middle + textSize * 0.75f, label)
            label.textSize = textSize * 1.4f
            canvas.drawText(number, r.centerX(), middle - textSize * 0.5f, label)
        }
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(ev: MotionEvent): Boolean {
        when (ev.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                if (!isEnabled || state?.movable != true || fit == null) return false
                val slop = 12f * density
                if (ev.x < tile.left - slop || ev.x > tile.right + slop ||
                    ev.y < tile.top - slop || ev.y > tile.bottom + slop
                ) return false
                parent.requestDisallowInterceptTouchEvent(true) // nicht scrollen
                dragging = true
                grabX = ev.x - tile.left
                grabY = ev.y - tile.top
                onDrag()
            }
            MotionEvent.ACTION_MOVE -> if (dragging) {
                // Mitte bleibt in der Ansicht, damit das Tablet erreichbar bleibt
                val halfW = tile.width() / 2
                val halfH = tile.height() / 2
                val cx = (ev.x - grabX + halfW).coerceIn(0f, width.toFloat())
                val cy = (ev.y - grabY + halfH).coerceIn(0f, height.toFloat())
                tile.offsetTo(cx - halfW, cy - halfH)
                invalidate()
            }
            MotionEvent.ACTION_UP -> if (dragging) {
                dragging = false
                fit?.let { onDrop(it.desktopX(tile.left), it.desktopY(tile.top)) }
            }
            MotionEvent.ACTION_CANCEL -> if (dragging) {
                dragging = false
                fit?.let { onDrop(tablet.x, tablet.y) }
            }
        }
        return true
    }
}
