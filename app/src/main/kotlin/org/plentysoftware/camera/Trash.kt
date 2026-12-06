package org.plentysoftware.camera

import android.content.Context
import android.net.Uri
import org.json.JSONObject
import org.plentysoftware.bin.PlentyBin
import java.io.File

/**
 * Deleting from "Just taken" puts the picture in the Plenty recycle bin for 30 days, the same as everywhere in the family.
 * The picture's bytes wait in Camera's own private folder (never in the phone's gallery while it's in the bin), and
 * Put back saves it into the camera folder again.
 */
object Trash {
    const val KIND = "photo"
    private const val DIR = "bin_photos"
    private const val MAX_BYTES = 512L * 1024 * 1024

    private fun dir(c: Context) = File(c.filesDir, DIR).apply { mkdirs() }

    fun register(app: android.app.Application) {
        PlentyBin.restorers[KIND] = { c, e -> restore(c, e.data) }
        // clearing the bin empties the files too
        PlentyBin.emptier = { c ->
            PlentyBin.empty(c)
            dir(c).listFiles()?.forEach { it.delete() }
        }
        Thread { sweep(app) }.start()
    }

    /** Takes [uri] out of the phone's gallery into the bin. False if it couldn't (then it isn't deleted). */
    fun delete(c: Context, uri: Uri, name: String, mime: String): Boolean {
        return try {
            val id = java.util.UUID.randomUUID().toString()
            val file = File(dir(c), id)
            val size = c.contentResolver.openInputStream(uri)?.use { i -> file.outputStream().use { o -> i.copyTo(o, 64 * 1024) } } ?: return false
            if (size <= 0 || size > MAX_BYTES) { file.delete(); return false }
            // it's safely in the bin: now take it out of the camera folder
            val removed = try { c.contentResolver.delete(uri, null, null) > 0 } catch (_: Exception) { false }
            if (!removed) { file.delete(); return false }
            val data = JSONObject().put("file", id).put("name", name).put("mime", mime).toString()
            PlentyBin.put(c, KIND, name, c.getString(R.string.cam_bin_detail, android.text.format.Formatter.formatShortFileSize(c, size)), data)
            true
        } catch (_: Exception) {
            false
        }
    }

    /** Puts a picture back into the camera folder (or the chosen one). */
    fun restore(c: Context, data: String): Boolean {
        return try {
            val o = JSONObject(data)
            val id = o.getString("file")
            if (!id.matches(Regex("[0-9a-f-]{36}"))) return false
            val file = File(dir(c), id)
            if (!file.exists()) return false
            val name = o.optString("name").ifBlank { "IMG_restored.jpg" }.replace(Regex("[/\\\\:*?\"<>|]"), "_")
            val mime = o.optString("mime").ifBlank { Storage.mimeFor(name.substringAfterLast('.', "jpg")) }
            val w = Storage.open(c, name, mime)
            try {
                w.write(file.inputStream())
                w.finish()
            } catch (e: Exception) {
                w.abandon()
                return false
            }
            file.delete()
            true
        } catch (_: Exception) {
            false
        }
    }

    /** Clears out bytes the bin no longer lists (after 30 days, or "Delete for good" in the bin). */
    fun sweep(c: Context) {
        try {
            val keep = PlentyBin.all(c).filter { it.kind == KIND }.mapNotNull { runCatching { JSONObject(it.data).getString("file") }.getOrNull() }.toSet()
            dir(c).listFiles()?.forEach { if (it.name !in keep && System.currentTimeMillis() - it.lastModified() > 60_000) it.delete() }
        } catch (_: Exception) {
        }
    }
}
