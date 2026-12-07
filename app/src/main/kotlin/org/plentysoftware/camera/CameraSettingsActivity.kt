package org.plentysoftware.camera

import android.Manifest
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import androidx.activity.result.contract.ActivityResultContracts
import org.fossify.commons.extensions.toast
import org.plentysoftware.settings.ConnectPage
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages

/** Plenty Camera's settings: the shared pages in the shared order, with Camera's own between Your data and Notifications. */
class CameraSettingsActivity : CameraBaseActivity() {
    private lateinit var screen: PlentySettingsScreen
    private val prefs by lazy { CameraPrefs(this) }
    private val caps by lazy { Capabilities.get(this) }

    private val askLocation = registerForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) { r ->
        prefs.location = r.values.any { it }
        if (!prefs.location) toast(R.string.cam_location_not_allowed)
        screen.draw()
    }

    private val pickFolder = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri != null) {
            try {
                contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
                prefs.saveFolder = uri.toString()
            } catch (_: Exception) { toast(R.string.cam_cant_save) }
        }
        screen.draw()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row -> if (SharedPages.changesLook(row, this)) recreate() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
    }

    private fun s(id: Int) = getString(id)

    private fun page(id: String): SettingsPage? = when (id) {
        PlentySettingsScreen.MAIN -> main()
        PHOTOS -> photos()
        PROCESSING -> processing()
        MODELS -> models()
        VIDEOS -> videos()
        SCANNING -> scanning()
        BUTTONS -> buttons()
        OPENING -> opening()
        SAVED -> saved()
        ConnectPage.ID -> ConnectPage.page(
            activity = this,
            kinds = listOf("settings" to s(R.string.cam_sync_settings)),
            syncNow = { screen.draw() },
            redraw = { screen.draw() },
            note = s(R.string.cam_connect_note),
        )
        SharedPages.PRIVACY -> SharedPages.privacy(this, { screen.draw() }, more = listOf(
            SettingsSection(
                s(R.string.cam_section_pictures), listOf(
                    SettingsRow.Toggle(s(R.string.cam_add_place), s(R.string.cam_add_place_info),
                        get = { prefs.location && Where.allowed(this) },
                        set = { on ->
                            if (on && !Where.allowed(this)) askLocation.launch(arrayOf(Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION))
                            else prefs.location = on
                        }),
                    SettingsRow.Toggle(s(R.string.cam_remove_place), s(R.string.cam_remove_place_info), get = { prefs.removeLocationWhenSharing }, set = { prefs.removeLocationWhenSharing = it }),
                    SettingsRow.Note(s(R.string.cam_privacy_note)),
                )
            ),
        ))
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        return SharedPages.main(
            context = this,
            icon = R.drawable.cam_ic_photo,
            description = s(R.string.cam_settings_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.cam_section_camera), listOf(
                        SettingsRow.Page(s(R.string.cam_photos), R.drawable.cam_ic_photo, PHOTOS),
                        SettingsRow.Page(s(R.string.cam_processing), R.drawable.cam_ic_sparkle, PROCESSING),
                        SettingsRow.Page(s(R.string.cam_models), R.drawable.cam_ic_tune, MODELS),
                        SettingsRow.Page(s(R.string.cam_videos), R.drawable.cam_ic_video, VIDEOS),
                        SettingsRow.Page(s(R.string.cam_scanning), R.drawable.cam_ic_scan, SCANNING),
                        SettingsRow.Page(s(R.string.cam_buttons), R.drawable.cam_ic_volume_keys, BUTTONS),
                        SettingsRow.Page(s(R.string.cam_when_opens), R.drawable.cam_ic_info, OPENING),
                        SettingsRow.Page(s(R.string.cam_where_saved), R.drawable.cam_ic_gallery, SAVED),
                    )
                ),
            ),
            notifications = false,
            about = SharedPages.AboutInfo(
                sourceUrl = REPO,
                whatsNewUrl = "$REPO/releases",
                credits = listOf(
                    "CameraX (Apache 2.0)" to "https://developer.android.com/jetpack/androidx/releases/camera",
                    "zxing-cpp (Apache 2.0)" to "https://github.com/zxing-cpp/zxing-cpp",
                    "Tesseract (Apache 2.0)" to "https://github.com/tesseract-ocr/tesseract",
                    "Tesseract4Android (Apache 2.0)" to "https://github.com/adaptech-cz/Tesseract4Android",
                ),
            ),
            helpUrl = "$REPO#help",
        )
    }

    /** Why some options aren't on the list: this phone's camera can't do them, or this version of Camera can't yet. */
    private fun whyMissing() = SettingsRow.Action(
        s(R.string.cam_why_missing), s(R.string.cam_why_missing_info), tappable = false, onClick = {},
    )

    private fun photos() = SettingsPage(
        PHOTOS, s(R.string.cam_photos), R.drawable.cam_ic_photo, s(R.string.cam_photos_desc), listOf(
            SettingsSection(
                s(R.string.cam_section_pictures), listOf(
                    SettingsRow.Choice(
                        s(R.string.cam_format), s(R.string.cam_format_info),
                        options = { listOf("jpeg" to "JPEG") + (if (caps.ultraHdr) listOf("ultrahdr" to "Ultra HDR") else emptyList()) + (if (android.os.Build.VERSION.SDK_INT >= 28) listOf("heic" to "HEIC") else emptyList()) },
                        get = { prefs.photoFormat.takeIf { it == "heic" || (it == "ultrahdr" && caps.ultraHdr) } ?: "jpeg" }, set = { prefs.photoFormat = it },
                        visible = { android.os.Build.VERSION.SDK_INT >= 28 || caps.ultraHdr },
                    ),
                    SettingsRow.Action(s(R.string.cam_format), s(R.string.cam_format_info), value = { "JPEG" }, tappable = false, onClick = {}, visible = { android.os.Build.VERSION.SDK_INT < 28 }),
                    SettingsRow.Choice(
                        s(R.string.cam_size), s(R.string.cam_size_info),
                        options = { listOf("default" to s(R.string.cam_size_default), "full" to getString(R.string.cam_size_full, caps.maxPhotoMegapixels.toInt())) },
                        get = { if (prefs.photoSize == "full") "full" else "default" }, set = { prefs.photoSize = it },
                        visible = { caps.maxPhotoMegapixels > 13f },
                    ),
                    SettingsRow.Choice(
                        s(R.string.cam_quality), s(R.string.cam_quality_info),
                        options = { listOf(1 to s(R.string.cam_quality_good), 2 to s(R.string.cam_quality_better), 3 to s(R.string.cam_quality_best)) },
                        get = { prefs.photoQuality }, set = { prefs.photoQuality = it },
                    ),
                    SettingsRow.Toggle(s(R.string.cam_switch_lenses), s(R.string.cam_switch_lenses_info), get = { prefs.switchLenses }, set = { prefs.switchLenses = it },
                        visible = { caps.lenses.count { it.kind != LensKind.FRONT } > 1 }),
                    SettingsRow.Toggle(s(R.string.cam_mirror), s(R.string.cam_mirror_info), get = { prefs.mirrorSelfies }, set = { prefs.mirrorSelfies = it }, visible = { caps.hasFront }),
                    SettingsRow.Toggle(s(R.string.cam_screen_flash), s(R.string.cam_screen_flash_info), get = { prefs.screenFlash }, set = { prefs.screenFlash = it }, visible = { caps.hasFront }),
                )
            ),
            SettingsSection(null, listOf(whyMissing())),
        )
    )

    private fun processing() = SettingsPage(
        PROCESSING, s(R.string.cam_processing), R.drawable.cam_ic_sparkle, s(R.string.cam_processing_desc), listOf(
            SettingsSection(
                s(R.string.cam_section_after_shutter), listOf(
                    SettingsRow.Choice(
                        s(R.string.cam_level), s(R.string.cam_level_info),
                        options = { Processing.entries.filter { it in Processing.AVAILABLE }.map { it to s(levelName(it)) } },
                        get = { Processing.effective(prefs.processing) }, set = { prefs.processing = it },
                    ),
                    SettingsRow.Toggle(s(R.string.cam_never_wait), s(R.string.cam_never_wait_info), get = { prefs.neverWait }, set = { prefs.neverWait = it }),
                    SettingsRow.Toggle(s(R.string.cam_keep_original), s(R.string.cam_keep_original_info), get = { prefs.keepOriginal }, set = { prefs.keepOriginal = it }),
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.cam_processing_note)))),
        )
    )

    private fun levelName(p: Processing) = when (p) { Processing.NONE -> R.string.cam_level_none; Processing.LIGHT -> R.string.cam_level_light; Processing.MEDIUM -> R.string.cam_level_medium; Processing.HEAVY -> R.string.cam_level_heavy }

    private fun models() = SettingsPage(
        MODELS, s(R.string.cam_models), R.drawable.cam_ic_tune, s(R.string.cam_models_desc), listOf(
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.cam_models_empty)))),
        )
    )

    private fun videos() = SettingsPage(
        VIDEOS, s(R.string.cam_videos), R.drawable.cam_ic_video, s(R.string.cam_videos_desc), listOf(
            SettingsSection(
                s(R.string.cam_section_recording), listOf(
                    SettingsRow.Choice(
                        s(R.string.cam_resolution), s(R.string.cam_resolution_info),
                        options = { caps.videoOptions.map { it.name to it.name.replace("p", " p").replace("4k", "4K").replace(" p", "p") } },
                        get = { prefs.videoResolution }, set = { prefs.videoResolution = it },
                        visible = { caps.videoOptions.size > 1 },
                    ),
                    SettingsRow.Choice(
                        s(R.string.cam_fps), s(R.string.cam_fps_info),
                        options = { listOf(30 to "30", 60 to "60") },
                        get = { if (prefs.videoFps == 60) 60 else 30 }, set = { prefs.videoFps = it },
                    ),
                    SettingsRow.Toggle(s(R.string.cam_hdr_video), s(R.string.cam_hdr_video_info), get = { prefs.hdrVideo }, set = { prefs.hdrVideo = it }, visible = { caps.hdr10 }),
                    SettingsRow.Action(s(R.string.cam_video_format), s(R.string.cam_video_format_info), value = { if (prefs.hdrVideo && caps.hdr10) "H.265 HDR" else "H.264" }, tappable = false, onClick = {}),
                )
            ),
            SettingsSection(null, listOf(whyMissing())),
        )
    )

    private fun scanning() = SettingsPage(
        SCANNING, s(R.string.cam_scanning), R.drawable.cam_ic_scan, s(R.string.cam_scanning_desc), listOf(
            SettingsSection(
                s(R.string.cam_section_scan), listOf(
                    SettingsRow.Choice(
                        s(R.string.cam_scan_start), s(R.string.cam_scan_start_info),
                        options = { ScanScreen.MODES.map { it.first to s(it.second) } },
                        get = { prefs.scanMode }, set = { prefs.scanMode = it },
                    ),
                    SettingsRow.Toggle(s(R.string.cam_open_links), s(R.string.cam_open_links_info), get = { prefs.scanOpenLinks }, set = { prefs.scanOpenLinks = it }),
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.cam_scanning_note)))),
        )
    )

    private fun buttons() = SettingsPage(
        BUTTONS, s(R.string.cam_buttons), R.drawable.cam_ic_volume_keys, s(R.string.cam_buttons_desc), listOf(
            SettingsSection(
                s(R.string.cam_section_buttons), listOf(
                    SettingsRow.Choice(
                        s(R.string.cam_volume_keys), s(R.string.cam_volume_keys_info),
                        options = { listOf("shutter" to s(R.string.cam_keys_shutter), "zoom" to s(R.string.cam_keys_zoom), "off" to s(R.string.cam_off)) },
                        get = { prefs.volumeKeys }, set = { prefs.volumeKeys = it },
                    ),
                    SettingsRow.Toggle(s(R.string.cam_bluetooth), s(R.string.cam_bluetooth_info), get = { prefs.bluetoothShutter }, set = { prefs.bluetoothShutter = it }),
                    SettingsRow.Toggle(s(R.string.cam_hold_burst), s(R.string.cam_hold_burst_info), get = { prefs.holdForBurst }, set = { prefs.holdForBurst = it }),
                    SettingsRow.Toggle(s(R.string.cam_double_tap), s(R.string.cam_double_tap_info), get = { prefs.doubleTapFlip }, set = { prefs.doubleTapFlip = it }, visible = { caps.hasFront && caps.hasBack }),
                )
            ),
        )
    )

    private fun opening() = SettingsPage(
        OPENING, s(R.string.cam_when_opens), R.drawable.cam_ic_info, s(R.string.cam_when_opens_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Toggle(s(R.string.cam_remember_quick), s(R.string.cam_remember_quick_info), get = { prefs.rememberQuick }, set = { prefs.rememberQuick = it }),
                    SettingsRow.Toggle(s(R.string.cam_remember_mode), s(R.string.cam_remember_mode_info), get = { prefs.rememberMode }, set = { prefs.rememberMode = it }),
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.cam_when_opens_note)))),
        )
    )

    private fun saved() = SettingsPage(
        SAVED, s(R.string.cam_where_saved), R.drawable.cam_ic_gallery, s(R.string.cam_where_saved_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.cam_folder), s(R.string.cam_folder_info), value = { folderName() }) { pickFolder.launch(null) },
                    SettingsRow.Action(s(R.string.cam_folder_usual), null, visible = { prefs.saveFolder.isNotBlank() }) { prefs.saveFolder = ""; screen.draw() },
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.cam_folder_note)))),
        )
    )

    private fun folderName(): String {
        val f = prefs.saveFolder
        if (f.isBlank()) return "DCIM/Camera"
        return try { Uri.parse(f).lastPathSegment?.substringAfterLast(':')?.ifBlank { null } ?: s(R.string.cam_folder_chosen) } catch (_: Exception) { s(R.string.cam_folder_chosen) }
    }

    companion object {
        const val PHOTOS = "photos"
        const val PROCESSING = "processing"
        const val MODELS = "models"
        const val VIDEOS = "videos"
        const val SCANNING = "scanning"
        const val BUTTONS = "buttons"
        const val OPENING = "opening"
        const val SAVED = "saved"
        const val REPO = "https://github.com/plentysoftware/plenty-camera"
    }
}
