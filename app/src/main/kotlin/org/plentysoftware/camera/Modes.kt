package org.plentysoftware.camera

import android.content.Context

/**
 * The modes on the Photo tab, in the order of the concept screens. Photo is always there. Portrait and Night use the phone's own
 * processing (CameraX Extensions) and only appear when this phone's back camera really offers them. The rest (Panorama, Astro,
 * Long exposure) arrive in later versions and are not listed until they exist.
 */
object PhotoModes {
    /** Set by the screen once the phone has said which of its own modes work. */
    @Volatile var phoneModes: Set<PhotoMode> = emptySet()

    /** The CameraX extension behind a mode, or null for a plain photo. */
    fun extensionOf(m: PhotoMode): Int? = when (m) {
        PhotoMode.PORTRAIT -> androidx.camera.extensions.ExtensionMode.BOKEH
        PhotoMode.NIGHT -> androidx.camera.extensions.ExtensionMode.NIGHT
        else -> null
    }

    /** The modes built on the phone's own processing, in the order they sit in the strip. */
    val PHONE_MODES = listOf(PhotoMode.PORTRAIT, PhotoMode.NIGHT)

    /** What can be done in this version on this phone: a mode that isn't built yet or the phone can't do isn't listed at all. */
    @Suppress("UNUSED_PARAMETER")
    fun available(context: Context, prefs: CameraPrefs, caps: Capabilities): List<PhotoMode> =
        listOf(PhotoMode.PANORAMA, PhotoMode.PORTRAIT, PhotoMode.PHOTO, PhotoMode.NIGHT, PhotoMode.ASTRO, PhotoMode.LONG_EXPOSURE)
            .filter { it !in PHONE_MODES || it in phoneModes }

    fun nameOf(m: PhotoMode): Int = when (m) {
        PhotoMode.PANORAMA -> R.string.cam_mode_panorama
        PhotoMode.PORTRAIT -> R.string.cam_mode_portrait
        PhotoMode.PHOTO -> R.string.cam_tab_photo
        PhotoMode.NIGHT -> R.string.cam_mode_night
        PhotoMode.ASTRO -> R.string.cam_mode_astro
        PhotoMode.LONG_EXPOSURE -> R.string.cam_mode_long
    }
}

/** The modes on the Video tab. */
object VideoModes {
    /** Slow motion only on a phone that can do high-speed filming. */
    fun available(caps: Capabilities): List<VideoMode> =
        listOfNotNull(if (caps.highSpeed) VideoMode.SLOW_MOTION else null, VideoMode.VIDEO, VideoMode.TIME_LAPSE)

    fun nameOf(m: VideoMode): Int = when (m) {
        VideoMode.SLOW_MOTION -> R.string.cam_mode_slow
        VideoMode.VIDEO -> R.string.cam_tab_video
        VideoMode.TIME_LAPSE -> R.string.cam_mode_lapse
    }
}
