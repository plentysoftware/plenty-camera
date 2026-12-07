package org.plentysoftware.camera

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.BitmapRegionDecoder
import android.graphics.Rect
import androidx.exifinterface.media.ExifInterface
import java.io.File

/** How frames are joined into one picture. */
enum class StackKind {
    /** The average of every frame: smooth water and clouds, and less noise. */
    AVERAGE,

    /** The brightest of every frame at each spot: light trails and star trails. */
    LIGHTEN,
}

/**
 * Joins many pictures of the same scene into one (Long exposure and Astro). It works a strip of rows at a time, so a 12 MP
 * stack never needs more than the finished picture and one small strip in memory. The maths is plain and tested (StackingTest).
 */
object Stacking {
    private const val STRIP_ROWS = 256

    /** Adds one frame's pixels (ARGB) into the running totals. [sum] holds 3 numbers per pixel (red, green, blue). */
    fun add(kind: StackKind, sum: IntArray, pixels: IntArray, count: Int) {
        for (i in pixels.indices) {
            val p = pixels[i]
            val r = (p shr 16) and 0xFF
            val g = (p shr 8) and 0xFF
            val b = p and 0xFF
            val o = i * 3
            when (kind) {
                StackKind.AVERAGE -> { sum[o] += r; sum[o + 1] += g; sum[o + 2] += b }
                StackKind.LIGHTEN -> {
                    // the first frame sets the start; after that the brightest wins
                    if (count == 0 || luma(r, g, b) > luma(sum[o], sum[o + 1], sum[o + 2])) { sum[o] = r; sum[o + 1] = g; sum[o + 2] = b }
                }
            }
        }
    }

    private fun luma(r: Int, g: Int, b: Int) = r * 3 + g * 6 + b

    /** The finished pixels from the totals after [frames] frames. */
    fun finish(kind: StackKind, sum: IntArray, out: IntArray, frames: Int, gain: Float = 1f) {
        val n = frames.coerceAtLeast(1)
        for (i in out.indices) {
            val o = i * 3
            val r = if (kind == StackKind.AVERAGE) (sum[o] + n / 2) / n else sum[o]
            val g = if (kind == StackKind.AVERAGE) (sum[o + 1] + n / 2) / n else sum[o + 1]
            val b = if (kind == StackKind.AVERAGE) (sum[o + 2] + n / 2) / n else sum[o + 2]
            val rr = if (gain == 1f) r else (r * gain).toInt()
            val gg = if (gain == 1f) g else (g * gain).toInt()
            val bb = if (gain == 1f) b else (b * gain).toInt()
            out[i] = (0xFF shl 24) or (rr.coerceIn(0, 255) shl 16) or (gg.coerceIn(0, 255) shl 8) or bb.coerceIn(0, 255)
        }
    }

    /**
     * Stacks the JPEG [files] (all the same size) into one JPEG at [dest], keeping the first frame's details (time, orientation,
     * location if it had any). Returns false if there was nothing usable.
     */
    fun stack(files: List<File>, kind: StackKind, dest: File, quality: Int, gain: Float = 1f, progress: (Int) -> Unit = {}): Boolean {
        val usable = files.filter { it.exists() && it.length() > 0 }
        if (usable.isEmpty()) return false
        val first = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(usable[0].absolutePath, first)
        val w = first.outWidth
        val h = first.outHeight
        if (w <= 0 || h <= 0) return false
        val decoders = usable.mapNotNull { f -> try { BitmapRegionDecoder.newInstance(f.absolutePath, false) } catch (_: Throwable) { null } }
            .filter { it.width == w && it.height == h }
        if (decoders.isEmpty()) return false
        val result = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        try {
            var y = 0
            while (y < h) {
                val rows = minOf(STRIP_ROWS, h - y)
                val sum = IntArray(w * rows * 3)
                val pixels = IntArray(w * rows)
                val strip = Rect(0, y, w, y + rows)
                var count = 0
                for (d in decoders) {
                    val bmp = try { d.decodeRegion(strip, BitmapFactory.Options().apply { inPreferredConfig = Bitmap.Config.ARGB_8888 }) } catch (_: Throwable) { null } ?: continue
                    bmp.getPixels(pixels, 0, w, 0, 0, w, rows)
                    bmp.recycle()
                    add(kind, sum, pixels, count)
                    count++
                }
                finish(kind, sum, pixels, count, gain)
                result.setPixels(pixels, 0, w, 0, y, w, rows)
                y += rows
                progress(y * 100 / h)
            }
            dest.outputStream().use { result.compress(Bitmap.CompressFormat.JPEG, quality.coerceIn(60, 100), it) }
        } finally {
            result.recycle()
            decoders.forEach { try { it.recycle() } catch (_: Throwable) {} }
        }
        try { Pictures.copyDetails(usable[0], dest) } catch (_: Throwable) {}
        return true
    }
}
