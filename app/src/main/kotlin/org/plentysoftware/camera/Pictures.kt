package org.plentysoftware.camera

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Canvas
import android.graphics.ColorMatrix
import android.graphics.ColorMatrixColorFilter
import android.graphics.Paint
import android.graphics.PorterDuff
import android.graphics.PorterDuffXfermode
import androidx.exifinterface.media.ExifInterface
import java.io.File
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicInteger

/**
 * What happens to a picture after the shutter: it goes in a queue that works in the background, so the next picture can be
 * taken straight away. Each one is saved into the camera folder only once it's whole.
 */
object Pictures {
    private val queue = Executors.newSingleThreadExecutor { r -> Thread(r, "camera-pictures").apply { priority = Thread.NORM_PRIORITY - 1 } }
    private val waiting = AtomicInteger(0)

    /** Listens for how many pictures are still being worked on (the thumbnail's count) and for each one that's saved. */
    interface Listener {
        fun waiting(count: Int)
        fun saved(saved: Storage.Saved)
    }

    @Volatile var listener: Listener? = null

    fun pending() = waiting.get()

    /** Pictures piling up: with "Never make me wait" the next ones are taken with a lighter level. */
    const val PILE_UP = 3

    /** The level to use for the next picture: the chosen one, or Light when pictures are piling up and the person asked never to wait. */
    fun levelFor(chosen: Processing, pending: Int, neverWait: Boolean, available: Set<Processing> = Processing.AVAILABLE): Processing {
        val level = Processing.effective(chosen, available)
        return if (neverWait && pending >= PILE_UP && level.ordinal > Processing.LIGHT.ordinal) Processing.LIGHT else level
    }

    /** Where Light stops: a picture bigger than this many pixels is only saved as it came (it wouldn't fit in memory twice). */
    const val LIGHT_MAX_PIXELS = 24_000_000L

    class Job(
        val temp: File,
        val level: Processing,
        val name: String,
        val quality: Int,
        val keepOriginal: Boolean,
        val rawTemp: File? = null,
        /** Save exactly as the camera made it (an Ultra HDR picture would lose its extra brightness data if tidied). */
        val asIs: Boolean = false,
    )

    /** Queues [job]: tidies it if its level asks, saves it, and tells the [listener]. [done] gets null if it failed. */
    fun enqueue(context: Context, job: Job, done: (Storage.Saved?) -> Unit = {}) {
        val app = context.applicationContext
        listener?.waiting(waiting.incrementAndGet()) ?: waiting.incrementAndGet()
        queue.execute {
            var saved: Storage.Saved? = null
            try {
                saved = process(app, job)
                // the RAW (DNG) file that came with the picture is saved beside it under the same name
                job.rawTemp?.let { raw -> try { store(app, raw, job.name.substringBeforeLast('.') + ".dng") } catch (_: Throwable) {} }
            } catch (_: Throwable) {
                // out of memory or an unreadable file: keep the picture exactly as the camera made it
                saved = try { store(app, job.temp, job.name) } catch (_: Throwable) { null }
            } finally {
                job.temp.delete()
                job.rawTemp?.delete()
                val left = waiting.decrementAndGet()
                listener?.waiting(left)
            }
            if (saved != null) listener?.saved(saved)
            done(saved)
        }
    }

    /** Queues any longer piece of work that ends in a saved file (a stacked picture, a time-lapse video); [work] returns what it saved, or null. */
    fun enqueueWork(work: () -> Storage.Saved?) {
        listener?.waiting(waiting.incrementAndGet()) ?: waiting.incrementAndGet()
        queue.execute {
            var saved: Storage.Saved? = null
            try { saved = work() } catch (_: Throwable) { saved = null } finally { listener?.waiting(waiting.decrementAndGet()) }
            if (saved != null) listener?.saved(saved)
        }
    }

    private fun process(context: Context, job: Job): Storage.Saved {
        if (job.asIs) return store(context, job.temp, job.name)
        // None leaves the picture alone; every other level at least tidies it (Medium and Heavy also merge a burst first, before they get here)
        val tidied = if (job.level == Processing.NONE) null else tidy(context, job.temp, job.quality)
        try {
            if (job.keepOriginal && tidied != null) store(context, job.temp, job.name.substringBeforeLast('.') + "_original.jpg")
            return finalise(context, tidied ?: job.temp, job.name, job.quality)
        } finally {
            tidied?.delete()
        }
    }

    /** Saves the finished JPEG under [name]; a name ending in .heic is saved as HEIC where the phone can, and as a JPEG if it can't. */
    fun finalise(context: Context, jpeg: File, name: String, quality: Int): Storage.Saved {
        if (name.endsWith(".heic", ignoreCase = true) && android.os.Build.VERSION.SDK_INT >= 28) {
            val out = File(context.cacheDir, "heic_" + System.nanoTime() + ".heic")
            try {
                if (Heic.convert(jpeg, out, quality)) return store(context, out, name)
            } finally {
                out.delete()
            }
        }
        return store(context, jpeg, if (name.endsWith(".heic", ignoreCase = true)) name.substringBeforeLast('.') + ".jpg" else name)
    }

