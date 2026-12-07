package org.plentysoftware.camera

import android.os.Build
import android.content.Context
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CaptureRequest
import android.location.Location
import android.util.Range
import android.util.Size
import android.view.OrientationEventListener
import android.view.Surface
import androidx.camera.camera2.interop.Camera2CameraControl
import androidx.camera.camera2.interop.Camera2CameraInfo
import androidx.camera.camera2.interop.CaptureRequestOptions
import androidx.camera.camera2.interop.ExperimentalCamera2Interop
import androidx.camera.core.Camera
import androidx.camera.core.CameraFilter
import androidx.camera.core.CameraInfo
import androidx.camera.core.CameraSelector
import androidx.camera.core.FocusMeteringAction
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageCapture
import androidx.camera.core.ImageCaptureException
import androidx.camera.core.Preview
import androidx.camera.core.UseCaseGroup
import androidx.camera.core.resolutionselector.AspectRatioStrategy
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.extensions.ExtensionMode
import androidx.camera.extensions.ExtensionsManager
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.video.FallbackStrategy
import androidx.camera.video.FileDescriptorOutputOptions
import androidx.camera.video.PendingRecording
import androidx.camera.video.Quality
import androidx.camera.video.QualitySelector
import androidx.camera.video.Recorder
import androidx.camera.video.Recording
import androidx.camera.video.VideoCapture
import androidx.camera.video.VideoRecordEvent
import androidx.camera.view.PreviewView
import androidx.core.content.ContextCompat
import androidx.lifecycle.LifecycleOwner
import java.io.File
import java.util.concurrent.Executor
import java.util.concurrent.Executors

/**
 * Camera's use of CameraX: one place that binds the preview and whatever the open tab needs (a still picture, a video, the
 * scanner's frames), picks the lens, zooms, focuses and takes the picture. The screen only asks.
 */
@OptIn(ExperimentalCamera2Interop::class)
class CameraEngine(private val context: Context, private val owner: LifecycleOwner, private val view: PreviewView) {
    private var provider: ProcessCameraProvider? = null
    var camera: Camera? = null
        private set
    private var capture: ImageCapture? = null
    private var video: VideoCapture<Recorder>? = null
    private var analysis: ImageAnalysis? = null
    private var recording: Recording? = null
    private val worker: Executor = Executors.newSingleThreadExecutor()
    private val main: Executor = ContextCompat.getMainExecutor(context)

    /** Front camera, or the back one. */
    var front = false

    /** The back camera to use (a lens id from [Capabilities]); null: the phone's usual one. */
    var lensId: String? = null

    /** The phone's own Night, Portrait or HDR processing (CameraX Extensions) for the Photo tab; null for a plain photo. */
    var photoExtension: Int? = null

    /** True when the current still camera is saving Ultra HDR pictures (so they must be kept exactly as made). */
    var ultraHdr = false
        private set

    /** True when each picture also comes with a RAW (DNG) file. */
    var rawActive = false
        private set

    /** True when the video is being filmed in HDR (10-bit). */
    var hdrVideo = false
        private set

    private var extensions: ExtensionsManager? = null

    var flash = ImageCapture.FLASH_MODE_AUTO
        private set
    var torch = false
        private set

    /** The wanted zoom as a ratio; applied as soon as the camera is bound, and again after a lens change. */
    var zoom = 1f
        private set

    private val orientation = object : OrientationEventListener(context) {
        override fun onOrientationChanged(degrees: Int) {
            if (degrees == ORIENTATION_UNKNOWN) return
            val rotation = when {
                degrees >= 315 || degrees < 45 -> Surface.ROTATION_0
                degrees < 135 -> Surface.ROTATION_270
                degrees < 225 -> Surface.ROTATION_180
                else -> Surface.ROTATION_90
            }
            capture?.targetRotation = rotation
            video?.targetRotation = rotation
            analysis?.targetRotation = rotation
        }
    }

