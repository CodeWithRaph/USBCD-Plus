package de.samuel.usbcd

import android.annotation.SuppressLint
import android.app.Activity
import android.content.res.ColorStateList
import android.graphics.Color
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.RippleDrawable
import android.os.Handler
import android.os.Looper
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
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
 * Einstellen kann nur Windows – die Ansicht zeigt den Stand vom PC und schickt Änderungen hin.
 */
@SuppressLint("SetTextI18n")
class ScreenPanel(
    private val activity: Activity,
    /** Änderung an den PC (T_SCREEN_SET) */
    private val send: (JSONObject) -> Unit,
    /** Helligkeit in Prozent sofort anwenden */
    private val onBrightness: (Int) -> Unit,
) {
    private val ui = Handler(Looper.getMainLooper())
    private val density = activity.resources.displayMetrics.density
    private var connected = false
    private var state: ScreenState? = null
    private var sliding = false

    val isOpen: Boolean get() = view.visibility == View.VISIBLE

    private val map = ScreenMap(activity) { x, y -> send(JSONObject().put("pos", JSONArray().put(x).put(y))) }.apply {
        background = rounded(SURFACE, 12)
    }
    private val hint = text(13f, MUTED)
    private val sizes = LinearLayout(activity)
    private val scaleText = text(16f, TEXT).apply { gravity = Gravity.CENTER }
    private val smaller = button("−") { stepScale(-1) }.apply {
        contentDescription = activity.getString(R.string.screen_scale_down)
    }
    private val larger = button("+") { stepScale(1) }.apply {
        contentDescription = activity.getString(R.string.screen_scale_up)
    }
    private val brightnessText = text(16f, TEXT)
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
    private val lock = Switch(activity).apply {
        text = activity.getString(R.string.screen_lock)
        textSize = 16f
        typeface = Fonts.get(activity, 500)
        setTextColor(TEXT)
        minHeight = dp(48)
        thumbTintList = ColorStateList(
            arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()), intArrayOf(ACCENT, Color.LTGRAY),
        )
        trackTintList = ColorStateList(
            arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()), intArrayOf(ACCENT, Color.GRAY),
        )
        setOnClickListener { send(JSONObject().put("locked", isChecked)) }
    }
    private val controls = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL }

    /** Ganze Fläche: Tippen neben die Einstellungen schließt sie. */
    val view: View = build()

    fun open() {
        if (isOpen) return
        view.visibility = View.VISIBLE
        show(null)
        if (connected) send(JSONObject().put("open", true))
    }

    fun close() {
        if (!isOpen) return
        view.visibility = View.GONE
        flushScale()
        if (connected) send(JSONObject().put("open", false))
    }

    /** Verbindung zum PC steht bzw. ist beendet (auch nach jedem Neustart der Übertragung). */
    fun setConnected(on: Boolean) {
        if (on == connected) return
        connected = on
        if (!on) {
            ui.removeCallbacks(sendScale)
            show(null)
        } else if (isOpen) {
            send(JSONObject().put("open", true))
        }
    }

    fun onState(j: JSONObject) {
        if (!connected) return
        show(ScreenState.parse(j))
    }

    fun release() = ui.removeCallbacks(sendScale)

    private fun show(s: ScreenState?) {
        state = s
        map.show(s)
        val usable = s != null && !s.mirrored
        setEnabled(controls, usable)
        controls.alpha = if (usable) 1f else 0.4f
        hint.text = activity.getString(
            when {
                s == null -> R.string.waiting
                s.mirrored -> R.string.screen_mirrored
                !s.movable -> R.string.screen_fixed
                else -> R.string.screen_hint
            }
        )
        showSizes(s, usable)
        showScale()
        if (s == null) return
        lock.isChecked = s.locked
        if (!sliding) brightness.progress = s.brightness
    }

    private fun showSizes(s: ScreenState?, usable: Boolean) {
        sizes.removeAllViews()
        for ((w, h) in s?.modes ?: emptyList()) {
            val on = s != null && s.tablet.w == w && s.tablet.h == h
            val b = button("$w × $h") {
                if (!on) send(JSONObject().put("size", JSONArray().put(w).put(h)))
            }
            b.textSize = 13f
            b.isEnabled = usable
            b.isSelected = on
            if (on) {
                b.background = rounded(ACCENT, 10)
                b.setTextColor(DARK)
            }
            sizes.addView(b, LinearLayout.LayoutParams(0, dp(44), 1f).apply {
                if (sizes.childCount > 0) leftMargin = dp(6)
            })
        }
    }

    // --- Skalierung: mehrmals tippen, einmal senden -----------------------------------

    /** gewählt, aber noch nicht gesendet */
    private var pendingScale: Int? = null

    private val sendScale = Runnable {
        pendingScale?.let { send(JSONObject().put("scale", it)) }
        pendingScale = null
    }

    private fun flushScale() {
        ui.removeCallbacks(sendScale)
        sendScale.run()
    }

    private fun stepScale(by: Int) {
        val s = state ?: return
        val i = s.scales.indexOf(pendingScale ?: s.scale)
        pendingScale = s.scales.getOrNull(i + by) ?: return
        showScale()
        ui.removeCallbacks(sendScale)
        ui.postDelayed(sendScale, 500)
    }

    private fun showScale() {
        val s = state
        if (s == null) pendingScale = null
        val now = pendingScale ?: s?.scale ?: 0
        scaleText.text = when {
            now == 0 -> "–"
            now == s?.recommended -> "$now %\n${activity.getString(R.string.screen_recommended)}"
            else -> "$now %"
        }
        val usable = s != null && !s.mirrored
        smaller.isEnabled = usable && now > (s?.scales?.firstOrNull() ?: 0)
        larger.isEnabled = usable && now < (s?.scales?.lastOrNull() ?: 0)
        smaller.alpha = if (smaller.isEnabled) 1f else 0.4f
        larger.alpha = if (larger.isEnabled) 1f else 0.4f
    }

    // --- Aufbau ----------------------------------------------------------------------

    private fun build(): View {
        sizes.orientation = LinearLayout.HORIZONTAL
        val head = LinearLayout(activity).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(text(20f, TEXT, 600).apply { setText(R.string.screen_title) }, LinearLayout.LayoutParams(0, -2, 1f))
            addView(button("✕") { close() }.apply {
                contentDescription = activity.getString(R.string.screen_close)
            }, LinearLayout.LayoutParams(dp(48), dp(48)))
        }
        val scaleRow = LinearLayout(activity).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(smaller, LinearLayout.LayoutParams(dp(56), dp(48)))
            addView(scaleText, LinearLayout.LayoutParams(0, dp(48), 1f))
            addView(larger, LinearLayout.LayoutParams(dp(56), dp(48)))
        }
        val brightHead = LinearLayout(activity).apply {
            addView(section(R.string.screen_brightness), LinearLayout.LayoutParams(0, -2, 1f))
            addView(brightnessText)
        }
        controls.apply {
            addView(map, LinearLayout.LayoutParams(-1, dp(210)))
            addView(section(R.string.screen_resolution), spaced(18))
            addView(sizes, spaced(8))
            addView(section(R.string.screen_scale), spaced(18))
            addView(scaleRow, spaced(8))
            addView(brightHead, spaced(18))
            addView(brightness, spaced(4).apply { height = dp(48) })
            addView(lock, spaced(10))
            addView(text(13f, MUTED).apply { setText(R.string.screen_lock_detail) })
        }
        val column = LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(24), dp(16), dp(24), dp(24))
            addView(head)
            addView(hint, spaced(0).apply { bottomMargin = dp(12) })
            addView(controls)
        }
        val sheet = ScrollView(activity).apply {
            background = rounded(DARK, 20)
            isClickable = true // Tippen auf die Fläche schließt nicht
            addView(column)
        }
        return FrameLayout(activity).apply {
            visibility = View.GONE
            setOnClickListener { close() }
            val width = minOf(dp(440), activity.resources.displayMetrics.widthPixels - dp(32))
            addView(sheet, FrameLayout.LayoutParams(width, -2, Gravity.END or Gravity.CENTER_VERTICAL).apply {
                setMargins(dp(16), dp(16), dp(16), dp(16))
            })
        }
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

    private fun text(size: Float, color: Int, weight: Int = 500) = TextView(activity).apply {
        typeface = Fonts.get(activity, weight)
        textSize = size
        setTextColor(color)
    }

    private fun section(id: Int) = text(16f, TEXT).apply { setText(id) }

    private fun button(label: String, onClick: () -> Unit) = text(18f, TEXT).apply {
        text = label
        gravity = Gravity.CENTER
        background = RippleDrawable(ColorStateList.valueOf(Color.argb(60, 255, 255, 255)), rounded(SURFACE, 10), null)
        isFocusable = true
        setOnClickListener { onClick() }
    }

    private companion object {
        val DARK = Color.rgb(0x1F, 0x1F, 0x1F)
        val SURFACE = Color.rgb(0x2E, 0x2E, 0x2E)
        val TEXT = Color.rgb(0xF1, 0xF1, 0xF1)
        val MUTED = Color.rgb(0xB0, 0xB0, 0xB0)
        val ACCENT = Color.rgb(0xFF, 0xC9, 0x6C)
    }
}
