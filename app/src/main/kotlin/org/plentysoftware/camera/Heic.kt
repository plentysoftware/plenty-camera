package org.plentysoftware.camera

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import androidx.exifinterface.media.ExifInterface
import androidx.heifwriter.HeifWriter
import java.io.File

/** Saving a picture as HEIC (half the size of a JPEG for the same look). The phone must be Android 9 or newer. */
object Heic {
    /** Turns the JPEG [src] into a HEIC at [dest]. False if it couldn't, and nothing is left behind. */
    fun convert(src: File, dest: File, quality: Int): Boolean {
        var bmp: Bitmap? = null
        try {
            bmp = BitmapFactory.decodeFile(src.absolutePath) ?: return false
            val turn = try { ExifInterface(src.absolutePath).rotationDegrees } catch (_: Throwable) { 0 }
            if (turn != 0) {
                val r = Bitmap.createBitmap(bmp, 0, 0, bmp.width, bmp.height, Matrix().apply { postRotate(turn.toFloat()) }, true)
                if (r !== bmp) bmp.recycle()
                bmp = r
            }
            val writer = HeifWriter.Builder(dest.absolutePath, bmp.width, bmp.height, HeifWriter.INPUT_MODE_BITMAP)
                .setQuality(quality.coerceIn(50, 100))
                .setMaxImages(1)
                .build()
            writer.start()
            writer.addBitmap(bmp)
            writer.stop(0)
            writer.close()
            return dest.length() > 0
        } catch (_: Throwable) {
            dest.delete()
            return false
        } finally {
            bmp?.recycle()
        }
    }
}
