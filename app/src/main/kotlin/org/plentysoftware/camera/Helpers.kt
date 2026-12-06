package org.plentysoftware.camera

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.location.Location
import android.location.LocationManager
import android.media.MediaActionSound
import android.telephony.TelephonyManager
import androidx.core.content.ContextCompat
import java.util.Locale

/** Where the law says a camera must make a sound when it takes a picture (Japan and South Korea, as phones are sold there). */
object ShutterLaw {
    private val COUNTRIES = setOf("JP", "KR")

    fun requiredIn(countries: Collection<String?>) = countries.any { it != null && it.uppercase(Locale.ROOT) in COUNTRIES }

    /** True when the SIM, the network or the phone's region says one of those countries: the sound stays on whatever the setting. */
    fun required(context: Context): Boolean {
        val tm = context.getSystemService(Context.TELEPHONY_SERVICE) as? TelephonyManager
        return requiredIn(listOf(tm?.simCountryIso, tm?.networkCountryIso, Locale.getDefault().country))
    }
}

/** The phone's last known position, only when location is on in Camera and the phone's permission is given. Never asks, never tracks. */
object Where {
    fun lastKnown(context: Context): Location? {
        val fine = ContextCompat.checkSelfPermission(context, Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED
        val coarse = ContextCompat.checkSelfPermission(context, Manifest.permission.ACCESS_COARSE_LOCATION) == PackageManager.PERMISSION_GRANTED
        if (!fine && !coarse) return null
        val lm = context.getSystemService(Context.LOCATION_SERVICE) as? LocationManager ?: return null
        return try {
            lm.getProviders(true).mapNotNull { p -> try { lm.getLastKnownLocation(p) } catch (_: SecurityException) { null } }
                .filter { System.currentTimeMillis() - it.time < 30 * 60_000L }
                .minByOrNull { if (it.hasAccuracy()) it.accuracy else Float.MAX_VALUE }
        } catch (_: Exception) {
            null
        }
    }

    fun allowed(context: Context) =
        ContextCompat.checkSelfPermission(context, Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED ||
            ContextCompat.checkSelfPermission(context, Manifest.permission.ACCESS_COARSE_LOCATION) == PackageManager.PERMISSION_GRANTED
}

/** The phone's own camera sounds. */
class Sounds {
    private val sound = MediaActionSound().apply {
        load(MediaActionSound.SHUTTER_CLICK)
        load(MediaActionSound.START_VIDEO_RECORDING)
        load(MediaActionSound.STOP_VIDEO_RECORDING)
        load(MediaActionSound.FOCUS_COMPLETE)
    }

    fun shutter() = sound.play(MediaActionSound.SHUTTER_CLICK)
    fun start() = sound.play(MediaActionSound.START_VIDEO_RECORDING)
    fun stop() = sound.play(MediaActionSound.STOP_VIDEO_RECORDING)
    fun release() = sound.release()
}

/** Plain words for how long a recording has been going: 0:07, 1:05, 1:02:30. */
object Clock {
    fun length(ms: Long): String {
        val s = (ms / 1000).coerceAtLeast(0)
        return if (s >= 3600) "%d:%02d:%02d".format(s / 3600, s % 3600 / 60, s % 60) else "%d:%02d".format(s / 60, s % 60)
    }
}

/** Loading a picture the right way up and no bigger than needed. */
object Bitmaps {
    fun load(context: Context, uri: android.net.Uri, maxSide: Int): android.graphics.Bitmap? = try {
        if (android.os.Build.VERSION.SDK_INT >= 29) {
            try { context.contentResolver.loadThumbnail(uri, android.util.Size(maxSide, maxSide), null) } catch (_: Exception) { decode(context, uri, maxSide) }
        } else decode(context, uri, maxSide)
    } catch (_: Throwable) { null }

    private fun decode(context: Context, uri: android.net.Uri, maxSide: Int): android.graphics.Bitmap? {
        val bounds = android.graphics.BitmapFactory.Options().apply { inJustDecodeBounds = true }
        context.contentResolver.openInputStream(uri)?.use { android.graphics.BitmapFactory.decodeStream(it, null, bounds) }
        var sample = 1
        while (bounds.outWidth / sample > maxSide * 2 || bounds.outHeight / sample > maxSide * 2) sample *= 2
        val bmp = context.contentResolver.openInputStream(uri)?.use {
            android.graphics.BitmapFactory.decodeStream(it, null, android.graphics.BitmapFactory.Options().apply { inSampleSize = sample })
        } ?: return null
        val turn = try {
            context.contentResolver.openInputStream(uri)?.use { androidx.exifinterface.media.ExifInterface(it).rotationDegrees } ?: 0
        } catch (_: Exception) { 0 }
        if (turn == 0) return bmp
        val m = android.graphics.Matrix().apply { postRotate(turn.toFloat()) }
        return android.graphics.Bitmap.createBitmap(bmp, 0, 0, bmp.width, bmp.height, m, true)
    }
}