    val isRecording get() = recording != null

    /** The zoom range of the camera that's open now. */
    fun zoomRange(): Pair<Float, Float> = camera?.cameraInfo?.zoomState?.value?.let { it.minZoomRatio to it.maxZoomRatio } ?: (1f to 1f)

    /** The exposure compensation steps this camera allows (lowest to highest index), or null if it allows none. */
    fun exposureRange(): Pair<Int, Int>? = camera?.cameraInfo?.exposureState?.takeIf { it.isExposureCompensationSupported }?.exposureCompensationRange?.let { it.lower to it.upper }

    /** How much one step is worth, in stops. */
    fun exposureStep(): Float = camera?.cameraInfo?.exposureState?.exposureCompensationStep?.toFloat() ?: 0f

    fun exposureIndex(): Int = camera?.cameraInfo?.exposureState?.exposureCompensationIndex ?: 0

    fun setExposure(index: Int) { camera?.cameraControl?.setExposureCompensationIndex(index) }

    /** What the open camera allows for fixed exposure: the shortest and longest time (nanoseconds) and the lowest and highest ISO. Null when it can't. */
    class ExposureLimits(val minNs: Long, val maxNs: Long, val minIso: Int, val maxIso: Int)

    fun exposureLimits(): ExposureLimits? = try {
        val info = Camera2CameraInfo.from(camera?.cameraInfo ?: return null)
        val t = info.getCameraCharacteristic(CameraCharacteristics.SENSOR_INFO_EXPOSURE_TIME_RANGE)
        val iso = info.getCameraCharacteristic(CameraCharacteristics.SENSOR_INFO_SENSITIVITY_RANGE)
        if (t == null || iso == null) null else ExposureLimits(t.lower, t.upper, iso.lower, iso.upper)
    } catch (_: Throwable) { null }

    /** Fixes the exposure time and ISO (and, for the night sky, the focus at infinity) until [clearManualExposure]. */
    fun setManualExposure(ns: Long, iso: Int, focusInfinity: Boolean) {
        val control = try { Camera2CameraControl.from(camera?.cameraControl ?: return) } catch (_: Throwable) { return }
        val b = CaptureRequestOptions.Builder()
            .setCaptureRequestOption(CaptureRequest.CONTROL_AE_MODE, CaptureRequest.CONTROL_AE_MODE_OFF)
            .setCaptureRequestOption(CaptureRequest.SENSOR_EXPOSURE_TIME, ns)
            .setCaptureRequestOption(CaptureRequest.SENSOR_SENSITIVITY, iso)
        if (focusInfinity) {
            b.setCaptureRequestOption(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_OFF)
            b.setCaptureRequestOption(CaptureRequest.LENS_FOCUS_DISTANCE, 0f)
        }
        try { control.setCaptureRequestOptions(b.build()) } catch (_: Throwable) {}
    }

    fun clearManualExposure() {
        try { Camera2CameraControl.from(camera?.cameraControl ?: return).clearCaptureRequestOptions() } catch (_: Throwable) {}
    }

    /** Puts the hand-set Pro values on the camera (what is null stays automatic). Setting ISO or shutter alone fixes the other at a middle value. */
    fun applyPro(v: ProSettings) {
        val control = try { Camera2CameraControl.from(camera?.cameraControl ?: return) } catch (_: Throwable) { return }
        if (!v.any) { try { control.clearCaptureRequestOptions() } catch (_: Throwable) {}; return }
        val limits = exposureLimits()
        val b = CaptureRequestOptions.Builder()
        if ((v.iso != null || v.shutterNs != null) && limits != null) {
            b.setCaptureRequestOption(CaptureRequest.CONTROL_AE_MODE, CaptureRequest.CONTROL_AE_MODE_OFF)
            b.setCaptureRequestOption(CaptureRequest.SENSOR_SENSITIVITY, (v.iso ?: 400).coerceIn(limits.minIso, limits.maxIso))
            b.setCaptureRequestOption(CaptureRequest.SENSOR_EXPOSURE_TIME, (v.shutterNs ?: 8_000_000L).coerceIn(limits.minNs, limits.maxNs))
        }
        v.focus?.let {
            b.setCaptureRequestOption(CaptureRequest.CONTROL_AF_MODE, CaptureRequest.CONTROL_AF_MODE_OFF)
            b.setCaptureRequestOption(CaptureRequest.LENS_FOCUS_DISTANCE, it)
        }
        v.awb?.let { b.setCaptureRequestOption(CaptureRequest.CONTROL_AWB_MODE, it) }
        try { control.setCaptureRequestOptions(b.build()) } catch (_: Throwable) {}
    }

