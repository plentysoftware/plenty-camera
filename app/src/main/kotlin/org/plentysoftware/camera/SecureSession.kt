package org.plentysoftware.camera

import android.app.KeyguardManager
import android.content.Context
import android.net.Uri

/**
 * The camera over the lock screen only ever shows what was taken in that one visit. The list is kept in memory only (never
 * written anywhere), so it goes if the app is closed by Android. It also goes as soon as the phone is unlocked, and five
 * minutes after the last picture, so someone who picks up a locked phone can never see pictures from an earlier visit.
 */
object SecureSession {
    private const val EXPIRES_MS = 5 * 60_000L

    private val uris = ArrayList<Uri>()
    private var lastAdd = 0L

    @Synchronized fun add(@Suppress("UNUSED_PARAMETER") c: Context, uri: Uri) {
        expire()
        uris.add(uri)
        lastAdd = System.currentTimeMillis()
    }

    @Synchronized fun all(@Suppress("UNUSED_PARAMETER") c: Context): List<Uri> {
        expire()
        return ArrayList(uris)
    }

    fun last(c: Context): Uri? = all(c).lastOrNull()

    @Synchronized fun clear(@Suppress("UNUSED_PARAMETER") c: Context) {
        uris.clear()
        lastAdd = 0L
    }

    /** Ends the visit when the phone isn't locked (it was unlocked, so the lock screen's promise is over). */
    fun endIfUnlocked(c: Context) {
        val km = c.getSystemService(Context.KEYGUARD_SERVICE) as? KeyguardManager
        if (km == null || !km.isKeyguardLocked) clear(c)
    }

    private fun expire() {
        if (uris.isNotEmpty() && System.currentTimeMillis() - lastAdd > EXPIRES_MS) { uris.clear(); lastAdd = 0L }
    }
}
