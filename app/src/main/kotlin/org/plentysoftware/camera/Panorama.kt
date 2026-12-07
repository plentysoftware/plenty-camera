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
import org.opencv.android.OpenCVLoader
import org.opencv.android.Utils
import org.opencv.core.Mat
import org.opencv.imgproc.Imgproc
import org.opencv.stitching.Stitcher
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
 * A panorama: pictures are taken by themselves as the phone turns (read from its rotation sensor), then joined with OpenCV.
 * If the joining fails the pictures are saved as they are, so nothing is lost.
 */
class PanoramaRun(
    private val context: Context,
    private val engine: CameraEngine,
    private val ui: SequenceRun.Ui,
    private val mirror: Boolean,
    fieldOfView: Float,
    private val quality: Int,
) : Runner, SensorEventListener {
    private val handler = Handler(Looper.getMainLooper())
    private val sensors = context.getSystemService(Context.SENSOR_SERVICE) as SensorManager
    private val step = PanoMath.stepDegrees(fieldOfView)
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
                if (taken.size >= 2 && Stitching.stitch(taken, dest, q)) Pictures.store(app, dest, name)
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

/** Joining pictures into a panorama with OpenCV's stitcher. */
object Stitching {
    private const val WORK_SIDE = 2000

    fun stitch(files: List<File>, dest: File, quality: Int): Boolean {
        if (!OpenCVLoader.initLocal()) return false
        val mats = ArrayList<Mat>()
        val pano = Mat()
        try {
            for (f in files) {
                val bmp = load(f) ?: continue
                val rgba = Mat()
                Utils.bitmapToMat(bmp, rgba)
                bmp.recycle()
                val rgb = Mat()
                Imgproc.cvtColor(rgba, rgb, Imgproc.COLOR_RGBA2RGB)
                rgba.release()
                mats.add(rgb)
            }
            if (mats.size < 2) return false
            val stitcher = Stitcher.create(Stitcher.PANORAMA)
            if (stitcher.stitch(mats, pano) != Stitcher.OK || pano.empty()) return false
            val out = Mat()
            Imgproc.cvtColor(pano, out, Imgproc.COLOR_RGB2RGBA)
            val bmp = Bitmap.createBitmap(out.cols(), out.rows(), Bitmap.Config.ARGB_8888)
            Utils.matToBitmap(out, bmp)
            out.release()
            val cropped = cropBlack(bmp)
            dest.outputStream().use { cropped.compress(Bitmap.CompressFormat.JPEG, quality.coerceIn(60, 100), it) }
            cropped.recycle()
            return true
        } catch (_: Throwable) {
            return false
        } finally {
            mats.forEach { it.release() }
            pano.release()
        }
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

    /** Cuts away the black edges the stitcher leaves where the pictures didn't reach. */
    private fun cropBlack(src: Bitmap): Bitmap {
        val w = src.width
        val h = src.height
        val px = IntArray(w * h)
        src.getPixels(px, 0, w, 0, 0, w, h)
        fun filled(p: Int) = ((p shr 16) and 0xFF) + ((p shr 8) and 0xFF) + (p and 0xFF) > 24
        val rows = FloatArray(h) { y -> var n = 0; for (x in 0 until w) if (filled(px[y * w + x])) n++; n / w.toFloat() }
        val cols = FloatArray(w) { x -> var n = 0; for (y in 0 until h) if (filled(px[y * w + x])) n++; n / h.toFloat() }
        val (y0, y1) = PanoMath.trim(rows)
        val (x0, x1) = PanoMath.trim(cols)
        if (x1 - x0 < w / 4 || y1 - y0 < h / 4) return src
        if (x0 == 0 && y0 == 0 && x1 == w && y1 == h) return src
        val c = Bitmap.createBitmap(src, x0, y0, x1 - x0, y1 - y0)
        if (c !== src) src.recycle()
        return c
    }
}
