package org.plentysoftware.camera

import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import androidx.documentfile.provider.DocumentFile
import java.io.File
import java.io.InputStream
import java.io.OutputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * Where pictures and videos are saved: the phone's own camera folder (DCIM/Camera) unless a folder was chosen. Everything
 * is written to a temporary name first and moved into place only when it's whole, so a crash never leaves half a photo.
 */
object Storage {
    /** What was saved. [uri] opens it; [name] is its file name. */
    data class Saved(val uri: Uri, val name: String, val mime: String, val bytes: Long)

    private val stamp = SimpleDateFormat("yyyyMMdd_HHmmss", Locale.US)

    /** "IMG_20261206_231500.jpg" (and "_2", "_3" when two are taken in the same second). */
    fun fileName(prefix: String, ext: String, at: Long = System.currentTimeMillis(), n: Int = 0): String =
        prefix + "_" + stamp.format(Date(at)) + (if (n > 0) "_" + (n + 1) else "") + "." + ext

    fun mimeFor(ext: String) = when (ext.lowercase(Locale.US)) {
        "jpg", "jpeg" -> "image/jpeg"
        "heic" -> "image/heic"
        "avif" -> "image/avif"
        "dng" -> "image/x-adobe-dng"
        "mp4" -> "video/mp4"
        "png" -> "image/png"
        "pdf" -> "application/pdf"
        else -> "application/octet-stream"
    }

    private fun isVideo(mime: String) = mime.startsWith("video/")

    /** The chosen folder, if one was picked and is still ours to write to. */
    private fun chosenFolder(context: Context): DocumentFile? {
        val s = CameraPrefs(context).saveFolder
        if (s.isBlank()) return null
        return try {
            val uri = Uri.parse(s)
            val granted = context.contentResolver.persistedUriPermissions.any { it.uri == uri && it.isWritePermission }
            if (!granted) null else DocumentFile.fromTreeUri(context, uri)?.takeIf { it.canWrite() }
        } catch (_: Exception) {
            null
        }
    }

