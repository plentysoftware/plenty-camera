package org.plentysoftware.camera

import android.content.Context
import android.content.SharedPreferences

/** How much work goes into each photo after the shutter. */
enum class Processing(val id: String) {
    NONE("none"), LIGHT("light"), MEDIUM("medium"), HEAVY("heavy");

    companion object {
        fun of(id: String?) = entries.firstOrNull { it.id == id } ?: MEDIUM

        /** The levels this version of Camera can do (Medium and Heavy arrive in later releases). */
        val AVAILABLE = setOf(NONE, LIGHT)

        /** The nearest level that's available: a chosen level this version can't do yet is the best one it can. */
        fun effective(chosen: Processing, available: Set<Processing> = AVAILABLE): Processing {
            if (chosen in available) return chosen
            return available.filter { it.ordinal < chosen.ordinal }.maxByOrNull { it.ordinal } ?: Processing.NONE
        }
    }
}

/** The four bottom-bar tabs. */
enum class Tab(val id: String) {
    PHOTO("photo"), VIDEO("video"), SCAN("scan"), PRO("pro");

    companion object {
        fun of(id: String?) = entries.firstOrNull { it.id == id } ?: PHOTO
    }
}

/** What the camera screen's photo shape is. [ratio] is long side over short side; 0 is the full screen. */
enum class Shape(val id: String, val ratio: Float) {
    RATIO_4_3("4:3", 4f / 3f), RATIO_16_9("16:9", 16f / 9f), SQUARE("1:1", 1f), FULL("full", 0f);

    companion object {
        fun of(id: String?) = entries.firstOrNull { it.id == id } ?: FULL
    }
}

/** Camera's settings. They live in the shared settings file ("Prefs") so settings files, Move and phone sync carry them. */
class CameraPrefs(context: Context) {
    private val p: SharedPreferences = context.applicationContext.getSharedPreferences("Prefs", Context.MODE_PRIVATE)

    private fun s(key: String, def: String) = p.getString(key, def) ?: def
    private fun b(key: String, def: Boolean) = p.getBoolean(key, def)
    private fun i(key: String, def: Int) = p.getInt(key, def)

    // ---- Photos
    var photoFormat: String get() = s(PHOTO_FORMAT, "jpeg"); set(v) = p.edit().putString(PHOTO_FORMAT, v).apply()
    var alsoRaw: Boolean get() = b(ALSO_RAW, false); set(v) = p.edit().putBoolean(ALSO_RAW, v).apply()
    var photoSize: String get() = s(PHOTO_SIZE, "default"); set(v) = p.edit().putString(PHOTO_SIZE, v).apply()
    var photoQuality: Int get() = i(PHOTO_QUALITY, 2); set(v) = p.edit().putInt(PHOTO_QUALITY, v).apply()
    var switchLenses: Boolean get() = b(SWITCH_LENSES, true); set(v) = p.edit().putBoolean(SWITCH_LENSES, v).apply()
    var motionPhotos: Boolean get() = b(MOTION_PHOTOS, false); set(v) = p.edit().putBoolean(MOTION_PHOTOS, v).apply()
    var autoLevel: Boolean get() = b(AUTO_LEVEL, false); set(v) = p.edit().putBoolean(AUTO_LEVEL, v).apply()
    var mirrorSelfies: Boolean get() = b(MIRROR, true); set(v) = p.edit().putBoolean(MIRROR, v).apply()
    var screenFlash: Boolean get() = b(SCREEN_FLASH, true); set(v) = p.edit().putBoolean(SCREEN_FLASH, v).apply()
    var removeLocationWhenSharing: Boolean get() = b(REMOVE_LOCATION, true); set(v) = p.edit().putBoolean(REMOVE_LOCATION, v).apply()

    // ---- Picture processing
    var processing: Processing get() = Processing.of(s(PROCESSING, "medium")); set(v) = p.edit().putString(PROCESSING, v.id).apply()
    var neverWait: Boolean get() = b(NEVER_WAIT, true); set(v) = p.edit().putBoolean(NEVER_WAIT, v).apply()
    var useOwnModes: Boolean get() = b(OWN_MODES, false); set(v) = p.edit().putBoolean(OWN_MODES, v).apply()
    var keepOriginal: Boolean get() = b(KEEP_ORIGINAL, false); set(v) = p.edit().putBoolean(KEEP_ORIGINAL, v).apply()