    /** Copies the finished file into the camera folder. */
    fun store(context: Context, file: File, name: String): Storage.Saved {
        val w = Storage.open(context, name, Storage.mimeFor(name.substringAfterLast('.', "jpg")))
        try {
            w.write(file.inputStream())
            return w.finish()
        } catch (e: Throwable) {
            w.abandon()
            throw e
        }
    }

    // ---------------------------------------------------------------- Light: colour, contrast and a little sharpening

    private val TAGS = listOf(
        ExifInterface.TAG_ORIENTATION, ExifInterface.TAG_DATETIME, ExifInterface.TAG_DATETIME_ORIGINAL, ExifInterface.TAG_DATETIME_DIGITIZED,
        ExifInterface.TAG_MAKE, ExifInterface.TAG_MODEL, ExifInterface.TAG_F_NUMBER, ExifInterface.TAG_EXPOSURE_TIME,
        ExifInterface.TAG_PHOTOGRAPHIC_SENSITIVITY, ExifInterface.TAG_FOCAL_LENGTH, ExifInterface.TAG_FOCAL_LENGTH_IN_35MM_FILM,
        ExifInterface.TAG_FLASH, ExifInterface.TAG_WHITE_BALANCE, ExifInterface.TAG_EXPOSURE_BIAS_VALUE, ExifInterface.TAG_SUBSEC_TIME,
        ExifInterface.TAG_SUBSEC_TIME_ORIGINAL, ExifInterface.TAG_SUBSEC_TIME_DIGITIZED, ExifInterface.TAG_OFFSET_TIME,
        ExifInterface.TAG_OFFSET_TIME_ORIGINAL, ExifInterface.TAG_GPS_LATITUDE, ExifInterface.TAG_GPS_LATITUDE_REF,
        ExifInterface.TAG_GPS_LONGITUDE, ExifInterface.TAG_GPS_LONGITUDE_REF, ExifInterface.TAG_GPS_ALTITUDE,
        ExifInterface.TAG_GPS_ALTITUDE_REF, ExifInterface.TAG_GPS_TIMESTAMP, ExifInterface.TAG_GPS_DATESTAMP, ExifInterface.TAG_GPS_PROCESSING_METHOD,
    )

    /** The contrast and colour Light adds, as a colour matrix (a little more of each; plain numbers, tested in PicturesTest). */
    fun lightMatrix(contrast: Float = 1.08f, saturation: Float = 1.10f): ColorMatrix {
        val sat = ColorMatrix().apply { setSaturation(saturation) }
        val shift = (-0.5f * contrast + 0.5f) * 255f
        val con = ColorMatrix(floatArrayOf(
            contrast, 0f, 0f, 0f, shift,
            0f, contrast, 0f, 0f, shift,
            0f, 0f, contrast, 0f, shift,
            0f, 0f, 0f, 1f, 0f,
        ))
        sat.postConcat(con)
        return sat
    }

