package org.plentysoftware.camera

import android.graphics.Bitmap
import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaFormat
import android.media.MediaMuxer
import java.io.File

/**
 * Turns a run of pictures into an H.264 video as they arrive, so a long time-lapse never has to keep its pictures. Each
 * picture is shown at the time it's given. Call [add] for each picture on one thread, then [finish].
 */
class TimelapseEncoder(private val out: File, val width: Int, val height: Int, private val fps: Int = SeqPlan.LAPSE_FPS) {
    private val codec: MediaCodec = MediaCodec.createEncoderByType(MediaFormat.MIMETYPE_VIDEO_AVC)
    private val muxer: MediaMuxer
    private var track = -1
    private var muxing = false
    private var frames = 0L
    private val info = MediaCodec.BufferInfo()
    private val pixels = IntArray(width * height)

    init {
        val format = MediaFormat.createVideoFormat(MediaFormat.MIMETYPE_VIDEO_AVC, width, height).apply {
            setInteger(MediaFormat.KEY_COLOR_FORMAT, MediaCodecInfo.CodecCapabilities.COLOR_FormatYUV420Flexible)
            setInteger(MediaFormat.KEY_BIT_RATE, (width.toLong() * height * 6).coerceIn(4_000_000L, 24_000_000L).toInt())
            setInteger(MediaFormat.KEY_FRAME_RATE, fps)
            setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 1)
        }
        codec.configure(format, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
        codec.start()
        muxer = MediaMuxer(out.absolutePath, MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4)
    }

    val frameCount get() = frames

    private var lastPts = -1L

    /** Adds one picture, shown from [ptsUs] microseconds into the video; it must be [width] by [height]. */
    fun add(bitmap: Bitmap, ptsUs: Long) {
        var index = codec.dequeueInputBuffer(10_000)
        var tries = 0
        while (index < 0 && tries++ < 200) { drain(false); index = codec.dequeueInputBuffer(10_000) }
        if (index < 0) throw IllegalStateException("encoder is not taking pictures")
        val image = codec.getInputImage(index) ?: throw IllegalStateException("no input image")
        bitmap.getPixels(pixels, 0, width, 0, 0, width, height)
        fill(image)
        val pts = maxOf(ptsUs, lastPts + 1)
        lastPts = pts
        codec.queueInputBuffer(index, 0, width * height * 3 / 2, pts, 0)
        frames++
        drain(false)
    }

    private fun fill(image: android.media.Image) {
        val yp = image.planes[0]
        val up = image.planes[1]
        val vp = image.planes[2]
        val yb = yp.buffer
        val ub = up.buffer
        val vb = vp.buffer
        for (y in 0 until height) {
            val row = y * width
            for (x in 0 until width) {
                val p = pixels[row + x]
                val r = (p shr 16) and 0xFF
                val g = (p shr 8) and 0xFF
                val b = p and 0xFF
                yb.put(y * yp.rowStride + x * yp.pixelStride, ((66 * r + 129 * g + 25 * b + 128 shr 8) + 16).coerceIn(16, 235).toByte())
                if (y % 2 == 0 && x % 2 == 0) {
                    val u = ((-38 * r - 74 * g + 112 * b + 128 shr 8) + 128).coerceIn(16, 240)
                    val v = ((112 * r - 94 * g - 18 * b + 128 shr 8) + 128).coerceIn(16, 240)
                    ub.put((y / 2) * up.rowStride + (x / 2) * up.pixelStride, u.toByte())
                    vb.put((y / 2) * vp.rowStride + (x / 2) * vp.pixelStride, v.toByte())
                }
            }
        }
    }

    private fun drain(end: Boolean) {
        while (true) {
            val i = codec.dequeueOutputBuffer(info, if (end) 10_000 else 0)
            when {
                i == MediaCodec.INFO_TRY_AGAIN_LATER -> if (!end) return
                i == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED -> { track = muxer.addTrack(codec.outputFormat); muxer.start(); muxing = true }
                i >= 0 -> {
                    val buf = codec.getOutputBuffer(i)
                    if (buf != null && muxing && info.size > 0 && (info.flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG) == 0) {
                        buf.position(info.offset)
                        buf.limit(info.offset + info.size)
                        muxer.writeSampleData(track, buf, info)
                    }
                    codec.releaseOutputBuffer(i, false)
                    if ((info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM) != 0) return
                }
            }
        }
    }

    /** Ends the video and closes the file. Returns false if it holds no pictures. */
    fun finish(): Boolean {
        try {
            if (frames > 0) {
                var index = codec.dequeueInputBuffer(10_000)
                var tries = 0
                while (index < 0 && tries++ < 200) { drain(false); index = codec.dequeueInputBuffer(10_000) }
                if (index >= 0) codec.queueInputBuffer(index, 0, 0, lastPts + 33_000L, MediaCodec.BUFFER_FLAG_END_OF_STREAM)
                drain(true)
            }
        } finally {
            try { codec.stop() } catch (_: Throwable) {}
            codec.release()
            try { if (muxing) muxer.stop() } catch (_: Throwable) {}
            try { muxer.release() } catch (_: Throwable) {}
        }
        return frames > 0 && muxing
    }
}