    // ---- Videos
    var videoResolution: String get() = s(VIDEO_RES, "1080p"); set(v) = p.edit().putString(VIDEO_RES, v).apply()
    var videoFps: Int get() = i(VIDEO_FPS, 30); set(v) = p.edit().putInt(VIDEO_FPS, v).apply()
    var videoFormat: String get() = s(VIDEO_FORMAT, "h264"); set(v) = p.edit().putString(VIDEO_FORMAT, v).apply()
    var hdrVideo: Boolean get() = b(HDR_VIDEO, false); set(v) = p.edit().putBoolean(HDR_VIDEO, v).apply()
    var stabilisation: String get() = s(STABILISATION, "standard"); set(v) = p.edit().putString(STABILISATION, v).apply()
    var slowMotionFps: Int get() = i(SLOW_FPS, 120); set(v) = p.edit().putInt(SLOW_FPS, v).apply()
    var timeLapseDefault: String get() = s(TIMELAPSE, "auto"); set(v) = p.edit().putString(TIMELAPSE, v).apply()
    var microphone: String get() = s(MICROPHONE, "phone"); set(v) = p.edit().putString(MICROPHONE, v).apply()
    var stereo: Boolean get() = b(STEREO, true); set(v) = p.edit().putBoolean(STEREO, v).apply()
    var windNoise: Boolean get() = b(WIND_NOISE, false); set(v) = p.edit().putBoolean(WIND_NOISE, v).apply()

    // ---- Scanning
    var scanAuto: Boolean get() = b(SCAN_AUTO_CAPTURE, false); set(v) = p.edit().putBoolean(SCAN_AUTO_CAPTURE, v).apply()
    var scanOpenLinks: Boolean get() = b(SCAN_OPEN_LINKS, false); set(v) = p.edit().putBoolean(SCAN_OPEN_LINKS, v).apply()
    var scanMode: String get() = s(SCAN_MODE, "auto"); set(v) = p.edit().putString(SCAN_MODE, v).apply()

    // ---- Buttons and gestures
    var volumeKeys: String get() = s(VOLUME_KEYS, "shutter"); set(v) = p.edit().putString(VOLUME_KEYS, v).apply()
    var bluetoothShutter: Boolean get() = b(BT_SHUTTER, true); set(v) = p.edit().putBoolean(BT_SHUTTER, v).apply()
    var holdForBurst: Boolean get() = b(HOLD_BURST, true); set(v) = p.edit().putBoolean(HOLD_BURST, v).apply()
    var doubleTapFlip: Boolean get() = b(DOUBLE_TAP_FLIP, true); set(v) = p.edit().putBoolean(DOUBLE_TAP_FLIP, v).apply()

    // ---- Quick settings (used when "Remember quick settings" is off: the defaults; on: the last used)
    var shape: Shape get() = Shape.of(s(SHAPE, "full")); set(v) = p.edit().putString(SHAPE, v.id).apply()
    var timer: String get() = s(TIMER, "off"); set(v) = p.edit().putString(TIMER, v).apply()
    var flash: String get() = s(FLASH, "auto"); set(v) = p.edit().putString(FLASH, v).apply()
    var grid: Boolean get() = b(GRID, false); set(v) = p.edit().putBoolean(GRID, v).apply()
    var level: Boolean get() = b(LEVEL, false); set(v) = p.edit().putBoolean(LEVEL, v).apply()
    var location: Boolean get() = b(LOCATION, false); set(v) = p.edit().putBoolean(LOCATION, v).apply()
    var shutterSound: Boolean get() = b(SHUTTER_SOUND, false); set(v) = p.edit().putBoolean(SHUTTER_SOUND, v).apply()