    /** The white balance presets this camera has. */
    fun whiteBalanceModes(): List<Int> = try {
        Camera2CameraInfo.from(camera?.cameraInfo ?: return emptyList()).getCameraCharacteristic(CameraCharacteristics.CONTROL_AWB_AVAILABLE_MODES)?.toList() ?: emptyList()
    } catch (_: Throwable) { emptyList() }

    /** The closest this lens can focus, in diopters (0 when its focus is fixed). */
    fun closestFocus(): Float = try {
        Camera2CameraInfo.from(camera?.cameraInfo ?: return 0f).getCameraCharacteristic(CameraCharacteristics.LENS_INFO_MINIMUM_FOCUS_DISTANCE) ?: 0f
    } catch (_: Throwable) { 0f }

    /** How wide the open camera sees across a picture held upright, in degrees. 50 when the phone doesn't say. */
    fun fieldOfView(): Float = try {
        val info = Camera2CameraInfo.from(camera?.cameraInfo ?: return 50f)
        val focal = info.getCameraCharacteristic(CameraCharacteristics.LENS_INFO_AVAILABLE_FOCAL_LENGTHS)?.firstOrNull() ?: 0f
        val size = info.getCameraCharacteristic(CameraCharacteristics.SENSOR_INFO_PHYSICAL_SIZE)
        if (focal <= 0f || size == null) 50f
        else Math.toDegrees(2.0 * Math.atan((minOf(size.width, size.height) / (2f * focal)).toDouble())).toFloat()
    } catch (_: Throwable) { 50f }

    /** Lets go of the camera so something else (Slow motion) can use it. */
    fun release() {
        try { recording?.stop() } catch (_: Exception) {}
        recording = null
        provider?.unbindAll()
        camera = null
        capture = null; video = null; analysis = null
    }

    fun hasFlashUnit() = camera?.cameraInfo?.hasFlashUnit() == true

    /** Starts CameraX; [ready] runs when it's up. */
    fun start(ready: () -> Unit) {
        val future = ProcessCameraProvider.getInstance(context)
        future.addListener({
            provider = try { future.get() } catch (_: Exception) { null }
            val p = provider
            if (p == null) return@addListener
            // ask what the phone's own Night, Portrait and HDR can do; if it can't say, there are simply no extra modes
            try {
                val ext = ExtensionsManager.getInstanceAsync(context, p)
                ext.addListener({
                    extensions = try { ext.get() } catch (_: Exception) { null }
                    ready()
                }, main)
            } catch (_: Throwable) {
                extensions = null
                ready()
            }
        }, main)
        orientation.enable()
    }

    fun stop() {
        orientation.disable()
        try { recording?.stop() } catch (_: Exception) {}
        recording = null
        provider?.unbindAll()
        camera = null
    }

    /** Whether the phone's own processing of this kind (an [ExtensionMode]) works with the back camera in use. */
    fun extensionAvailable(mode: Int): Boolean = try {
        !front && extensions?.isExtensionAvailable(baseSelector(), mode) == true
    } catch (_: Throwable) { false }

