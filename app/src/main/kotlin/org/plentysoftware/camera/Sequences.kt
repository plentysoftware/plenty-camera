package org.plentysoftware.camera

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.os.Handler
import android.os.Looper
import androidx.exifinterface.media.ExifInterface
import java.io.File
import java.util.concurrent.Executors

/**
 * A run of pictures taken one after another: Long exposure and Astro (the pictures are stacked into one) and Time-lapse (the
 * pictures become a video). The screen starts it, and stops it when the shutter is pressed again or Camera is left.
 * Whatever has been taken by then is still made into a picture or video, so a run is never lost.
 */
class SequenceRun private constructor(
    private val context: Context,
    private val engine: CameraEngine,
    private val ui: Ui,
    private val mirror: Boolean,
) : Runner {
    interface Ui {
        /** Text for the top of the screen while a run goes on. */
        fun progress(text: String)

        /** The run has ended (done or stopped). */
        fun ended(saving: Boolean)

        fun failed()
    }

    private val handler = Handler(Looper.getMainLooper())
    private val io = Executors.newSingleThreadExecutor { r -> Thread(r, "camera-sequence") }
    private val startedAt = System.currentTimeMillis()
    private var running = true

    val isRunning get() = running

    // ---- stacking (Long exposure and Astro)
    private var stackKind = StackKind.AVERAGE
    private var stackMs = 0L
    private var stackName = ""
    private var quality = 92
    private var gain = 1f
    private val frames = ArrayList<File>()

    // ---- time-lapse
    private var intervalMs = 0L
    private var speed = 10
    private var encoder: TimelapseEncoder? = null
    private var lapseFile: File? = null
    private var lapseName = ""
    private var lapseFrames = 0

    override fun stop() {
        if (!running) return
        running = false
        handler.removeCallbacksAndMessages(null)
        if (stackName.isNotEmpty()) endStack() else endLapse()
    }

    // ---------------------------------------------------------------- stacking

    private fun beginStack(kind: StackKind, seconds: Int, astro: Boolean, jpeg: Int, name: String) {
        stackKind = kind
        stackMs = seconds * 1000L
        quality = jpeg
        stackName = name
        // the night sky is dim: the joined picture is brought up two stops so the stars show
        gain = if (astro) 4f else 1f
        if (astro) {
            // the night sky: each picture a fixed, longer exposure with the focus at infinity (when the phone allows it)
            val limits = engine.exposureLimits()
            if (limits != null) {
                val each = (stackMs * 1_000_000L / SeqPlan.MAX_FRAMES).coerceIn(100_000_000L.coerceAtMost(limits.maxNs), limits.maxNs)
                engine.setManualExposure(each.coerceIn(limits.minNs, limits.maxNs), minOf(limits.maxIso, maxOf(limits.minIso, 1600)), true)
            }
        }
        shootStack()
    }

    private fun shootStack() {
        if (!running) return
        val elapsed = System.currentTimeMillis() - startedAt
        if (elapsed >= stackMs || frames.size >= SeqPlan.MAX_FRAMES) { stop(); return }
        ui.progress(Clock.length(elapsed) + " / " + Clock.length(stackMs) + " · " + frames.size)
        val file = File(context.cacheDir, "seq_" + System.nanoTime() + ".jpg")
        engine.takePhoto(file, mirror, null, object : CameraEngine.PhotoResult {
            override fun saved() { handler.post { if (running) { frames.add(file); shootStack() } else file.delete() } }
            override fun failed(message: String) { file.delete(); handler.post { if (frames.isEmpty()) { running = false; engine.clearManualExposure(); ui.failed() } else stop() } }
        })
    }

    private fun endStack() {
        engine.clearManualExposure()
        val taken = ArrayList(frames)
        frames.clear()
        if (taken.isEmpty()) { ui.ended(false); return }
        ui.ended(true)
        val kind = stackKind
        val name = stackName
        val jpeg = quality
        val g = gain
        val app = context.applicationContext
        Pictures.enqueueWork {
            val dest = File(app.cacheDir, "stack_" + System.nanoTime() + ".jpg")
            try {
                if (Stacking.stack(taken, kind, dest, jpeg, g)) Pictures.store(app, dest, name) else null
            } finally {
                dest.delete()
                taken.forEach { it.delete() }
            }
        }
    }

    // ---------------------------------------------------------------- time-lapse

    private fun beginLapse(interval: Long, speedUp: Int, name: String) {
        intervalMs = interval
        speed = speedUp
        lapseName = name
        shootLapse()
    }

    private fun shootLapse() {
        if (!running) return
        val t0 = System.currentTimeMillis()
        ui.progress("● " + Clock.length(t0 - startedAt) + " · " + lapseFrames + " → " + "%.0f".format(SeqPlan.lapseVideoSeconds(t0 - startedAt, speed)) + " s")
        val file = File(context.cacheDir, "lapse_" + System.nanoTime() + ".jpg")
        engine.takePhoto(file, mirror, null, object : CameraEngine.PhotoResult {
            override fun saved() {
                if (!running) { file.delete(); return }
                try { io.execute {
                    val ok = try { addFrame(file, t0 - startedAt) } catch (_: Throwable) { false }
                    file.delete()
                    handler.post {
                        if (!ok && lapseFrames == 0) { running = false; ui.failed(); return@post }
                        if (running) handler.postDelayed({ shootLapse() }, (intervalMs - (System.currentTimeMillis() - t0)).coerceAtLeast(0))
                    }
                } } catch (_: java.util.concurrent.RejectedExecutionException) { file.delete() }
            }
            override fun failed(message: String) { file.delete(); handler.post { if (lapseFrames == 0) { running = false; ui.failed() } else stop() } }
        })
    }

    /** Decodes one picture the right way up, fits it to the video, and adds it. Runs on the sequence thread. */
    private fun addFrame(file: File, elapsedMs: Long): Boolean {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeFile(file.absolutePath, bounds)
        if (bounds.outWidth <= 0) return false
        var sample = 1
        while (bounds.outWidth / (sample * 2) >= SeqPlan.LAPSE_LONG_SIDE && bounds.outHeight / (sample * 2) >= SeqPlan.LAPSE_LONG_SIDE / 2) sample *= 2
        var bmp = BitmapFactory.decodeFile(file.absolutePath, BitmapFactory.Options().apply { inSampleSize = sample }) ?: return false
        val turn = try { ExifInterface(file.absolutePath).rotationDegrees } catch (_: Throwable) { 0 }
        if (turn != 0) {
            val r = Bitmap.createBitmap(bmp, 0, 0, bmp.width, bmp.height, Matrix().apply { postRotate(turn.toFloat()) }, true)
            if (r !== bmp) bmp.recycle()
            bmp = r
        }
        var enc = encoder
        if (enc == null) {
            val (w, h) = SeqPlan.lapseSize(bmp.width, bmp.height)
            val out = File(context.cacheDir, "lapse_" + System.nanoTime() + ".mp4")
            enc = TimelapseEncoder(out, w, h)
            encoder = enc
            lapseFile = out
        }
        val fitted = if (bmp.width == enc.width && bmp.height == enc.height) bmp else Bitmap.createScaledBitmap(bmp, enc.width, enc.height, true)
        enc.add(fitted, SeqPlan.lapsePtsUs(elapsedMs, speed))
        if (fitted !== bmp) fitted.recycle()
        bmp.recycle()
        lapseFrames++
        return true
    }

    private fun endLapse() {
        val enc = encoder
        val name = lapseName
        val app = context.applicationContext
        if (enc == null) { ui.ended(false); io.shutdown(); return }
        ui.ended(true)
        io.execute {
            val out = lapseFile
            val ok = try { enc.finish() } catch (_: Throwable) { false }
            if (ok && out != null) {
                Pictures.enqueueWork { try { Pictures.store(app, out, name) } finally { out.delete() } }
            } else out?.delete()
            io.shutdown()
        }
    }

    companion object {
        /** Starts a stack run (Long exposure or Astro). */
        fun stack(context: Context, engine: CameraEngine, ui: Ui, mirror: Boolean, kind: StackKind, seconds: Int, astro: Boolean, jpegQuality: Int): SequenceRun =
            SequenceRun(context, engine, ui, mirror).also {
                it.beginStack(kind, seconds, astro, jpegQuality, Storage.fileName("IMG", "jpg").replace(".jpg", if (astro) "_ASTRO.jpg" else "_LONG.jpg"))
            }

        /** Starts a time-lapse run. */
        fun lapse(context: Context, engine: CameraEngine, ui: Ui, mirror: Boolean, intervalMs: Long, speed: Int): SequenceRun =
            SequenceRun(context, engine, ui, mirror).also { it.beginLapse(intervalMs, speed, Storage.fileName("VID", "mp4").replace(".mp4", "_LAPSE.mp4")) }
    }
}
