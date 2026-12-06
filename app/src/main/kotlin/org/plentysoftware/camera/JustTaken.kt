package org.plentysoftware.camera

import android.app.Activity
import android.content.ClipData
import android.content.Intent
import android.graphics.Color
import android.graphics.Typeface
import android.net.Uri
import android.os.Build
import android.provider.MediaStore
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.exifinterface.media.ExifInterface
import org.fossify.commons.extensions.getTextSize
import org.fossify.commons.extensions.toast
import org.plentysoftware.share.PlentyFileProvider
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.choose
import org.plentysoftware.ui.PlentyUi
import java.io.File

/**
 * The sheet that opens from the thumbnail: the picture just taken, and what people do next. Gallery, Send to (a Plenty
 * app that's installed), Share (with the place taken out), Edit, Favourite and Delete (to the recycle bin for 30 days).
 */
object JustTaken {
    /** The Plenty apps a picture can be sent to, and the actions they answer. Only the ones that are installed are shown. */
    private val TARGETS = listOf(
        Triple("org.plentysoftware.plants", R.string.cam_app_plants, "org.plentysoftware.plants"),
        Triple("org.plentysoftware.notes", R.string.cam_app_notes, "org.plentysoftware.notes"),
        Triple("org.plentysoftware.warranty", R.string.cam_app_warranty, "org.plentysoftware.warranty"),
        Triple("org.plentysoftware.recipes", R.string.cam_app_recipes, "org.plentysoftware.recipes"),
    )

    fun installed(activity: Activity, pkg: String) = try { activity.packageManager.getPackageInfo(pkg, 0); true } catch (_: Exception) { false }

