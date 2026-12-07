package org.plentysoftware.camera

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.os.Handler
import android.os.Looper
import androidx.exifinterface.media.ExifInterface
import kotlin.math.cos
import kotlin.math.tan
import kotlin.math.atan
import java.io.File
import kotlin.math.abs

/** Something running on the camera screen that the shutter can stop. */
interface Runner {
    fun stop()
}

/** The sums behind a panorama sweep. Plain maths, tested in PanoMathTest. */
object PanoMath {
    /** The most pictures in one panorama. */
    const val MAX_SHOTS = 14

    /** The sweep ends by itself after this many degrees. */
    const val MAX_SWEEP = 300f

    /** How far to turn before the next picture: about half a picture's width, so neighbours overlap by half. */
    fun stepDegrees(fieldOfView: Float): Float = (fieldOfView * 0.5f).coerceIn(8f, 40f)

    /** The shortest turn from one compass bearing to another, in degrees (-180 to 180). */
    fun turn(from: Float, to: Float): Float {
        var d = (to - from) % 360f
        if (d > 180f) d -= 360f
        if (d < -180f) d += 360f
        return d
    }

    /** True when the phone has turned far enough since the last picture. */
    fun due(lastBearing: Float, bearing: Float, step: Float): Boolean = abs(turn(lastBearing, bearing)) >= step

    /** How many rows or columns to cut from each end of a stitched picture so no black edge is left: the ends where less than [minShare] is picture. */
    fun trim(share: FloatArray, minShare: Float = 0.97f): Pair<Int, Int> {
        var a = 0
        var b = share.size
        while (a < b && share[a] < minShare) a++
        while (b > a && share[b - 1] < minShare) b--
        return a to b
    }
}

/**
 * A panorama: pictures are taken by themselves as the phone turns (read from its rotation sensor), then joined by Camera's own stitcher.
 * If the joining fails the pictures are saved as they are, so nothing is lost.
 */
class PanoramaRun(
    private val context: Context,
    private val engine: CameraEngine,
    private val ui: SequenceRun.Ui,
    private val mirror: Boolean,
    private val fieldOfView: Float,
    private val quality: Int,
) : Runner, SensorEventListener {
    private val handler = Handler(Looper.getMainLooper())
    private val sensors = context.getSystemService(Context.SENSOR_SERVICE) as SensorManager
    private val step = PanoMath.stepDegrees(fieldOfView)
    private val fov = fieldOfView
    private val frames = ArrayList<File>()
    private var running = true
    private var taking = false
    private var startBearing = Float.NaN
    private var lastBearing = 0f
    private var swept = 0f
    private val matrix = FloatArray(9)
    private val remapped = FloatArray(9)
    private val angles = FloatArray(3)

    init {
        val sensor = sensors.getDefaultSensor(Sensor.TYPE_ROTATION_VECTOR)
        if (sensor == null) { running = false; handler.post { ui.failed() } }
        else sensors.registerListener(this, sensor, SensorManager.SENSOR_DELAY_GAME)
    }

    override fun onAccuracyChanged(sensor: Sensor?, accuracy: Int) {}

    override fun onSensorChanged(e: SensorEvent) {
        if (!running) return
        SensorManager.getRotationMatrixFromVector(matrix, e.values)
        // the phone held upright, camera facing the view
        SensorManager.remapCoordinateSystem(matrix, SensorManager.AXIS_X, SensorManager.AXIS_Z, remapped)
        SensorManager.getOrientation(remapped, angles)
        val bearing = Math.toDegrees(angles[0].toDouble()).toFloat()
        if (startBearing.isNaN()) { startBearing = bearing; lastBearing = bearing; shoot(bearing); return }
        swept = abs(PanoMath.turn(startBearing, bearing))
        if (!taking && PanoMath.due(lastBearing, bearing, step)) shoot(bearing)
    }

    private fun shoot(bearing: Float) {
        if (taking || frames.size >= PanoMath.MAX_SHOTS) return
        taking = true
        lastBearing = bearing
        val file = File(context.cacheDir, "pano_" + System.nanoTime() + ".jpg")
        engine.takePhoto(file, mirror, null, object : CameraEngine.PhotoResult {
            override fun saved() {
                handler.post {
                    taking = false
                    if (!running) { file.delete(); return@post }
                    frames.add(file)
                    ui.progress(frames.size.toString() + " · " + swept.toInt() + "°")
                    if (frames.size >= PanoMath.MAX_SHOTS || swept >= PanoMath.MAX_SWEEP) stop()
                }
            }
            override fun failed(message: String) { file.delete(); handler.post { taking = false; if (frames.isEmpty()) { running = false; sensors.unregisterListener(this@PanoramaRun); ui.failed() } else stop() } }
        })
    }

    override fun stop() {
        if (!running) return
        running = false
        sensors.unregisterListener(this)
        handler.removeCallbacksAndMessages(null)
        val taken = ArrayList(frames)
        frames.clear()
        if (taken.isEmpty()) { ui.ended(false); return }
        ui.ended(true)
        val app = context.applicationContext
        val q = quality
        val name = Storage.fileName("IMG", "jpg").replace(".jpg", "_PANO.jpg")
        Pictures.enqueueWork {
            val dest = File(app.cacheDir, "panorama_" + System.nanoTime() + ".jpg")
            try {
                if (taken.size >= 2 && Stitching.stitch(taken, dest, q, fov)) Pictures.store(app, dest, name)
                else {
                    // couldn't be joined (or only one picture): keep every picture as it was taken
                    var last: Storage.Saved? = null
                    taken.forEachIndexed { i, f -> last = Pictures.store(app, f, name.replace("_PANO.jpg", "_PANO" + (i + 1) + ".jpg")) }
                    last
                }
            } finally {
                dest.delete()
                taken.forEach { it.delete() }
            }
        }
    }
}

