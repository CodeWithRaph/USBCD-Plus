package de.samuel.usbcd

import android.annotation.SuppressLint
import android.app.Activity
import android.content.res.ColorStateList
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.RippleDrawable
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.Switch
import android.widget.TextView
import org.json.JSONArray
import org.json.JSONObject

/**
 * Einstellungen des Tablet-Monitors (aus der Benachrichtigung geöffnet): Lage, Auflösung,
 * Skalierung, Helligkeit. Liegt am rechten Rand über dem Bild, das dahinter weiterläuft.
 *
 * Geändert wird zuerst ein Entwurf; „Anwenden“ schickt ihn an den PC. Nur die Helligkeit wirkt
 * sofort. Nach einer neuen Auflösung oder Skalierung fragt das Tablet, ob sie bleiben soll – die
 * Zeit dafür läuft am PC (host/src/screen.rs), der auch ohne Antwort zurückstellt.
 */
@SuppressLint("SetTextI18n")
class ScreenPanel(
    private val activity: Activity,
    /** Änderung an den PC (T_SCREEN_SET) */
    private val send: (JSONObject) -> Unit,
    /** Helligkeit in Prozent sofort anwenden */
    private val onBrightness: (Int) -> Unit,
    /** Einstellungen gehen auf – auch von selbst, wegen der Rückfrage */
    private val onOpen: () -> Unit,
) {
    private val density = activity.resources.displayMetrics.density
    private var connected = false
    /** Stand in Windows; null = noch keiner vom PC */
    var state: ScreenState? = null
        private set
    /** Stand in Windows als Entwurf – zum Vergleich mit [draft] */
    private var applied: Draft? = null
    private var draft: Draft? = null
    private var sliding = false
    /** Darstellung wird gerade gefüllt: Schalter meldet keine Änderung */
    private var filling = false

    val isOpen: Boolean get() = view.visibility == View.VISIBLE

    private val map = ScreenMap(
        activity,
        onDrag = { relation.setText(R.string.screen_release) },
        onDrop = { x, y -> drop(x, y) },
    ).apply { background = rounded(MAP, 16) }
    private val relation = text(15f, TEXT)
    private val sizeHint = text(13f, MUTED)
    private val sizes = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL }
    private val scales = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL }
    private val brightnessText = text(15f, TEXT)
    private val brightness = SeekBar(activity).apply {
        min = 5
        max = 100
        progressTintList = ColorStateList.valueOf(ACCENT)
        thumbTintList = ColorStateList.valueOf(ACCENT)
        contentDescription = activity.getString(R.string.screen_brightness)
        setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
            override fun onProgressChanged(bar: SeekBar, value: Int, fromUser: Boolean) {
                brightnessText.text = "$value %"
                if (!fromUser) return
                onBrightness(value)
                // Tasten und Bedienungshilfen ändern den Wert ohne „Start“ und „Stopp“
                if (!sliding) send(JSONObject().put("brightness", value))
            }

            override fun onStartTrackingTouch(bar: SeekBar) {
                sliding = true
            }

            override fun onStopTrackingTouch(bar: SeekBar) {
                sliding = false
                send(JSONObject().put("brightness", bar.progress))
            }
        })
    }
    private val lockHint = text(13f, MUTED)
    private val lock = Switch(activity).apply {
        contentDescription = activity.getString(R.string.screen_lock)
        thumbTintList = onOff(ACCENT, Color.LTGRAY)
        trackTintList = onOff(ACCENT, Color.GRAY)
        setOnCheckedChangeListener { _, on -> if (!filling) edit { it.copy(locked = on) } }
    }
    private val cancel = pill(R.string.screen_cancel) { reset() }
    private val confirm = pill(R.string.screen_apply) { applyDraft() }
    private val controls = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL }
    private val sheet: View = buildSheet()

    private val trialText = text(17f, ACCENT)
    private val trialTime = text(16f, TEXT)
    private val dialog: View = buildDialog()

    /** Ganze Fläche: Tippen neben die Einstellungen schließt sie. */
    val view: View = FrameLayout(activity).apply {
        visibility = View.GONE
        setOnClickListener { if (dialog.visibility != View.VISIBLE) close() }
        val room = activity.resources.displayMetrics.widthPixels - dp(32)
        addView(sheet, FrameLayout.LayoutParams(minOf(dp(464), room), -1, Gravity.END).apply {
            setMargins(dp(16), dp(16), dp(16), dp(16))
        })
        addView(dialog, FrameLayout.LayoutParams(minOf(dp(480), room), -2, Gravity.CENTER))
    }

    fun open() {
        if (isOpen) return
        show()
        reset()
    }

    private fun show() {
        if (isOpen) return
        view.visibility = View.VISIBLE
        onOpen()
    }

    /** Schließt; ein nicht angewendeter Entwurf verfällt. */
    fun close() {
        if (!isOpen) return
        view.visibility = View.GONE
        reset()
    }

    /** „Zurück“: bei der Rückfrage die alte Anzeige, sonst schließen. */
    fun back() {
        if (state?.trial != null) answer(false) else close()
    }

    /** Verbindung zum PC steht bzw. ist beendet (auch nach jedem Neustart der Übertragung). */
    fun setConnected(on: Boolean) {
        connected = on
        if (!on) {
            state = null
            reset()
        }
    }

    fun onState(j: JSONObject) {
        if (!connected) return
        val s = ScreenState.parse(j)
        val now = Draft.of(s)
        // eigene, noch nicht angewendete Änderungen behalten – außer der Aufbau ist ein anderer
        val keep = draft != applied && state?.screens == s.screens && s.trial == null && !s.mirrored
        state = s
        applied = now
        if (!keep) draft = now
        if (s.trial != null) show()
        fill()
    }

    // --- Entwurf -----------------------------------------------------------------------

    private fun reset() {
        applied = state?.let { Draft.of(it) }
        draft = applied
        fill()
    }

    private fun edit(change: (Draft) -> Draft) {
        draft = draft?.let(change)
        fill()
    }

    private fun drop(x: Int, y: Int) {
        val s = state ?: return
        edit { d ->
            val tile = DesktopRect(x, y, d.size.first, d.size.second)
            d.copy(spot = Spot.nearest(tile, s.screens.map { it.rect }) ?: d.spot)
        }
    }

    private fun applyDraft() {
        val s = state ?: return
        val d = draft ?: return
        val from = applied ?: return
        val j = JSONObject().put("locked", d.locked)
        if (d.size != from.size) j.put("size", JSONArray().put(d.size.first).put(d.size.second))
        if (d.scale != from.scale) j.put("scale", d.scale)
        if (d.spot != from.spot) d.rect(s).let { j.put("pos", JSONArray().put(it.x).put(it.y)) }
        send(j)
        // ab jetzt gilt, was der PC meldet
        applied = d
        fill()
    }

    private fun answer(keep: Boolean) = send(JSONObject().put("keep", keep))

    // --- Darstellung -------------------------------------------------------------------

    private fun fill() {
        val s = state
        val d = draft
        filling = true
        val usable = s != null && !s.mirrored
        map.show(s, if (s != null && d != null) d.rect(s) else null)
        relation.text = relationText(s, d)
        rows(sizes, s?.modes ?: emptyList(), 4, { it == d?.size }, { "${it.first} × ${it.second}" }) { m ->
            edit { it.withSize(s!!, m) }
        }
        sizeHint.setText(if (s == null || d?.size == s.modes.firstOrNull()) R.string.screen_native else R.string.screen_lighter)
        rows(scales, s?.scales ?: emptyList(), 6, { it == d?.scale }, { "$it %" }) { v -> edit { it.copy(scale = v) } }
        if (d != null) lock.isChecked = d.locked
        lockHint.setText(if (d?.locked != false) R.string.screen_lock_on else R.string.screen_lock_off)
        if (s != null && !sliding) brightness.progress = s.brightness
        setEnabled(controls, usable)
        // der Grund, warum nichts geht, bleibt gut lesbar
        for (i in 0 until controls.childCount) {
            controls.getChildAt(i).let { it.alpha = if (usable || it === relation) 1f else 0.4f }
        }

        val changed = d != applied
        // noch nie eingestellt: auch der jetzige Stand lässt sich festhalten
        val canApply = usable && (changed || (s?.saved == false && d?.locked == true))
        look(confirm, canApply, if (canApply) ACCENT else BUTTON, if (canApply) DARK else MUTED)
        confirm.setText(if (usable && !canApply) R.string.screen_applied else R.string.screen_apply)
        look(cancel, usable && changed, BUTTON, if (changed) TEXT else MUTED)

        val left = s?.trial
        dialog.visibility = if (left != null) View.VISIBLE else View.GONE
        sheet.visibility = if (left != null) View.GONE else View.VISIBLE
        if (s != null && left != null) {
            trialText.text = activity.getString(R.string.screen_trial_values, s.tablet.w, s.tablet.h, s.scale)
            trialTime.text = activity.getString(R.string.screen_trial_time, left)
        }
        filling = false
    }

    private fun relationText(s: ScreenState?, d: Draft?): String {
        val spot = d?.spot
        if (s == null) return activity.getString(R.string.waiting)
        if (s.mirrored) return activity.getString(R.string.screen_mirrored)
        if (!s.movable || spot == null) return activity.getString(R.string.screen_fixed)
        val side = when (spot.side) {
            Side.LEFT -> R.string.screen_left_of
            Side.RIGHT -> R.string.screen_right_of
            Side.ABOVE -> R.string.screen_above
            Side.BELOW -> R.string.screen_below
        }
        val upright = spot.side == Side.LEFT || spot.side == Side.RIGHT
        val align = when (spot.align(s.screens[spot.screen].rect, d.size.first, d.size.second)) {
            Align.START -> if (upright) R.string.screen_align_top else R.string.screen_align_left
            Align.CENTER -> R.string.screen_align_center
            Align.END -> if (upright) R.string.screen_align_bottom else R.string.screen_align_right
            Align.FREE -> null
        }
        val where = activity.getString(side, spot.screen + 1)
        return if (align == null) where else "$where, ${activity.getString(align)}"
    }

    /** Auswahlknöpfe in Reihen zu [perRow]. */
    private fun <T> rows(
        into: LinearLayout, items: List<T>, perRow: Int, on: (T) -> Boolean, label: (T) -> String, pick: (T) -> Unit,
    ) {
        into.removeAllViews()
        items.chunked(perRow).forEachIndexed { r, part ->
            val row = LinearLayout(activity)
            for (i in 0 until if (items.size > perRow) perRow else part.size) {
                val item = part.getOrNull(i)
                val v = if (item == null) View(activity) else button(label(item), 14f) { pick(item) }.apply {
                    isSelected = on(item)
                    if (isSelected) look(this, true, ACCENT, DARK, 12)
                }
                row.addView(v, LinearLayout.LayoutParams(0, dp(44), 1f).apply { if (i > 0) leftMargin = dp(6) })
            }
            into.addView(row, spaced(if (r > 0) 6 else 0))
        }
    }

    // --- Aufbau ----------------------------------------------------------------------

    private fun buildSheet(): View {
        val head = LinearLayout(activity).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(ImageView(activity).apply { setImageResource(R.drawable.logo) }, LinearLayout.LayoutParams(dp(40), dp(40)))
            addView(
                text(22f, TEXT).apply { setText(R.string.screen_title) },
                LinearLayout.LayoutParams(0, -2, 1f).apply { leftMargin = dp(8) },
            )
            addView(button("✕", 16f) { close() }.apply {
                contentDescription = activity.getString(R.string.screen_close)
                look(this, true, BUTTON, TEXT, 24)
            }, LinearLayout.LayoutParams(dp(48), dp(48)))
        }
        val keep = LinearLayout(activity).apply {
            gravity = Gravity.CENTER_VERTICAL
            background = rounded(CARD, 16)
            setPadding(dp(16), dp(10), dp(16), dp(10))
            minimumHeight = dp(64)
            addView(LinearLayout(activity).apply {
                orientation = LinearLayout.VERTICAL
                addView(text(16f, TEXT).apply { setText(R.string.screen_lock) })
                addView(lockHint)
            }, LinearLayout.LayoutParams(0, -2, 1f))
            addView(lock)
            setOnClickListener { lock.toggle() }
        }
        controls.apply {
            addView(map, LinearLayout.LayoutParams(-1, dp(208)))
            addView(relation, spaced(8))
            addView(section(R.string.screen_resolution, sizeHint), spaced(16))
            addView(sizes, spaced(8))
            addView(
                section(R.string.screen_scale, text(13f, MUTED).apply { setText(R.string.screen_scale_hint) }), spaced(16),
            )
            addView(scales, spaced(8))
            addView(section(R.string.screen_brightness, brightnessText), spaced(16))
            addView(brightness, spaced(0).apply { height = dp(44) })
            addView(keep, spaced(10))
        }
        val foot = LinearLayout(activity).apply {
            addView(cancel, LinearLayout.LayoutParams(0, dp(48), 1f))
            addView(confirm, LinearLayout.LayoutParams(0, dp(48), 1.6f).apply { leftMargin = dp(10) })
        }
        return LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            background = rounded(DARK, 28)
            isClickable = true // Tippen auf die Fläche schließt nicht
            setPadding(dp(20), dp(16), dp(20), dp(20))
            addView(head)
            addView(ScrollView(activity).apply { addView(controls) }, LinearLayout.LayoutParams(-1, 0, 1f).apply {
                topMargin = dp(12)
                bottomMargin = dp(12)
            })
            addView(foot)
        }
    }

    private fun buildDialog(): View = LinearLayout(activity).apply {
        orientation = LinearLayout.VERTICAL
        visibility = View.GONE
        background = rounded(DARK, 28)
        isClickable = true
        setPadding(dp(28), dp(28), dp(28), dp(28))
        addView(text(26f, TEXT).apply { setText(R.string.screen_trial_title) })
        addView(trialText, spaced(14))
        addView(trialTime, spaced(14))
        addView(LinearLayout(activity).apply {
            addView(pill(R.string.screen_trial_back) { answer(false) }, LinearLayout.LayoutParams(0, dp(52), 1f))
            addView(
                pill(R.string.screen_trial_keep) { answer(true) }.apply { look(this, true, ACCENT, DARK) },
                LinearLayout.LayoutParams(0, dp(52), 1.6f).apply { leftMargin = dp(10) },
            )
        }, spaced(24))
    }

    private fun setEnabled(v: View, on: Boolean) {
        v.isEnabled = on
        if (v is ViewGroup) for (i in 0 until v.childCount) setEnabled(v.getChildAt(i), on)
    }

    private fun dp(v: Int) = (v * density).toInt()

    private fun spaced(top: Int) = LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(top) }

    private fun rounded(color: Int, radius: Int) = GradientDrawable().apply {
        cornerRadius = dp(radius).toFloat()
        setColor(color)
    }

    private fun onOff(on: Int, off: Int) =
        ColorStateList(arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()), intArrayOf(on, off))

    private fun text(size: Float, color: Int) = TextView(activity).apply {
        typeface = Fonts.get(activity, 500)
        textSize = size
        setTextColor(color)
    }

    private fun section(id: Int, hint: View) = LinearLayout(activity).apply {
        addView(text(16f, TEXT).apply { setText(id) }, LinearLayout.LayoutParams(0, -2, 1f))
        addView(hint)
    }

    private fun look(v: TextView, on: Boolean, color: Int, text: Int, radius: Int = 26) {
        v.isEnabled = on
        v.setTextColor(text)
        v.background = RippleDrawable(ColorStateList.valueOf(Color.argb(60, 255, 255, 255)), rounded(color, radius), null)
    }

    private fun button(label: String, size: Float, onClick: () -> Unit) = text(size, TEXT).apply {
        text = label
        gravity = Gravity.CENTER
        isFocusable = true
        look(this, true, BUTTON, TEXT, 12)
        setOnClickListener { onClick() }
    }

    private fun pill(label: Int, onClick: () -> Unit) =
        button(activity.getString(label), 16f, onClick).apply { look(this, true, BUTTON, TEXT) }

    private companion object {
        val DARK = Color.rgb(0x1F, 0x1F, 0x1F)
        val MAP = Color.rgb(0x14, 0x14, 0x14)
        val CARD = Color.rgb(0x2B, 0x2B, 0x2B)
        val BUTTON = Color.rgb(0x33, 0x33, 0x33)
        val TEXT = Color.rgb(0xF1, 0xF1, 0xF1)
        val MUTED = Color.rgb(0xB8, 0xB8, 0xB8)
        val ACCENT = Color.rgb(0xFF, 0xC9, 0x6C)
    }
}
