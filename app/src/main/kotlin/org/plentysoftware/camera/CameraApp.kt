package org.plentysoftware.camera

import android.content.Context
import org.json.JSONObject
import org.plentysoftware.settings.PlentyPermissions
import org.plentysoftware.settings.PlentySettingsFile
import org.plentysoftware.settings.PlentySettingsRules
import org.plentysoftware.share.PlentyData
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Plenty Camera's application. Photos and videos never leave the phone and never go to Plenty Connect: it keeps
 * only Camera's settings (the shared settings-only sync). Your other phone, or a folder, gets the same settings.
 */
class CameraApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        // every setting with its default, so settings files, Move your data and phone sync give a new phone all of them
        PlentySettingsFile.addDefaults(PlentySettingsFile.MAIN_FILE, CameraPrefs.DEFAULTS)
        PlentySettingsRules.appTextRules = PlentySettingsRules.appTextRules + CameraPrefs.TEXTS
        // this phone's own: a folder, the time the model list was last looked at
        listOf(CameraPrefs.SAVE_FOLDER, CameraPrefs.MODELS_CHECKED).forEach { PlentySettingsFile.protect(PlentySettingsFile.MAIN_FILE, it) }
        PlentyData.app = CameraData
        // the shared Permissions page, in Camera's words
        PlentyPermissions.why = mapOf(
            PlentyPermissions.CAMERA to getString(R.string.cam_why_camera),
            PlentyPermissions.MICROPHONE to getString(R.string.cam_why_microphone),
            PlentyPermissions.LOCATION to getString(R.string.cam_why_location),
            PlentyPermissions.NEARBY to getString(R.string.cam_why_nearby),
            PlentyPermissions.STORAGE to getString(R.string.cam_why_storage),
        )
        // Plenty Connect keeps only Camera's settings (never a photo or a video), and so does phone-to-phone and folder sync
        org.plentysoftware.sync.PlentySync.register(this, org.plentysoftware.sync.PlentySync.settingsSource())
        // First open: the privacy promise is Camera's own
        org.plentysoftware.welcome.PlentyWelcome.privacyNote = getString(R.string.cam_privacy_title) to getString(R.string.cam_privacy_note)
        // The recycle bin: a deleted photo waits 30 days and goes back where it was
        Trash.register(this)
    }
}

/** Your data: Camera's settings as one file. Photos and videos are in the phone's own camera folder, not in here. */
object CameraData : PlentyDataSource {
    override val appName = "Plenty Camera"
    override val kind = "settings"
    private const val MAX_IMPORT = 1024 * 1024

    override fun export(context: Context) = PlentyExport(
        "plenty-camera-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".json",
        "application/json",
        JSONObject().put("app", "camera").put("version", 1).put("settings", PlentySettingsFile.toJson(context)).toString(2).toByteArray(),
    )

    override fun import(context: Context, bytes: ByteArray, name: String?): String {
        if (bytes.size > MAX_IMPORT) throw IllegalArgumentException(context.getString(R.string.cam_import_not_camera))
        val o = try {
            JSONObject(bytes.toString(Charsets.UTF_8))
        } catch (_: Exception) {
            throw IllegalArgumentException(context.getString(R.string.cam_import_not_camera))
        }
        if (o.optString("app") != "camera") throw IllegalArgumentException(context.getString(R.string.cam_import_not_camera))
        val s = o.optJSONObject("settings") ?: throw IllegalArgumentException(context.getString(R.string.cam_import_not_camera))
        // checked against the known keys and their allowed words and ranges; this phone's own settings are never changed
        val n = PlentySettingsFile.fromJson(context, s)
        PlentySettingsFile.afterImport(context)
        return context.getString(R.string.cam_imported_settings, n)
    }
}