/**
 * Joining pictures into a panorama. Each picture is bent onto a cylinder (using how wide the camera sees), which turns the
 * phone's turning into plain sideways movement; the sideways and up-down movement between neighbours is then found by
 * matching their pixels, and the pictures are blended along the overlap. Plain Kotlin, no outside library.
 */
object Stitching {
    private const val WORK_SIDE = 1200

    /** A picture's pixels (ARGB; 0 is "nothing here"). */
    class Frame(val w: Int, val h: Int, val px: IntArray)

    /** A small brightness-only copy used for matching. */
    class Gray(val w: Int, val h: Int, val v: IntArray)

    fun stitch(files: List<File>, dest: File, quality: Int, fieldOfView: Float): Boolean {
        try {
            val frames = ArrayList<Frame>()
            for (f in files) {
                val bmp = load(f) ?: continue
                if (frames.isNotEmpty() && (bmp.width != frames[0].w || bmp.height != frames[0].h)) { bmp.recycle(); continue }
                frames.add(cylinder(bmp, fieldOfView))
                bmp.recycle()
            }
            if (frames.size < 2) return false
            val w = frames[0].w
            val h = frames[0].h
            val xs = IntArray(frames.size)
            val ys = IntArray(frames.size)
            val right = BooleanArray(frames.size) { true }
            for (i in 1 until frames.size) {
                val (dx, dy) = Align.shift(frames[i - 1], frames[i]) ?: return false
                xs[i] = xs[i - 1] + dx
                ys[i] = ys[i - 1] + dy
                right[i] = dx >= 0
            }
            val minX = xs.min()
            val minY = ys.min()
            val cw = xs.max() - minX + w
            val ch = ys.max() - minY + h
            if (cw.toLong() * ch > 40_000_000L) return false
            val canvas = IntArray(cw * ch)
            for (i in frames.indices) {
                val f = frames[i]
                val ox = xs[i] - minX
                val oy = ys[i] - minY
                val overlap = if (i == 0) 1 else (w - kotlin.math.abs(xs[i] - xs[i - 1])).coerceAtLeast(1)
                for (y in 0 until h) {
                    val row = (oy + y) * cw + ox
                    for (x in 0 until w) {
                        val p = f.px[y * w + x]
                        if ((p ushr 24) == 0) continue
                        val at = row + x
                        val old = canvas[at]
                        canvas[at] = if (old == 0 || i == 0) p else {
                            val edge = if (right[i]) x else w - 1 - x
                            blend(old, p, (edge / overlap.toFloat()).coerceIn(0f, 1f))
                        }
                    }
                }
            }
            val bmp = Bitmap.createBitmap(cw, ch, Bitmap.Config.ARGB_8888)
            bmp.setPixels(canvas, 0, cw, 0, 0, cw, ch)
            val cropped = cropBlack(bmp)
            dest.outputStream().use { cropped.compress(Bitmap.CompressFormat.JPEG, quality.coerceIn(60, 100), it) }
            cropped.recycle()
            return true
        } catch (_: Throwable) {
            return false
        }
    }

