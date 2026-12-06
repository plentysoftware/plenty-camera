package org.plentysoftware.camera

import android.content.Context

/** The modes on the Photo tab. 0.1.0 has Photo alone; the others arrive with their releases and appear here when they exist. */
object PhotoModes {
    /** What can be done in this version on this phone: a mode that isn't built yet or the phone can't do isn't listed at all. */
    private val BUILT = listOf(PhotoMode.PHOTO)

    @Suppress("UNUSED_PARAMETER")
    fun available(context: Context, prefs: CameraPrefs, caps: Capabilities): List<PhotoMode> = BUILT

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
    private val BUILT = listOf(VideoMode.VIDEO)

    @Suppress("UNUSED_PARAMETER")
    fun available(caps: Capabilities): List<VideoMode> = BUILT

    fun nameOf(m: VideoMode): Int = when (m) {
        VideoMode.SLOW_MOTION -> R.string.cam_mode_slow
        VideoMode.VIDEO -> R.string.cam_tab_video
        VideoMode.TIME_LAPSE -> R.string.cam_mode_lapse
    }
}
