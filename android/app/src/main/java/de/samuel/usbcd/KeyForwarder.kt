package de.samuel.usbcd

import android.view.InputDevice
import android.view.KeyEvent

/**
 * Schickt die Tasten einer angeschlossenen Tastatur (Folio, Pogo-Pins, Bluetooth) an den PC
 * (Format: host/src/keyboard.rs). Gesendet wird die Lage der Taste, nicht das Zeichen – das
 * Layout bestimmt Windows. Nur aus dem UI-Thread benutzen.
 *
 * [post] bekommt die Nachricht und ob sie bei Überlast entfallen darf.
 */
class KeyForwarder(private val post: (ByteArray, Boolean) -> Unit) {
    /** Tasten, deren Drücken der PC bekommen hat */
    private val held = LinkedHashSet<Int>()

    /**
     * [active]: neue Tastendrücke gehen an den PC. Das Loslassen einer dort gedrückten Taste
     * geht immer hin, sonst bliebe sie in Windows hängen.
     * true = Ereignis wurde an den PC weitergegeben.
     */
    fun handle(ev: KeyEvent, active: Boolean): Boolean =
        handle(ev.action, ev.scanCode, ev.repeatCount, active && fromKeyboard(ev))

    fun handle(action: Int, scanCode: Int, repeat: Int, active: Boolean): Boolean {
        when (action) {
            KeyEvent.ACTION_DOWN -> {
                if (!active || scanCode !in 1..KEY_MAX) return false
                // Wiederholung nur für Tasten, die der PC schon als gedrückt kennt
                if (repeat > 0 && scanCode !in held) return false
                held += scanCode
                post(keyBytes(true, scanCode), repeat > 0)
                return true
            }
            KeyEvent.ACTION_UP -> {
                if (!held.remove(scanCode)) return false
                post(keyBytes(false, scanCode), false)
                return true
            }
            else -> return false
        }
    }

    /** App verliert den Fokus: Android meldet das Loslassen dann nicht mehr zuverlässig. */
    fun releaseAll() {
        held.forEach { post(keyBytes(false, it), false) }
        held.clear()
    }

    /**
     * Echte Tastatur mit Buchstaben – nicht die Tasten am Tablet-Gehäuse, die Bildschirm-
     * tastatur oder die Zurück-Geste. Tasten für das Tablet selbst bleiben bei Android.
     */
    private fun fromKeyboard(ev: KeyEvent): Boolean {
        if (ev.keyCode in TABLET_KEYS) return false
        return ev.device?.let(::isKeyboard) == true
    }

    companion object {
        /** Höchster Tastencode von Linux */
        private const val KEY_MAX = 0x2FF

        private val TABLET_KEYS = setOf(
            KeyEvent.KEYCODE_HOME, KeyEvent.KEYCODE_APP_SWITCH, KeyEvent.KEYCODE_ASSIST,
            KeyEvent.KEYCODE_VOICE_ASSIST, KeyEvent.KEYCODE_POWER, KeyEvent.KEYCODE_SLEEP,
            KeyEvent.KEYCODE_WAKEUP, KeyEvent.KEYCODE_BRIGHTNESS_UP, KeyEvent.KEYCODE_BRIGHTNESS_DOWN,
            KeyEvent.KEYCODE_VOLUME_UP, KeyEvent.KEYCODE_VOLUME_DOWN, KeyEvent.KEYCODE_VOLUME_MUTE,
        )

        fun isKeyboard(d: InputDevice): Boolean =
            !d.isVirtual && d.keyboardType == InputDevice.KEYBOARD_TYPE_ALPHABETIC

        /** Tasten-Nachricht (Format: host/src/keyboard.rs) */
        fun keyBytes(down: Boolean, scanCode: Int): ByteArray =
            byteArrayOf(3, if (down) 1 else 0, (scanCode shr 8).toByte(), scanCode.toByte())
    }
}
