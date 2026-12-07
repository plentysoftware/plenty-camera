package org.plentysoftware.camera

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.BitmapRegionDecoder
import android.graphics.Rect
import android.os.Handler
import android.os.Looper
import java.io.File
import kotlin.math.abs
import kotlin.math.roundToInt

/**
 * Medium and Heavy processing: a quick burst of the same view is lined up on its sharpest picture and joined, so noise
 * (the grain in the dark) averages away and blown-out or dark patches in one picture are filled from the others. A spot that
 * moved between pictures (a person, leaves) is taken from the sharpest picture alone, so there are no ghosts.
 * It works a strip at a time, so a 12 MP merge needs little memory.
 */
object Merge {
    private const val SMALL_SIDE = 600
    private const val STRIP_ROWS = 256

    /** How many pictures each level takes. */
    fun framesFor(level: Processing) = if (level == Processing.HEAVY) 8 else 4

    /** How different a spot may be from the sharpest picture and still count as the same thing (0 to 255). Heavy allows more, as it has more pictures to spare. */
    fun toleranceFor(level: Processing) = if (level == Processing.HEAVY) 40 else 28

    /** Adds one picture's pixels into the totals for a strip, at the places they agree with the reference. */
    fun accumulate(sum: IntArray, count: IntArray, ref: IntArray, other: Int, at: Int, tolerance: Int) {
        val r = ref[at]
        if (abs(luma(r) - luma(other)) > tolerance) return
        val o = at * 3
        sum[o] += (other shr 16) and 0xFF
        sum[o + 1] += (other shr 8) and 0xFF
        sum[o + 2] += other and 0xFF
        count[at]++
    }

    fun luma(p: Int) = (((p shr 16) and 0xFF) * 3 + ((p shr 8) and 0xFF) * 6 + (p and 0xFF)) / 10

    private fun bounds(f: File): Pair<Int, Int> {
        val o = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(f.absolutePath, o)
        return o.outWidth to o.outHeight
    }

    private fun small(f: File, w: Int): Stitching.Frame? {
        var sample = 1
        while (w / (sample * 2) >= SMALL_SIDE) sample *= 2
        val b = BitmapFactory.decodeFile(f.absolutePath, BitmapFactory.Options().apply { inSampleSize = sample }) ?: return null
        val px = IntArray(b.width * b.height)
        b.getPixels(px, 0, b.width, 0, 0, b.width, b.height)
        val fr = Stitching.Frame(b.width, b.height, px)
        b.recycle()
        return fr
    }

    /** Merges [files] (the same view, the same size) into [dest]. Returns false if there weren't two usable pictures. */
    fun merge(files: List<File>, dest: File, quality: Int, tolerance: Int): Boolean {
        if (files.size < 2) return false
        val scores = files.map { try { Pictures.sharpness(it) } catch (_: Throwable) { 0.0 } }
        val refIndex = Pictures.bestOf(scores)
        val ref = files[refIndex]
        val (w, h) = bounds(ref)
        if (w <= 0 || h <= 0) return false
        val refSmall = small(ref, w) ?: return false
        val scale = w.toFloat() / refSmall.w
        class Other(val decoder: BitmapRegionDecoder, val dx: Int, val dy: Int)
        val others = ArrayList<Other>()
        var refDecoder: BitmapRegionDecoder? = null
        var result: Bitmap? = null
        try {
            for ((i, f) in files.withIndex()) {
                if (i == refIndex || bounds(f) != (w to h)) continue
                val s = small(f, w) ?: continue
                val (sx, sy) = Align.near(refSmall, s)
                others.add(Other(BitmapRegionDecoder.newInstance(f.absolutePath, false), (sx * scale).roundToInt(), (sy * scale).roundToInt()))
            }
            if (others.isEmpty()) return false
            refDecoder = BitmapRegionDecoder.newInstance(ref.absolutePath, false)
            result = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
            var y = 0
            while (y < h) {
                val rows = minOf(STRIP_ROWS, h - y)
                val refPx = IntArray(w * rows)
                val rb = refDecoder.decodeRegion(Rect(0, y, w, y + rows), BitmapFactory.Options().apply { inPreferredConfig = Bitmap.Config.ARGB_8888 }) ?: return false
                rb.getPixels(refPx, 0, w, 0, 0, w, rows)
                rb.recycle()
                val sum = IntArray(w * rows * 3)
                val count = IntArray(w * rows)
                for (i in refPx.indices) {
                    val p = refPx[i]
                    sum[i * 3] = (p shr 16) and 0xFF
                    sum[i * 3 + 1] = (p shr 8) and 0xFF
                    sum[i * 3 + 2] = p and 0xFF
                    count[i] = 1
                }
                for (o in others) {
                    // ref(x, y) matches the other picture at (x - dx, y - dy)
                    val left = maxOf(0, -o.dx)
                    val right = minOf(w, w - o.dx)
                    val top = maxOf(0, y - o.dy)
                    val bottom = minOf(h, y + rows - o.dy)
                    if (right <= left || bottom <= top) continue
                    val ob = o.decoder.decodeRegion(Rect(left, top, right, bottom), BitmapFactory.Options().apply { inPreferredConfig = Bitmap.Config.ARGB_8888 }) ?: continue
                    val ow = ob.width
                    val oh = ob.height
                    val opx = IntArray(ow * oh)
                    ob.getPixels(opx, 0, ow, 0, 0, ow, oh)
                    ob.recycle()
                    for (yy in 0 until oh) {
                        val ry = top + yy + o.dy - y
                        if (ry < 0 || ry >= rows) continue
                        for (xx in 0 until ow) {
                            val rx = left + xx + o.dx
                            if (rx < 0 || rx >= w) continue
                            accumulate(sum, count, refPx, opx[yy * ow + xx], ry * w + rx, tolerance)
                        }
                    }
                }
                for (i in refPx.indices) {
                    val n = count[i]
                    refPx[i] = (0xFF shl 24) or (((sum[i * 3] + n / 2) / n) shl 16) or (((sum[i * 3 + 1] + n / 2) / n) shl 8) or ((sum[i * 3 + 2] + n / 2) / n)
                }
                result.setPixels(refPx, 0, w, 0, y, w, rows)
                y += rows
            }
            dest.outputStream().use { result.compress(Bitmap.CompressFormat.JPEG, quality.coerceIn(60, 100), it) }
        } finally {
            result?.recycle()
            refDecoder?.recycle()
            others.forEach { try { it.decoder.recycle() } catch (_: Throwable) {} }
        }
        try { Pictures.copyDetails(ref, dest) } catch (_: Throwable) {}
        return true
    }
}