    /** Opens a place to write [name]; call [Writer.finish] when it's whole, or [Writer.abandon] if it isn't. */
    fun open(context: Context, name: String, mime: String): Writer {
        val folder = chosenFolder(context)
        val unique = uniqueName(context, name, folder)
        return if (folder != null) {
            val file = folder.createFile(mime, unique.substringBeforeLast('.')) ?: throw java.io.IOException("can't make a file here")
            Writer(context, file.uri, file.name ?: unique, mime, false, null)
        } else if (Build.VERSION.SDK_INT >= 29) {
            val values = ContentValues().apply {
                put(MediaStore.MediaColumns.DISPLAY_NAME, unique)
                put(MediaStore.MediaColumns.MIME_TYPE, mime)
                put(MediaStore.MediaColumns.RELATIVE_PATH, (if (isVideo(mime)) Environment.DIRECTORY_DCIM else Environment.DIRECTORY_DCIM) + "/Camera")
                put(MediaStore.MediaColumns.IS_PENDING, 1)
            }
            val table = if (isVideo(mime)) MediaStore.Video.Media.EXTERNAL_CONTENT_URI else MediaStore.Images.Media.EXTERNAL_CONTENT_URI
            val uri = context.contentResolver.insert(table, values) ?: throw java.io.IOException("can't save here")
            Writer(context, uri, unique, mime, true, null)
        } else {
            // Android 8 and 9: straight into the camera folder, then the media scanner
            val dir = File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DCIM), "Camera").apply { mkdirs() }
            val file = File(dir, unique)
            Writer(context, Uri.fromFile(file), unique, mime, false, file)
        }
    }

    /** A place for a scanned document (a PDF): the Documents folder's "Scans", not the photo folder. */
    fun openDocument(context: Context, name: String): Writer {
        val mime = "application/pdf"
        return if (Build.VERSION.SDK_INT >= 29) {
            val values = ContentValues().apply {
                put(MediaStore.MediaColumns.DISPLAY_NAME, name)
                put(MediaStore.MediaColumns.MIME_TYPE, mime)
                put(MediaStore.MediaColumns.RELATIVE_PATH, Environment.DIRECTORY_DOCUMENTS + "/Scans")
                put(MediaStore.MediaColumns.IS_PENDING, 1)
            }
            val uri = context.contentResolver.insert(MediaStore.Files.getContentUri("external"), values) ?: throw java.io.IOException("can't save here")
            Writer(context, uri, name, mime, true, null)
        } else {
            val dir = File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DOCUMENTS), "Scans").apply { mkdirs() }
            var file = File(dir, name)
            var n = 1
            while (file.exists() && n < 999) { n++; file = File(dir, name.substringBeforeLast('.') + "_" + n + ".pdf") }
            Writer(context, Uri.fromFile(file), file.name, mime, false, file)
        }
    }

    private fun uniqueName(context: Context, name: String, folder: DocumentFile?): String {
        val base = name.substringBeforeLast('.')
        val ext = name.substringAfterLast('.', "")
        var n = 0
        fun taken(candidate: String): Boolean = when {
            folder != null -> folder.findFile(candidate) != null
            Build.VERSION.SDK_INT >= 29 -> context.contentResolver.query(
                MediaStore.Files.getContentUri("external"), arrayOf(MediaStore.MediaColumns._ID),
                "${MediaStore.MediaColumns.DISPLAY_NAME}=? AND ${MediaStore.MediaColumns.RELATIVE_PATH} LIKE ?", arrayOf(candidate, "DCIM/Camera%"), null,
            )?.use { it.count > 0 } == true
            else -> File(File(Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_DCIM), "Camera"), candidate).exists()
        }
        var candidate = name
        while (taken(candidate) && n < 999) {
            n++
            candidate = "${base}_${n + 1}.$ext"
        }
        return candidate
    }

    class Writer internal constructor(
        private val context: Context,
        val uri: Uri,
        val name: String,
        val mime: String,
        private val pending: Boolean,
        private val plainFile: File?,
    ) {
        private var out: OutputStream? = null

        fun stream(): OutputStream = out ?: (plainFile?.outputStream() ?: context.contentResolver.openOutputStream(uri, "w") ?: throw java.io.IOException("can't write here")).also { out = it }

        fun write(input: InputStream) {
            input.use { i -> stream().use { o -> i.copyTo(o, 64 * 1024) } }
            out = null
        }

        fun write(bytes: ByteArray) {
            stream().use { it.write(bytes) }
            out = null
        }

        /** Whole: it shows in Gallery and other apps now. */
        fun finish(): Saved {
            try {
                out?.close()
            } catch (_: Exception) {
            }
            out = null
            if (pending) {
                val v = ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }
                context.contentResolver.update(uri, v, null, null)
            }
            if (plainFile != null) android.media.MediaScannerConnection.scanFile(context, arrayOf(plainFile.absolutePath), arrayOf(mime), null)
            val size = try {
                plainFile?.length() ?: context.contentResolver.openAssetFileDescriptor(uri, "r")?.use { it.length } ?: 0L
            } catch (_: Exception) {
                0L
            }
            return Saved(uri, name, mime, size)
        }

        /** Not whole: take it away again. */
        fun abandon() {
            try {
                out?.close()
            } catch (_: Exception) {
            }
            try {
                if (plainFile != null) plainFile.delete() else context.contentResolver.delete(uri, null, null)
            } catch (_: Exception) {
            }
        }
    }

    /** Pictures and videos taken today in the camera folder, newest first (for the thumbnail and the count). */
    fun latest(context: Context): Saved? {
        if (Build.VERSION.SDK_INT < 29) return null
        return try {
            context.contentResolver.query(
                MediaStore.Files.getContentUri("external"),
                arrayOf(MediaStore.MediaColumns._ID, MediaStore.MediaColumns.DISPLAY_NAME, MediaStore.MediaColumns.MIME_TYPE, MediaStore.MediaColumns.SIZE),
                "${MediaStore.MediaColumns.RELATIVE_PATH} LIKE ? AND (${MediaStore.Files.FileColumns.MEDIA_TYPE}=? OR ${MediaStore.Files.FileColumns.MEDIA_TYPE}=?) AND ${MediaStore.MediaColumns.OWNER_PACKAGE_NAME}=?",
                arrayOf("DCIM/Camera%", MediaStore.Files.FileColumns.MEDIA_TYPE_IMAGE.toString(), MediaStore.Files.FileColumns.MEDIA_TYPE_VIDEO.toString(), context.packageName),
                "${MediaStore.MediaColumns.DATE_ADDED} DESC",
            )?.use { c ->
                if (!c.moveToFirst()) return null
                val id = c.getLong(0)
                val mime = c.getString(2) ?: ""
                val base = if (mime.startsWith("video/")) MediaStore.Video.Media.EXTERNAL_CONTENT_URI else MediaStore.Images.Media.EXTERNAL_CONTENT_URI
                Saved(ContentUris.withAppendedId(base, id), c.getString(1) ?: "", mime, c.getLong(3))
            }
        } catch (_: Exception) {
            null
        }
    }
}