    // ---- When Camera opens
    var rememberQuick: Boolean get() = b(REMEMBER_QUICK, false); set(v) = p.edit().putBoolean(REMEMBER_QUICK, v).apply()
    var rememberMode: Boolean get() = b(REMEMBER_MODE, false); set(v) = p.edit().putBoolean(REMEMBER_MODE, v).apply()
    var lastTab: String get() = s(LAST_TAB, "photo"); set(v) = p.edit().putString(LAST_TAB, v).apply()
    var lastPhotoMode: String get() = s(LAST_PHOTO_MODE, "photo"); set(v) = p.edit().putString(LAST_PHOTO_MODE, v).apply()
    var lastVideoMode: String get() = s(LAST_VIDEO_MODE, "video"); set(v) = p.edit().putString(LAST_VIDEO_MODE, v).apply()

    // ---- Where photos are saved (this phone's own: a folder from this phone never moves to another)
    var saveFolder: String get() = s(SAVE_FOLDER, ""); set(v) = p.edit().putString(SAVE_FOLDER, v).apply()

    // ---- Accessibility
    var framingHelp: Boolean get() = b(FRAMING_HELP, false); set(v) = p.edit().putBoolean(FRAMING_HELP, v).apply()

    // ---- Models
    var modelsChecked: Long get() = p.getLong(MODELS_CHECKED, 0L); set(v) = p.edit().putLong(MODELS_CHECKED, v).apply()

