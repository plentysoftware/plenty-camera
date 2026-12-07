package org.plentysoftware.camera

import android.annotation.SuppressLint
import android.content.Context
import android.hardware.camera2.CameraAccessException
import android.hardware.camera2.CameraCaptureSession
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraConstrainedHighSpeedCaptureSession
import android.hardware.camera2.CameraDevice
import android.hardware.camera2.CameraManager
import android.hardware.camera2.CaptureRequest
import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import android.media.MediaMuxer
import android.media.MediaRecorder
import android.os.Handler
import android.os.HandlerThread
import android.util.Range
import android.util.Size
import android.view.Surface
import android.view.SurfaceHolder
import android.view.SurfaceView
import java.io.File
import java.nio.ByteBuffer

/**
 * Slow motion: the phone's high-speed recording (120 or 240 pictures a second) through Camera2, which CameraX can't do. It
 * owns the camera while Slow motion is open. The recording is saved slowed down, so it plays at the usual speed of 30
 * pictures a second.
 */
class SlowMotion(
    private val context: Context,
    private val view: SurfaceView,
    private val cameraId: String,
    private val fps: Int,
    private val callback: Callback,
) {
    interface Callback {
        /** The preview is up and a recording can start. */
        fun ready()

        /** It can't be done here. */
        fun failed()
    }

    private val manager = context.getSystemService(Context.CAMERA_SERVICE) as CameraManager
    private val thread = HandlerThread("camera-slow").also { it.start() }
    private val handler = Handler(thread.looper)
    private var device: CameraDevice? = null
    private var session: CameraConstrainedHighSpeedCaptureSession? = null
    private var recorder: MediaRecorder? = null
    private var file: File? = null
    private var closed = false

    val size: Size? = choose(manager, cameraId, fps)
    var recording = false
        private set

    @SuppressLint("MissingPermission")
    fun open() {
        val s = size ?: run { callback.failed(); return }
        val holder = view.holder
        holder.setFixedSize(s.width, s.height)
        if (holder.surface?.isValid == true) openCamera() else holder.addCallback(object : SurfaceHolder.Callback {
            override fun surfaceCreated(h: SurfaceHolder) { h.removeCallback(this); openCamera() }
            override fun surfaceChanged(h: SurfaceHolder, f: Int, w: Int, hh: Int) {}
            override fun surfaceDestroyed(h: SurfaceHolder) {}
        })
    }

    @SuppressLint("MissingPermission")
    private fun openCamera() {
        if (closed) return
        try {
            manager.openCamera(cameraId, object : CameraDevice.StateCallback() {
                override fun onOpened(d: CameraDevice) { if (closed) { d.close(); return }; device = d; startSession() }
                override fun onDisconnected(d: CameraDevice) { d.close(); device = null }
                override fun onError(d: CameraDevice, error: Int) { d.close(); device = null; callback.failed() }
            }, handler)
        } catch (_: Throwable) { callback.failed() }
    }

    private fun startSession() {
        val d = device ?: return
        val s = size ?: return
        try {
            val out = File(context.cacheDir, "slow_" + System.nanoTime() + ".mp4")
            file = out
            val rec = MediaRecorder()
            rec.setVideoSource(MediaRecorder.VideoSource.SURFACE)
            rec.setOutputFormat(MediaRecorder.OutputFormat.MPEG_4)
            rec.setOutputFile(out.absolutePath)
            rec.setVideoEncoder(MediaRecorder.VideoEncoder.H264)
            rec.setVideoSize(s.width, s.height)
            rec.setVideoFrameRate(fps)
            rec.setVideoEncodingBitRate((s.width.toLong() * s.height * 8).coerceIn(8_000_000L, 40_000_000L).toInt())
            rec.setOrientationHint(sensorOrientation())
            rec.prepare()
            recorder = rec
            val targets = listOf(view.holder.surface, rec.surface)
            d.createConstrainedHighSpeedCaptureSession(targets, object : CameraCaptureSession.StateCallback() {
                override fun onConfigured(cs: CameraCaptureSession) {
                    if (closed) return
                    try {
                        val hs = cs as CameraConstrainedHighSpeedCaptureSession
                        session = hs
                        val b = d.createCaptureRequest(CameraDevice.TEMPLATE_RECORD)
                        b.addTarget(view.holder.surface)
                        b.addTarget(rec.surface)
                        b.set(CaptureRequest.CONTROL_AE_TARGET_FPS_RANGE, Range(fps, fps))
                        hs.setRepeatingBurst(hs.createHighSpeedRequestList(b.build()), null, handler)
                        view.post { callback.ready() }
                    } catch (_: Throwable) { view.post { callback.failed() } }
                }
                override fun onConfigureFailed(cs: CameraCaptureSession) { view.post { callback.failed() } }
            }, handler)
        } catch (_: CameraAccessException) { callback.failed() } catch (_: Throwable) { callback.failed() }
    }

    private fun sensorOrientation(): Int =
        try { manager.getCameraCharacteristics(cameraId).get(CameraCharacteristics.SENSOR_ORIENTATION) ?: 90 } catch (_: Throwable) { 90 }

    fun start(): Boolean = try { recorder?.start(); recording = recorder != null; recording } catch (_: Throwable) { false }

    /** Stops filming. Returns the file (still at the high frame rate), or null if nothing was recorded. */
    fun stop(): File? {
        if (!recording) return null
        recording = false
        val out = file
        file = null
        try { recorder?.stop() } catch (_: Throwable) { out?.delete(); closeAll(); return null }
        closeAll()
        return out
    }

    private fun closeAll() {
        try { session?.close() } catch (_: Throwable) {}
        session = null
        try { device?.close() } catch (_: Throwable) {}
        device = null
        try { recorder?.release() } catch (_: Throwable) {}
        recorder = null
    }

    fun close() {
        closed = true
        if (recording) { recording = false; try { recorder?.stop() } catch (_: Throwable) {}; file?.delete() }
        else file?.delete()
        closeAll()
        thread.quitSafely()
    }

    companion object {
        /** The biggest picture (up to 1080p) this camera can film at [fps] pictures a second, or null if it can't. */
        fun choose(manager: CameraManager, id: String, fps: Int): Size? = try {
            val map = manager.getCameraCharacteristics(id).get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP)
            val sizes = map?.highSpeedVideoSizes?.filter { s -> map.getHighSpeedVideoFpsRangesFor(s).any { it.lower == fps && it.upper == fps } } ?: emptyList()
            val fit = sizes.filter { it.width <= 1920 && it.height <= 1080 }.ifEmpty { sizes }
            fit.maxByOrNull { it.width * it.height }
        } catch (_: Throwable) { null }

        /** The fastest of the wanted rates this camera can film at, or 0 if none. */
        fun bestFps(manager: CameraManager, id: String, wanted: Int): Int =
            listOf(wanted, 240, 120).distinct().firstOrNull { choose(manager, id, it) != null } ?: 0

        /**
         * Rewrites a high-speed recording so every picture lasts [factor] times longer: it then plays slowly at the usual
         * speed. Nothing is re-encoded, so there's no loss. Returns false if it couldn't.
         */
        fun slowDown(src: File, dst: File, factor: Int): Boolean {
            val ex = MediaExtractor()
            var muxer: MediaMuxer? = null
            try {
                ex.setDataSource(src.absolutePath)
                var track = -1
                for (i in 0 until ex.trackCount) if (ex.getTrackFormat(i).getString(MediaFormat.KEY_MIME)?.startsWith("video/") == true) { track = i; break }
                if (track < 0) return false
                ex.selectTrack(track)
                val format = ex.getTrackFormat(track)
                muxer = MediaMuxer(dst.absolutePath, MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4)
                if (format.containsKey(MediaFormat.KEY_ROTATION)) muxer.setOrientationHint(format.getInteger(MediaFormat.KEY_ROTATION))
                val out = muxer.addTrack(format)
                muxer.start()
                val buf = ByteBuffer.allocate(2 * 1024 * 1024)
                val info = MediaCodec.BufferInfo()
                while (true) {
                    buf.clear()
                    val n = ex.readSampleData(buf, 0)
                    if (n < 0) break
                    info.set(0, n, ex.sampleTime * factor, if ((ex.sampleFlags and MediaExtractor.SAMPLE_FLAG_SYNC) != 0) MediaCodec.BUFFER_FLAG_KEY_FRAME else 0)
                    muxer.writeSampleData(out, buf, info)
                    ex.advance()
                }
                muxer.stop()
                return true
            } catch (_: Throwable) {
                return false
            } finally {
                try { muxer?.release() } catch (_: Throwable) {}
                ex.release()
            }
        }
    }
}