    /** Light: returns a new file with the tidied picture and the original's details, or null to keep the original as it is. */
    fun tidy(context: Context, src: File, quality: Int): File? {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(src.absolutePath, bounds)
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0 || bounds.outWidth.toLong() * bounds.outHeight > LIGHT_MAX_PIXELS) return null
        val w = bounds.outWidth
        val h = bounds.outHeight
        var original: Bitmap? = BitmapFactory.decodeFile(src.absolutePath, BitmapFactory.Options().apply { inMutable = false; inPreferredConfig = Bitmap.Config.ARGB_8888 })
            ?: return null
        val out = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        val canvas = Canvas(out)
        canvas.drawBitmap(original!!, 0f, 0f, Paint(Paint.FILTER_BITMAP_FLAG).apply { colorFilter = ColorMatrixColorFilter(lightMatrix()) })
        original.recycle()
        original = null
        sharpen(out)
        val dest = File(context.cacheDir, "tidy_" + System.nanoTime() + ".jpg")
        dest.outputStream().use { out.compress(Bitmap.CompressFormat.JPEG, quality.coerceIn(60, 100), it) }
        out.recycle()
        copyDetails(src, dest)
        return dest
    }

    /** A gentle sharpen: the picture's high-pass layer laid back over it with Overlay, at a low strength. */
    private fun sharpen(bitmap: Bitmap) {
        val w = bitmap.width
        val h = bitmap.height
        val step = 6
        val tiny = Bitmap.createScaledBitmap(bitmap, (w / step).coerceAtLeast(1), (h / step).coerceAtLeast(1), true)
        val inverted = Bitmap.createBitmap(tiny.width, tiny.height, Bitmap.Config.ARGB_8888)
        val invert = ColorMatrix(floatArrayOf(-1f, 0f, 0f, 0f, 255f, 0f, -1f, 0f, 0f, 255f, 0f, 0f, -1f, 0f, 255f, 0f, 0f, 0f, 1f, 0f))
        Canvas(inverted).drawBitmap(tiny, 0f, 0f, Paint().apply { colorFilter = ColorMatrixColorFilter(invert) })
        tiny.recycle()
        val layer = Bitmap.createScaledBitmap(inverted, w, h, true)
        inverted.recycle()
        // half the picture and half the inverted blur: the details, around grey
        Canvas(layer).drawBitmap(bitmap, 0f, 0f, Paint().apply { alpha = 128 })
        Canvas(bitmap).drawBitmap(layer, 0f, 0f, Paint().apply {
            xfermode = PorterDuffXfermode(PorterDuff.Mode.OVERLAY)
            alpha = 80
        })
        layer.recycle()
    }

    /** The camera's details (when, where, which phone, which way up) onto the tidied picture. */
    fun copyDetails(from: File, to: File) {
        try {
            val a = ExifInterface(from.absolutePath)
            val b = ExifInterface(to.absolutePath)
            TAGS.forEach { t -> a.getAttribute(t)?.let { b.setAttribute(t, it) } }
            b.saveAttributes()
        } catch (_: Exception) {
        }
    }

    // ---------------------------------------------------------------- bursts

    /**
     * How sharp a picture is, from the difference between neighbouring pixels of a small copy (higher is sharper). Used to
     * suggest the best picture of a burst.
     */
    fun sharpness(file: File): Double {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(file.absolutePath, bounds)
        if (bounds.outWidth <= 0) return 0.0
        var sample = 1
        while (bounds.outWidth / (sample * 2) >= 480) sample *= 2
        val bmp = BitmapFactory.decodeFile(file.absolutePath, BitmapFactory.Options().apply { inSampleSize = sample }) ?: return 0.0
        val w = bmp.width
        val h = bmp.height
        val px = IntArray(w * h)
        bmp.getPixels(px, 0, w, 0, 0, w, h)
        bmp.recycle()
        return laplacianVariance(IntArray(w * h) { i -> val c = px[i]; (((c shr 16) and 0xFF) * 299 + ((c shr 8) and 0xFF) * 587 + (c and 0xFF) * 114) / 1000 }, w, h)
    }

    /** The variance of the Laplacian of a grey picture: a blurred picture has little change between pixels, a sharp one a lot. */
    fun laplacianVariance(g: IntArray, w: Int, h: Int): Double {
        if (w < 3 || h < 3) return 0.0
        var sum = 0.0
        var sumSq = 0.0
        var n = 0
        for (y in 1 until h - 1) for (x in 1 until w - 1) {
            val i = y * w + x
            val l = (4 * g[i] - g[i - 1] - g[i + 1] - g[i - w] - g[i + w]).toDouble()
            sum += l
            sumSq += l * l
            n++
        }
        val mean = sum / n
        return sumSq / n - mean * mean
    }

    /** The index of the sharpest score (the first if they tie), or -1 for none. */
    fun bestOf(scores: List<Double>): Int = scores.indices.maxByOrNull { scores[it] * 1_000_000 - it } ?: -1

    /** "IMG_20261206_231500_BURST003.jpg", and the best one "IMG_20261206_231500_BURST003_COVER.jpg" (the name Gallery apps know). */
    fun burstName(stamp: String, index: Int, best: Boolean) = "IMG_${stamp}_BURST" + "%03d".format(index + 1) + (if (best) "_COVER" else "") + ".jpg"

    /** Takes a finished burst: scores each, names the group, and queues them all. */
    fun enqueueBurst(context: Context, files: List<File>, level: Processing, quality: Int, keepOriginal: Boolean, stamp: String) {
        val app = context.applicationContext
        listener?.waiting(waiting.incrementAndGet()) ?: waiting.incrementAndGet()
        queue.execute {
            try {
                val scores = files.map { try { sharpness(it) } catch (_: Throwable) { 0.0 } }
                val best = bestOf(scores)
                files.forEachIndexed { i, f ->
                    val name = burstName(stamp, i, i == best)
                    val saved = try {
                        process(app, Job(f, level, name, quality, keepOriginal))
                    } catch (_: Throwable) {
                        try { store(app, f, name) } catch (_: Throwable) { null }
                    }
                    f.delete()
                    if (saved != null) listener?.saved(saved)
                }
            } finally {
                listener?.waiting(waiting.decrementAndGet())
            }
        }
    }
}