    private fun selector(withExtension: Boolean = false): CameraSelector {
        val base = baseSelector()
        val ext = photoExtension
        val m = extensions
        if (!withExtension || ext == null || m == null || front) return base
        return try { if (m.isExtensionAvailable(base, ext)) m.getExtensionEnabledCameraSelector(base, ext) else base } catch (_: Throwable) { base }
    }

    private fun baseSelector(): CameraSelector {
        if (front) return CameraSelector.DEFAULT_FRONT_CAMERA
        val id = lensId ?: return CameraSelector.DEFAULT_BACK_CAMERA
        return CameraSelector.Builder()
            .requireLensFacing(CameraSelector.LENS_FACING_BACK)
            .addCameraFilter(CameraFilter { infos: List<CameraInfo> ->
                val wanted = infos.filter { try { Camera2CameraInfo.from(it).cameraId == id } catch (_: Exception) { false } }
                wanted.ifEmpty { infos }
            })
            .build()
    }

    /** What photo size to ask for: the usual 12 megapixels, or the sensor's own. */
    private fun photoResolution(size: String): ResolutionSelector {
        val b = ResolutionSelector.Builder().setAspectRatioStrategy(AspectRatioStrategy.RATIO_4_3_FALLBACK_AUTO_STRATEGY)
        return when (size) {
            "full" -> b.setResolutionStrategy(ResolutionStrategy.HIGHEST_AVAILABLE_STRATEGY)
            else -> b.setResolutionStrategy(ResolutionStrategy(Size(4000, 3000), ResolutionStrategy.FALLBACK_RULE_CLOSEST_LOWER_THEN_HIGHER))
        }.build()
    }

    private fun jpegQuality(level: Int) = when (level) { 1 -> 82; 2 -> 92; else -> 98 }

    private fun qualityOf(res: String) = when (res) { "4k" -> Quality.UHD; "720p" -> Quality.HD; else -> Quality.FHD }