    /** [a] mixed with [b]: all of [a] at 0, all of [b] at 1. */
    fun blend(a: Int, b: Int, t: Float): Int {
        fun mix(sa: Int, sb: Int) = (sa + (sb - sa) * t).toInt().coerceIn(0, 255)
        val r = mix((a shr 16) and 0xFF, (b shr 16) and 0xFF)
        val g = mix((a shr 8) and 0xFF, (b shr 8) and 0xFF)
        val bl = mix(a and 0xFF, b and 0xFF)
        return (0xFF shl 24) or (r shl 16) or (g shl 8) or bl
    }

    private fun load(file: File): Bitmap? {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(file.absolutePath, bounds)
        if (bounds.outWidth <= 0) return null
        var sample = 1
        while (maxOf(bounds.outWidth, bounds.outHeight) / (sample * 2) >= WORK_SIDE) sample *= 2
        var bmp = BitmapFactory.decodeFile(file.absolutePath, BitmapFactory.Options().apply { inSampleSize = sample }) ?: return null
        val turn = try { ExifInterface(file.absolutePath).rotationDegrees } catch (_: Throwable) { 0 }
        if (turn != 0) {
            val r = Bitmap.createBitmap(bmp, 0, 0, bmp.width, bmp.height, Matrix().apply { postRotate(turn.toFloat()) }, true)
            if (r !== bmp) bmp.recycle()
            bmp = r
        }
        return bmp
    }

    /** Bends a picture onto a cylinder so that turning the phone becomes sideways movement. [fieldOfView] is across the picture's width, in degrees. */
    fun cylinder(src: Bitmap, fieldOfView: Float): Frame {
        val w = src.width
        val h = src.height
        val px = IntArray(w * h)
        src.getPixels(px, 0, w, 0, 0, w, h)
        val f = (w / 2f) / tan(Math.toRadians(fieldOfView / 2.0)).toFloat()
        val cx = w / 2f
        val cy = h / 2f
        val out = IntArray(w * h)
        for (y in 0 until h) {
            val hh = (y - cy) / f
            for (x in 0 until w) {
                val theta = (x - cx) / f
                val sx = f * tan(theta) + cx
                val sy = f * hh / cos(theta) + cy
                if (sx < 0f || sy < 0f || sx >= w - 1 || sy >= h - 1) continue
                val x0 = sx.toInt()
                val y0 = sy.toInt()
                val fx = sx - x0
                val fy = sy - y0
                val p00 = px[y0 * w + x0]
                val p10 = px[y0 * w + x0 + 1]
                val p01 = px[(y0 + 1) * w + x0]
                val p11 = px[(y0 + 1) * w + x0 + 1]
                fun ch(shift: Int): Int {
                    val top = ((p00 shr shift) and 0xFF) * (1 - fx) + ((p10 shr shift) and 0xFF) * fx
                    val bot = ((p01 shr shift) and 0xFF) * (1 - fx) + ((p11 shr shift) and 0xFF) * fx
                    return (top * (1 - fy) + bot * fy).toInt().coerceIn(0, 255)
                }
                out[y * w + x] = (0xFF shl 24) or (ch(16) shl 16) or (ch(8) shl 8) or ch(0)
            }
        }
        return Frame(w, h, out)
    }

    /** Cuts away the black edges the pictures leave where they didn't reach. */
    private fun cropBlack(src: Bitmap): Bitmap {
        val w = src.width
        val h = src.height
        val px = IntArray(w * h)
        src.getPixels(px, 0, w, 0, 0, w, h)
        val rows = FloatArray(h) { y -> var n = 0; for (x in 0 until w) if ((px[y * w + x] ushr 24) != 0) n++; n / w.toFloat() }
        val cols = FloatArray(w) { x -> var n = 0; for (y in 0 until h) if ((px[y * w + x] ushr 24) != 0) n++; n / h.toFloat() }
        val (y0, y1) = PanoMath.trim(rows)
        val (x0, x1) = PanoMath.trim(cols)
        if (x1 - x0 < w / 4 || y1 - y0 < h / 4) return src
        if (x0 == 0 && y0 == 0 && x1 == w && y1 == h) return src
        val c = Bitmap.createBitmap(src, x0, y0, x1 - x0, y1 - y0)
        if (c !== src) src.recycle()
        return c
    }
}