    companion object {
        const val PHOTO_FORMAT = "plenty_camera_photo_format"
        const val ALSO_RAW = "plenty_camera_also_raw"
        const val PHOTO_SIZE = "plenty_camera_photo_size"
        const val PHOTO_QUALITY = "plenty_camera_photo_quality"
        const val SWITCH_LENSES = "plenty_camera_switch_lenses"
        const val MOTION_PHOTOS = "plenty_camera_motion_photos"
        const val AUTO_LEVEL = "plenty_camera_auto_level"
        const val MIRROR = "plenty_camera_mirror_selfies"
        const val SCREEN_FLASH = "plenty_camera_screen_flash"
        const val REMOVE_LOCATION = "plenty_camera_remove_location"
        const val PROCESSING = "plenty_camera_processing"
        const val NEVER_WAIT = "plenty_camera_never_wait"
        const val OWN_MODES = "plenty_camera_own_modes"
        const val KEEP_ORIGINAL = "plenty_camera_keep_original"
        const val VIDEO_RES = "plenty_camera_video_resolution"
        const val VIDEO_FPS = "plenty_camera_video_fps"
        const val VIDEO_FORMAT = "plenty_camera_video_format"
        const val HDR_VIDEO = "plenty_camera_hdr_video"
        const val STABILISATION = "plenty_camera_stabilisation"
        const val SLOW_FPS = "plenty_camera_slow_fps"
        const val TIMELAPSE = "plenty_camera_timelapse_default"
        const val MICROPHONE = "plenty_camera_microphone"
        const val STEREO = "plenty_camera_stereo"
        const val WIND_NOISE = "plenty_camera_wind_noise"
        const val SCAN_AUTO_CAPTURE = "plenty_camera_scan_auto_capture"
        const val SCAN_OPEN_LINKS = "plenty_camera_scan_open_links"
        const val SCAN_MODE = "plenty_camera_scan_mode"
        const val VOLUME_KEYS = "plenty_camera_volume_keys"
        const val BT_SHUTTER = "plenty_camera_bluetooth_shutter"
        const val HOLD_BURST = "plenty_camera_hold_burst"
        const val DOUBLE_TAP_FLIP = "plenty_camera_double_tap_flip"
        const val SHAPE = "plenty_camera_shape"
        const val TIMER = "plenty_camera_timer"
        const val FLASH = "plenty_camera_flash"
        const val GRID = "plenty_camera_grid"
        const val LEVEL = "plenty_camera_level"
        const val LOCATION = "plenty_camera_location"
        const val SHUTTER_SOUND = "plenty_camera_shutter_sound"
        const val REMEMBER_QUICK = "plenty_camera_remember_quick"
        const val REMEMBER_MODE = "plenty_camera_remember_mode"
        const val LAST_TAB = "plenty_camera_last_tab"
        const val LAST_PHOTO_MODE = "plenty_camera_last_photo_mode"
        const val LAST_VIDEO_MODE = "plenty_camera_last_video_mode"
        const val SAVE_FOLDER = "plenty_camera_save_folder"
        const val FRAMING_HELP = "plenty_camera_framing_help"
        const val MODELS_CHECKED = "plenty_camera_models_checked"

        /** Every setting with its default, so a settings file, Move and phone sync give a new phone all of them. */
        val DEFAULTS: Map<String, Any> = mapOf(
            PHOTO_FORMAT to "jpeg", ALSO_RAW to false, PHOTO_SIZE to "default", PHOTO_QUALITY to 2, SWITCH_LENSES to true,
            MOTION_PHOTOS to false, AUTO_LEVEL to false, MIRROR to true, SCREEN_FLASH to true, REMOVE_LOCATION to true,
            PROCESSING to "medium", NEVER_WAIT to true, OWN_MODES to false, KEEP_ORIGINAL to false,
            VIDEO_RES to "1080p", VIDEO_FPS to 30, VIDEO_FORMAT to "h264", HDR_VIDEO to false, STABILISATION to "standard",
            SLOW_FPS to 120, TIMELAPSE to "auto", MICROPHONE to "phone", STEREO to true, WIND_NOISE to false,
            SCAN_AUTO_CAPTURE to false, SCAN_OPEN_LINKS to false, SCAN_MODE to "auto",
            VOLUME_KEYS to "shutter", BT_SHUTTER to true, HOLD_BURST to true, DOUBLE_TAP_FLIP to true,
            SHAPE to "full", TIMER to "off", FLASH to "auto", GRID to false, LEVEL to false, LOCATION to false, SHUTTER_SOUND to false,
            REMEMBER_QUICK to false, REMEMBER_MODE to false, LAST_TAB to "photo", LAST_PHOTO_MODE to "photo", LAST_VIDEO_MODE to "video",
            FRAMING_HELP to false,
        )

        /** Words a settings file may carry for each text setting; anything else is ignored (the file is from outside). */
        val TEXTS: Map<String, (String) -> Boolean> = mapOf(
            PHOTO_FORMAT to { v -> v in setOf("jpeg", "ultrahdr", "heic", "avif") },
            PHOTO_SIZE to { v -> v in setOf("default", "12mp", "full") },
            PROCESSING to { v -> Processing.entries.any { it.id == v } },
            VIDEO_RES to { v -> v in setOf("4k", "1080p", "720p") },
            VIDEO_FORMAT to { v -> v in setOf("h264", "h265", "av1") },
            STABILISATION to { v -> v in setOf("off", "standard", "extra") },
            TIMELAPSE to { v -> v in setOf("auto", "x10", "x30") },
            MICROPHONE to { v -> v in setOf("phone", "usb", "bluetooth") },
            SCAN_MODE to { v -> v in setOf("auto", "codes", "documents", "text") },
            VOLUME_KEYS to { v -> v in setOf("shutter", "zoom", "off") },
            SHAPE to { v -> Shape.entries.any { it.id == v } },
            TIMER to { v -> v in setOf("off", "3", "10", "palm") },
            FLASH to { v -> v in setOf("auto", "on", "off") },
            LAST_TAB to { v -> Tab.entries.any { it.id == v } },
            LAST_PHOTO_MODE to { v -> v in PhotoMode.entries.map { it.id } },
            LAST_VIDEO_MODE to { v -> v in VideoMode.entries.map { it.id } },
        )
    }
}

/** The swipeable mode row over the picture on the Photo tab. */
enum class PhotoMode(val id: String) { PANORAMA("panorama"), PORTRAIT("portrait"), PHOTO("photo"), NIGHT("night"), ASTRO("astro"), LONG_EXPOSURE("long") }

/** The swipeable mode row on the Video tab. */
enum class VideoMode(val id: String) { SLOW_MOTION("slow"), VIDEO("video"), TIME_LAPSE("lapse") }
