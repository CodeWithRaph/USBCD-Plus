package de.samuel.usbcd

import android.Manifest
import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.os.Build

/**
 * Stille Benachrichtigung, solange die App läuft: Antippen öffnet die Bildschirm-Einstellungen
 * ([ScreenPanel]). Im Vollbild ist sie nicht zu sehen – erst beim Herunterwischen der Leiste.
 */
class ScreenNotice(private val activity: Activity) {
    private val nm = activity.getSystemService(NotificationManager::class.java)

    private var shown = ""

    /** Ab Android 14 lassen sich auch dauerhafte Benachrichtigungen wegwischen → neu zeigen. */
    private val dismissed = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) = post()
    }

    init {
        nm?.createNotificationChannel(
            NotificationChannel(CHANNEL, activity.getString(R.string.screen_title), NotificationManager.IMPORTANCE_LOW)
                .apply { setShowBadge(false) }
        )
        val filter = IntentFilter(ACTION_DISMISSED)
        if (Build.VERSION.SDK_INT >= 33) {
            activity.registerReceiver(dismissed, filter, Context.RECEIVER_NOT_EXPORTED)
        } else {
            @Suppress("UnspecifiedRegisterReceiverFlag")
            activity.registerReceiver(dismissed, filter)
        }
    }

    /** Ab Android 13 muss man Benachrichtigungen erst erlauben. */
    fun needsPermission(): Boolean = Build.VERSION.SDK_INT >= 33 &&
        activity.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED

    /** Aktuelle Werte in der Benachrichtigung; null = nicht verbunden. */
    fun show(s: ScreenState?) {
        val text = if (s == null) {
            activity.getString(R.string.waiting)
        } else {
            activity.getString(R.string.screen_notice_values, s.tablet.w, s.tablet.h, s.scale, s.brightness)
        }
        if (text == shown) return
        shown = text
        post()
    }

    private fun post() {
        if (needsPermission()) return
        val open = PendingIntent.getActivity(
            activity, 0,
            Intent(activity, MainActivity::class.java).setAction(ACTION_OPEN).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val gone = PendingIntent.getBroadcast(
            activity, 0,
            Intent(ACTION_DISMISSED).setPackage(activity.packageName),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        nm?.notify(
            ID,
            Notification.Builder(activity, CHANNEL)
                .setSmallIcon(R.drawable.ic_launcher_monochrome)
                .setContentTitle(activity.getString(R.string.screen_notice))
                .setContentText(shown)
                .setOnlyAlertOnce(true)
                .setContentIntent(open)
                .setDeleteIntent(gone)
                .setOngoing(true)
                .setShowWhen(false)
                .setCategory(Notification.CATEGORY_SERVICE)
                .setVisibility(Notification.VISIBILITY_PUBLIC)
                .build(),
        )
    }

    fun release() {
        activity.unregisterReceiver(dismissed)
        nm?.cancel(ID)
    }

    companion object {
        const val ACTION_OPEN = "de.samuel.usbcd.SCREEN_SETTINGS"
        private const val ACTION_DISMISSED = "de.samuel.usbcd.NOTICE_DISMISSED"
        private const val CHANNEL = "screen"
        private const val ID = 1
    }
}