    /**
     * Opens the camera for [tab]: the preview, and a still picture, a video, or the scanner's frames. A phone that can't
     * do a picture and a video together just gets the video (so "take a photo while recording" isn't offered there).
     */
    fun bind(tab: Tab, prefs: CameraPrefs, analyser: ImageAnalysis.Analyzer?, done: (Boolean) -> Unit = {}) {
        val p = provider ?: return done(false)
        try { recording?.stop() } catch (_: Exception) {}
        recording = null
        p.unbindAll()
        capture = null; video = null; analysis = null
        val rotation = view.display?.rotation ?: Surface.ROTATION_0
        val pv = Preview.Builder().setTargetRotation(rotation).build().also { it.setSurfaceProvider(view.surfaceProvider) }

        fun group(vararg extra: androidx.camera.core.UseCase): UseCaseGroup {
            val g = UseCaseGroup.Builder().addUseCase(pv)
            extra.forEach { g.addUseCase(it) }
            view.viewPort?.let { g.setViewPort(it) }
            return g.build()
        }

        fun still(withExtension: Boolean = false): ImageCapture {
            val b = ImageCapture.Builder()
                .setCaptureMode(ImageCapture.CAPTURE_MODE_MAXIMIZE_QUALITY)
                .setFlashMode(flash)
                .setJpegQuality(jpegQuality(prefs.photoQuality))
                .setResolutionSelector(photoResolution(prefs.photoSize))
                .setTargetRotation(rotation)
            ultraHdr = false
            if (prefs.photoFormat == "ultrahdr" && Build.VERSION.SDK_INT >= 34 && !(withExtension && photoExtension != null)) {
                try {
                    val formats = ImageCapture.getImageCaptureCapabilities(p.getCameraInfo(selector())).supportedOutputFormats
                    if (formats.contains(ImageCapture.OUTPUT_FORMAT_JPEG_ULTRA_HDR)) { b.setOutputFormat(ImageCapture.OUTPUT_FORMAT_JPEG_ULTRA_HDR); ultraHdr = true }
                } catch (_: Exception) {}
            }
            rawActive = false
            if (prefs.alsoRaw && !ultraHdr && Build.VERSION.SDK_INT >= 26 && !(withExtension && photoExtension != null)) {
                try {
                    val formats = ImageCapture.getImageCaptureCapabilities(p.getCameraInfo(selector())).supportedOutputFormats
                    if (formats.contains(ImageCapture.OUTPUT_FORMAT_RAW_JPEG)) { b.setOutputFormat(ImageCapture.OUTPUT_FORMAT_RAW_JPEG); rawActive = true }
                } catch (_: Exception) {}
            }
            return b.build()
        }

        try {
            when (tab) {
                Tab.VIDEO -> {
                    val q = qualityOf(prefs.videoResolution)
                    val recorder = Recorder.Builder().setQualitySelector(QualitySelector.from(q, FallbackStrategy.lowerQualityOrHigherThan(q))).build()
                    fun film(hdr: Boolean): VideoCapture<Recorder> {
                        val vb = VideoCapture.Builder(recorder).setTargetFrameRate(Range(prefs.videoFps, prefs.videoFps)).setTargetRotation(rotation)
                        if (hdr) vb.setDynamicRange(androidx.camera.core.DynamicRange.HLG_10_BIT)
                        return vb.build()
                    }
                    hdrVideo = false
                    var wantHdr = prefs.hdrVideo && Build.VERSION.SDK_INT >= 33
                    var v = film(wantHdr)
                    val s = still()
                    camera = try {
                        capture = s; video = v
                        hdrVideo = wantHdr
                        p.bindToLifecycle(owner, selector(), group(v, s))
                    } catch (_: Exception) {
                        // not every phone can take a photo while it films (or film in HDR): fall back a step at a time
                        capture = null
                        p.unbindAll()
                        try {
                            hdrVideo = wantHdr
                            p.bindToLifecycle(owner, selector(), group(v))
                        } catch (e: Exception) {
                            if (!wantHdr) throw e
                            wantHdr = false; hdrVideo = false
                            p.unbindAll()
                            v = film(false)
                            p.bindToLifecycle(owner, selector(), group(v))
                        }
                    }
                    video = v
                }
                Tab.SCAN -> {
                    val a = ImageAnalysis.Builder().setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST).setTargetRotation(rotation)
                        .setOutputImageFormat(ImageAnalysis.OUTPUT_IMAGE_FORMAT_YUV_420_888).build()
                    if (analyser != null) a.setAnalyzer(worker, analyser)
                    val s = still()
                    camera = try {
                        capture = s; analysis = a
                        p.bindToLifecycle(owner, selector(), group(a, s))
                    } catch (_: Exception) {
                        capture = null
                        p.unbindAll()
                        p.bindToLifecycle(owner, selector(), group(a))
                    }
                    analysis = a
                }
                else -> {
                    val s = still(withExtension = tab == Tab.PHOTO)
                    capture = s
                    camera = try {
                        p.bindToLifecycle(owner, selector(withExtension = tab == Tab.PHOTO), group(s))
                    } catch (e: Exception) {
                        // the phone's own mode wouldn't open: fall back to a plain photo rather than a dead screen
                        if (photoExtension == null) throw e
                        photoExtension = null
                        p.unbindAll()
                        p.bindToLifecycle(owner, selector(), group(s))
                    }
                }
            }
            applyZoom()
            camera?.cameraControl?.enableTorch(torch)
            done(true)
        } catch (_: Exception) {
            camera = null
            done(false)
        }
    }

    fun setFlash(mode: Int) {
        flash = mode
        capture?.flashMode = mode
    }

    /** The screen's own light for a selfie in the dark, when the front camera has no flash. */
    fun setScreenFlash(flashHandler: androidx.camera.core.ImageCapture.ScreenFlash?) {
        capture?.screenFlash = flashHandler
    }

    fun setTorch(on: Boolean) {
        torch = on
        camera?.cameraControl?.enableTorch(on)
    }

    fun setZoom(ratio: Float) {
        zoom = ratio
        applyZoom()
    }

    private fun applyZoom() {
        val (lo, hi) = zoomRange()
        camera?.cameraControl?.setZoomRatio(zoom.coerceIn(lo, hi))
    }

    /** Focus and measure the light at a point on the picture (a tap). */
    fun focus(x: Float, y: Float) {
        val c = camera ?: return
        val point = view.meteringPointFactory.createPoint(x, y)
        c.cameraControl.startFocusAndMetering(
            FocusMeteringAction.Builder(point, FocusMeteringAction.FLAG_AF or FocusMeteringAction.FLAG_AE)
                .setAutoCancelDuration(4, java.util.concurrent.TimeUnit.SECONDS).build()
        )
    }

    /** How a finished picture went. */
    interface PhotoResult {
        fun saved()
        fun failed(message: String)
    }

    /**
     * Takes one still picture into [file] (a plain JPEG in Camera's cache folder; the caller moves or processes it). [mirror]
     * flips a front-camera picture the way the screen showed it. [where] is added only if location is on and known.
     */
    fun takePhoto(file: File, mirror: Boolean, where: Location?, result: PhotoResult, rawFile: File? = null) {
        val c = capture ?: return result.failed("no camera")
        val meta = ImageCapture.Metadata().apply {
            isReversedHorizontal = front && mirror
            if (where != null) location = where
        }
        val options = ImageCapture.OutputFileOptions.Builder(file).setMetadata(meta).build()
        if (!rawActive) {
            c.takePicture(options, worker, object : ImageCapture.OnImageSavedCallback {
                override fun onImageSaved(output: ImageCapture.OutputFileResults) = result.saved()
                override fun onError(e: ImageCaptureException) = result.failed(e.message ?: "")
            })
            return
        }
        // RAW and JPEG together: the camera reports each file as it is saved, so it's done when both have been
        val raw = rawFile ?: File(context.cacheDir, "dropraw_" + System.nanoTime() + ".dng")
        val rawOptions = ImageCapture.OutputFileOptions.Builder(raw).build()
        var saved = 0
        var failed = false
        c.takePicture(rawOptions, options, worker, object : ImageCapture.OnImageSavedCallback {
            override fun onImageSaved(output: ImageCapture.OutputFileResults) {
                synchronized(this) { saved++; if (saved < 2 || failed) return }
                if (rawFile == null) raw.delete()
                result.saved()
            }
            override fun onError(e: ImageCaptureException) {
                synchronized(this) { if (failed) return; failed = true }
                if (rawFile == null) raw.delete()
                result.failed(e.message ?: "")
            }
        })
    }

    /** True when a still can be taken here (the Photo tab, and Video where the phone can film and take photos together). */
    fun canTakePhoto() = capture != null

    /** Starts filming into [writer]. [event] hears about the recording (its length, and when it has finished). */
    fun startVideo(writer: Storage.Writer, audio: Boolean, event: (VideoRecordEvent) -> Unit): Boolean {
        val v = video ?: return false
        if (recording != null) return false
        return try {
            val fd = context.contentResolver.openFileDescriptor(writer.uri, "rw") ?: return false
            val options = FileDescriptorOutputOptions.Builder(fd).build()
            var pending: PendingRecording = v.output.prepareRecording(context, options)
            if (audio) pending = pending.withAudioEnabled()
            recording = pending.start(main) { e ->
                if (e is VideoRecordEvent.Finalize) {
                    try { fd.close() } catch (_: Exception) {}
                    recording = null
                }
                event(e)
            }
            true
        } catch (_: Exception) {
            recording = null
            false
        }
    }

    fun pauseVideo() { recording?.pause() }
    fun resumeVideo() { recording?.resume() }
    fun stopVideo() { recording?.stop() }
}