/**
 * A Medium or Heavy shot: takes the burst, one picture straight after another, then merges it in the background. Pressing the
 * shutter again ends the burst early with what's been taken; if only one picture was taken it is saved as a Light picture.
 */
class MergeRun(
    private val context: Context,
    private val engine: CameraEngine,
    private val ui: SequenceRun.Ui,
    private val mirror: Boolean,
    private val level: Processing,
    private val quality: Int,
    private val name: String,
    private val keepOriginal: Boolean,
) : Runner {
    private val handler = Handler(Looper.getMainLooper())
    private val frames = ArrayList<File>()
    private val wanted = Merge.framesFor(level)
    private var running = true

    init { shoot() }

    private fun shoot() {
        if (!running) return
        if (frames.size >= wanted) { stop(); return }
        ui.progress((frames.size + 1).toString() + " / " + wanted)
        val file = File(context.cacheDir, "merge_" + System.nanoTime() + ".jpg")
        engine.takePhoto(file, mirror, null, object : CameraEngine.PhotoResult {
            override fun saved() { handler.post { if (running) { frames.add(file); shoot() } else frames.add(file).also { file.delete() } } }
            override fun failed(message: String) { file.delete(); handler.post { if (frames.isEmpty()) { running = false; ui.failed() } else stop() } }
        })
    }

    override fun stop() {
        if (!running) return
        running = false
        handler.removeCallbacksAndMessages(null)
        val taken = ArrayList(frames)
        frames.clear()
        if (taken.isEmpty()) { ui.ended(false); return }
        ui.ended(false)
        val app = context.applicationContext
        val q = quality
        val lvl = level
        val n = name
        val keep = keepOriginal
        if (taken.size == 1) {
            Pictures.enqueue(app, Pictures.Job(taken[0], Processing.LIGHT, n, q, keep))
            return
        }
        Pictures.enqueueWork {
            val merged = File(app.cacheDir, "merged_" + System.nanoTime() + ".jpg")
            var tidy: File? = null
            try {
                if (Merge.merge(taken, merged, q, Merge.toleranceFor(lvl))) {
                    tidy = Pictures.tidy(app, merged, q)
                    Pictures.finalise(app, tidy ?: merged, n, q)
                } else {
                    // couldn't be merged: keep the first picture as a Light one
                    val one = taken[0]
                    val t = Pictures.tidy(app, one, q)
                    try { Pictures.finalise(app, t ?: one, n, q) } finally { t?.delete() }
                }
            } finally {
                merged.delete()
                tidy?.delete()
                taken.forEach { it.delete() }
            }
        }
    }
}