    fun build(
        activity: Activity, saved: Storage.Saved, shape: Shape, prefs: CameraPrefs, accent: Int,
        close: () -> Unit, openGallery: (Uri?) -> Unit, afterDelete: () -> Unit,
    ): View {
        val dp = { v: Int -> PlentyUi.dp(activity, v) }
        val size = activity.getTextSize()
        val sheetColour = Color.argb(245, 24, 24, 24)
        val readable = PlentyTheme.readableAccent(accent, sheetColour, true)
        val box = LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(18), dp(10), dp(18), dp(18))
            background = PlentyUi.rounded(activity, sheetColour, 28, bottom = false)
            isClickable = true
        }
        box.addView(View(activity).apply { background = PlentyUi.rounded(activity, Color.argb(120, 255, 255, 255), 3) },
            LinearLayout.LayoutParams(dp(40), dp(5)).apply { gravity = Gravity.CENTER_HORIZONTAL; bottomMargin = dp(8) })
        val preview = ImageView(activity).apply {
            scaleType = ImageView.ScaleType.FIT_CENTER
            contentDescription = activity.getString(R.string.cam_last_photo)
            adjustViewBounds = true
        }
        box.addView(preview, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, (activity.resources.displayMetrics.heightPixels * 0.34f).toInt()))
        Thread { val b = Bitmaps.load(activity, saved.uri, 1200); activity.runOnUiThread { if (b != null) preview.setImageBitmap(b) } }.start()

        fun action(text: String, danger: Boolean = false, onClick: () -> Unit) = TextView(activity).apply {
            this.text = text
            gravity = Gravity.CENTER_VERTICAL
            minHeight = dp(52)
            setPadding(dp(6), 0, dp(6), 0)
            setTextColor(if (danger) 0xFFFF8A80.toInt() else Color.WHITE)
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size)
            isClickable = true
            setOnClickListener { onClick() }
        }

        box.addView(action(activity.getString(R.string.cam_open_in_gallery)) { close(); openGallery(saved.uri) }.apply { setTextColor(readable); setTypeface(typeface, Typeface.BOLD) })

        val targets = TARGETS.filter { installed(activity, it.first) || installed(activity, it.first + ".debug") }
        if (targets.isNotEmpty()) {
            box.addView(action(activity.getString(R.string.cam_send_to)) {
                val labels = targets.map { activity.getString(it.second) }
                PlentyDialogs.choose(activity, activity.getString(R.string.cam_send_to), null, targets.mapIndexed { i, t ->
                    PlentyChoiceOf(labels[i]) { sendTo(activity, saved, if (installed(activity, t.first)) t.first else t.first + ".debug") }
                })
            })
        }
        box.addView(action(activity.getString(R.string.cam_share)) { share(activity, saved, prefs.removeLocationWhenSharing) })
        box.addView(action(activity.getString(R.string.cam_edit)) { edit(activity, saved) })
        if (Build.VERSION.SDK_INT >= 30) box.addView(action(activity.getString(R.string.cam_favourite)) { favourite(activity, saved) })
        box.addView(action(activity.getString(R.string.cam_delete), danger = true) {
            PlentyDialogs.show(activity, activity.getString(R.string.cam_delete_title), activity.getString(R.string.cam_delete_body), activity.getString(R.string.cam_delete),
                { if (Trash.delete(activity, saved.uri, saved.name, saved.mime)) { activity.toast(R.string.cam_moved_to_bin); close(); afterDelete() } else activity.toast(R.string.cam_cant_delete) },
                activity.getString(R.string.cam_cancel))
        })
        return box
    }

    private fun PlentyChoiceOf(label: String, onPick: () -> Unit) = org.plentysoftware.ui.PlentyChoice(label, null, false, onPick)

    /** A copy for sharing: the picture with the place it was taken removed, if that's on. It only ever lives in the cache. */
    fun shareCopy(activity: Activity, saved: Storage.Saved, stripLocation: Boolean): Uri? = try {
        val file: File = PlentyFileProvider.file(activity, saved.name.ifBlank { "photo.jpg" })
        activity.contentResolver.openInputStream(saved.uri)?.use { i -> file.outputStream().use { o -> i.copyTo(o) } }
        if (stripLocation && saved.mime == "image/jpeg") {
            val exif = ExifInterface(file.absolutePath)
            listOf(ExifInterface.TAG_GPS_LATITUDE, ExifInterface.TAG_GPS_LATITUDE_REF, ExifInterface.TAG_GPS_LONGITUDE, ExifInterface.TAG_GPS_LONGITUDE_REF,
                ExifInterface.TAG_GPS_ALTITUDE, ExifInterface.TAG_GPS_ALTITUDE_REF, ExifInterface.TAG_GPS_TIMESTAMP, ExifInterface.TAG_GPS_DATESTAMP,
                ExifInterface.TAG_GPS_PROCESSING_METHOD, ExifInterface.TAG_GPS_SPEED, ExifInterface.TAG_GPS_IMG_DIRECTION).forEach { exif.setAttribute(it, null) }
            exif.saveAttributes()
        }
        PlentyFileProvider.uri(activity, file)
    } catch (_: Exception) { null }

    private fun share(activity: Activity, saved: Storage.Saved, strip: Boolean) {
        val uri = shareCopy(activity, saved, strip) ?: return activity.toast(R.string.cam_cant_share)
        val i = Intent(Intent.ACTION_SEND).setType(saved.mime).putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        i.clipData = ClipData.newRawUri("", uri)
        activity.startActivity(Intent.createChooser(i, null))
    }

    private fun sendTo(activity: Activity, saved: Storage.Saved, pkg: String) {
        val uri = shareCopy(activity, saved, true) ?: return activity.toast(R.string.cam_cant_share)
        val i = Intent(Intent.ACTION_SEND).setType(saved.mime).setPackage(pkg).putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        i.clipData = ClipData.newRawUri("", uri)
        try { activity.startActivity(i) } catch (_: Exception) { activity.toast(R.string.cam_cant_share) }
    }

    private fun edit(activity: Activity, saved: Storage.Saved) {
        val i = Intent(Intent.ACTION_EDIT).setDataAndType(saved.uri, saved.mime).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
        try { activity.startActivity(i) } catch (_: Exception) { activity.toast(R.string.cam_no_editor) }
    }

    private fun favourite(activity: Activity, saved: Storage.Saved) {
        if (Build.VERSION.SDK_INT < 30) return
        try {
            val req = MediaStore.createFavoriteRequest(activity.contentResolver, listOf(saved.uri), true)
            activity.startIntentSenderForResult(req.intentSender, 4711, null, 0, 0, 0)
        } catch (_: Exception) { activity.toast(R.string.cam_cant_favourite) }
    }
}