/** Finding how far one picture sits from the one before it, by matching pixels. Tested in AlignTest. */
object Align {
    /** A brightness copy of [f] shrunk by [k] in each direction. */
    fun gray(f: Stitching.Frame, k: Int): Stitching.Gray {
        val gw = f.w / k
        val gh = f.h / k
        val v = IntArray(gw * gh)
        for (y in 0 until gh) for (x in 0 until gw) {
            var sum = 0
            for (yy in 0 until k) for (xx in 0 until k) {
                val p = f.px[(y * k + yy) * f.w + x * k + xx]
                sum += ((p shr 16) and 0xFF) * 3 + ((p shr 8) and 0xFF) * 6 + (p and 0xFF)
            }
            v[y * gw + x] = sum / (10 * k * k)
        }
        return Stitching.Gray(gw, gh, v)
    }

    /** How different [b] is from [a] when [b]'s left edge sits [dx] across and [dy] down from [a]'s. Large when they barely overlap. */
    fun score(a: Stitching.Gray, b: Stitching.Gray, dx: Int, dy: Int, stride: Int): Double {
        var sum = 0L
        var n = 0
        var y = 0
        while (y < b.h) {
            val ay = y + dy
            if (ay in 0 until a.h) {
                var x = 0
                while (x < b.w) {
                    val ax = x + dx
                    if (ax in 0 until a.w) {
                        val d = a.v[ay * a.w + ax] - b.v[y * b.w + x]
                        sum += (d * d).toLong()
                        n++
                    }
                    x += stride
                }
            }
            y += stride
        }
        val needed = (b.w / stride) * (b.h / stride) / 5
        return if (n < needed.coerceAtLeast(1)) Double.MAX_VALUE else sum.toDouble() / n
    }

    private fun best(a: Stitching.Gray, b: Stitching.Gray, dxs: List<Int>, dys: IntRange, stride: Int): Triple<Int, Int, Double> {
        var bx = 0
        var by = 0
        var bs = Double.MAX_VALUE
        for (dx in dxs) for (dy in dys) {
            val s = score(a, b, dx, dy, stride)
            if (s < bs) { bs = s; bx = dx; by = dy }
        }
        return Triple(bx, by, bs)
    }

    /** Where [b] sits relative to [a] when the two are nearly the same view (a burst), searching only a few pixels each way. Always finds something. */
    fun near(a: Stitching.Frame, b: Stitching.Frame, radius: Int = 6): Pair<Int, Int> {
        val ga = gray(a, 4)
        val gb = gray(b, 4)
        val r = (-radius..radius).toList()
        val coarse = best(ga, gb, r, -radius..radius, 1)
        if (coarse.third == Double.MAX_VALUE) return 0 to 0
        val fa = gray(a, 2)
        val fb = gray(b, 2)
        val cx = coarse.first * 2
        val cy = coarse.second * 2
        val fine = best(fa, fb, (cx - 2..cx + 2).toList(), (cy - 2)..(cy + 2), 1)
        return if (fine.third == Double.MAX_VALUE) 0 to 0 else fine.first * 2 to fine.second * 2
    }

    /** Where [b] sits relative to [a], in their own pixels, or null if no match was found. */
    fun shift(a: Stitching.Frame, b: Stitching.Frame): Pair<Int, Int>? {
        val ga = gray(a, 8)
        val gb = gray(b, 8)
        val minDx = (ga.w * 0.15f).toInt().coerceAtLeast(1)
        val maxDx = (ga.w * 0.9f).toInt()
        val rangeY = (ga.h / 12).coerceAtLeast(2)
        val coarse = best(ga, gb, (-maxDx..-minDx).toList() + (minDx..maxDx).toList(), -rangeY..rangeY, 1)
        if (coarse.third == Double.MAX_VALUE) return null
        val fa = gray(a, 2)
        val fb = gray(b, 2)
        val cx = coarse.first * 4
        val cy = coarse.second * 4
        val fine = best(fa, fb, (cx - 6..cx + 6).toList(), (cy - 6)..(cy + 6), 2)
        if (fine.third == Double.MAX_VALUE) return null
        return fine.first * 2 to fine.second * 2
    }
}
