package org.plentysoftware.camera

import android.content.Context
import android.graphics.ImageFormat
import android.hardware.camera2.CameraCharacteristics
import android.hardware.camera2.CameraManager
import android.hardware.camera2.CameraMetadata
import android.media.MediaCodecList
import android.os.Build
import android.util.Size

/** What a video resolution and frame rate the phone can record. */
data class VideoOption(val name: String, val width: Int, val height: Int)

/**
 * What the phone can do, read once from Android. Camera shows only what's in here: anything the phone can't do is hidden,
 * never greyed out. The reading is of the back and front cameras the phone lets apps use (some makers keep lenses back).
 */
class Capabilities private constructor(
    val lenses: List<Lens>,
    val hasBack: Boolean,
    val hasFront: Boolean,
    val raw: Boolean,
    val manualControls: Boolean,
    val maxPhotoMegapixels: Float,
    val photoSizes: List<Size>,
    val highSpeed: Boolean,
    val videoOptions: List<VideoOption>,
    val h265: Boolean,
    val av1: Boolean,
    val hdr10: Boolean,
    val stabilisation: Boolean,
    val flashUnit: Boolean,
    val maxDigitalZoom: Float,
    val ultraHdr: Boolean = false,
) {
    fun hasLens(kind: LensKind) = lenses.any { it.kind == kind }

    /** True when something the Photos or Videos page would offer is missing on this phone: the ⓘ explains why. */
    val someHidden: Boolean get() = !hasLens(LensKind.TELEPHOTO) || !raw || !highSpeed || !hdr10 || !av1

    companion object {
        @Volatile private var cached: Capabilities? = null

        fun get(context: Context): Capabilities = cached ?: read(context).also { cached = it }

        fun forget() { cached = null }

        private fun read(context: Context): Capabilities {
            val manager = context.getSystemService(Context.CAMERA_SERVICE) as? CameraManager ?: return empty()
            val ids = try { manager.cameraIdList.toList() } catch (_: Exception) { emptyList() }
            val chars = ids.mapNotNull { id -> try { id to manager.getCameraCharacteristics(id) } catch (_: Exception) { null } }
            val back = chars.filter { it.second.get(CameraCharacteristics.LENS_FACING) == CameraMetadata.LENS_FACING_BACK }
            val front = chars.filter { it.second.get(CameraCharacteristics.LENS_FACING) == CameraMetadata.LENS_FACING_FRONT }

            // the main lens first: the back camera that sees the most like a normal lens
            val backLenses = back.map { (id, c) ->
                val mm = equivalentOf(c)
                val diopters = c.get(CameraCharacteristics.LENS_INFO_MINIMUM_FOCUS_DISTANCE) ?: 0f
                val size = c.get(CameraCharacteristics.SENSOR_INFO_PIXEL_ARRAY_SIZE)
                val mp = if (size == null) 0f else size.width * size.height / 1_000_000f
                Triple(id, mm, Lenses.kindOfBack(mm, diopters, mp))
            }
            val mainMm = backLenses.firstOrNull { it.third == LensKind.MAIN }?.second ?: 0f
            val found = ArrayList<Lens>()
            backLenses.forEach { (id, mm, kind) -> found.add(Lens(id, kind, mm, Lenses.zoomFor(kind, mm, mainMm))) }
            front.firstOrNull()?.let { (id, c) -> found.add(Lens(id, LensKind.FRONT, equivalentOf(c), 1f)) }
            // a logical camera that reaches a wider view by zooming out (zoom below 1) is the ultra-wide too
            val logical = back.firstOrNull()?.second
            if (logical != null && Build.VERSION.SDK_INT >= 30 && found.none { it.kind == LensKind.ULTRA_WIDE }) {
                val range = logical.get(CameraCharacteristics.CONTROL_ZOOM_RATIO_RANGE)
                if (range != null && range.lower < 0.95f) found.add(Lens(back.first().first, LensKind.ULTRA_WIDE, 0f, Lenses.roundZoom(range.lower)))
            }

            val main = back.firstOrNull()?.second
            val capsList = main?.get(CameraCharacteristics.REQUEST_AVAILABLE_CAPABILITIES)?.toList() ?: emptyList()
            val raw = capsList.contains(CameraMetadata.REQUEST_AVAILABLE_CAPABILITIES_RAW)
            val manual = capsList.contains(CameraMetadata.REQUEST_AVAILABLE_CAPABILITIES_MANUAL_SENSOR)
            val streams = main?.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP)
            val jpegSizes = streams?.getOutputSizes(ImageFormat.JPEG)?.toList() ?: emptyList()
            val maxMp = jpegSizes.maxOfOrNull { it.width.toLong() * it.height / 1_000_000f } ?: 0f
            val highSpeed = streams?.highSpeedVideoSizes?.isNotEmpty() == true
            val video = videoOptions(streams?.getOutputSizes(android.media.MediaRecorder::class.java)?.toList() ?: emptyList())
            val stab = main?.get(CameraCharacteristics.CONTROL_AVAILABLE_VIDEO_STABILIZATION_MODES)?.any { it != CameraMetadata.CONTROL_VIDEO_STABILIZATION_MODE_OFF } == true ||
                main?.get(CameraCharacteristics.LENS_INFO_AVAILABLE_OPTICAL_STABILIZATION)?.any { it != CameraMetadata.LENS_OPTICAL_STABILIZATION_MODE_OFF } == true
            val flash = main?.get(CameraCharacteristics.FLASH_INFO_AVAILABLE) == true
            val zoom = main?.get(CameraCharacteristics.SCALER_AVAILABLE_MAX_DIGITAL_ZOOM) ?: 1f
            val hdr = Build.VERSION.SDK_INT >= 33 && main?.get(CameraCharacteristics.REQUEST_AVAILABLE_CAPABILITIES)?.contains(CameraMetadata.REQUEST_AVAILABLE_CAPABILITIES_DYNAMIC_RANGE_TEN_BIT) == true

            return Capabilities(
                lenses = found, hasBack = back.isNotEmpty(), hasFront = front.isNotEmpty(), raw = raw, manualControls = manual,
                maxPhotoMegapixels = maxMp, photoSizes = jpegSizes, highSpeed = highSpeed, videoOptions = video,
                h265 = hasEncoder("video/hevc"), av1 = hasEncoder("video/av01"), hdr10 = hdr, stabilisation = stab,
                flashUnit = flash, maxDigitalZoom = zoom,
                ultraHdr = Build.VERSION.SDK_INT >= 34 && (streams?.getOutputSizes(0x1005)?.isNotEmpty() == true),
            )
        }

        private fun empty() = Capabilities(emptyList(), false, false, false, false, 0f, emptyList(), false, emptyList(), false, false, false, false, false, 1f)

        private fun equivalentOf(c: CameraCharacteristics): Float {
            val focal = c.get(CameraCharacteristics.LENS_INFO_AVAILABLE_FOCAL_LENGTHS)?.firstOrNull() ?: 0f
            val sensor = c.get(CameraCharacteristics.SENSOR_INFO_PHYSICAL_SIZE)
            return Lenses.equivalentMm(focal, sensor?.width ?: 0f, sensor?.height ?: 0f)
        }

        /** The video sizes worth offering: 720p, 1080p and 4K, only the ones the camera can really record. */
        fun videoOptions(sizes: List<Size>): List<VideoOption> {
            val wanted = listOf(VideoOption("4k", 3840, 2160), VideoOption("1080p", 1920, 1080), VideoOption("720p", 1280, 720))
            return wanted.filter { w -> sizes.any { it.width == w.width && it.height == w.height } }
        }

        private fun hasEncoder(mime: String): Boolean = try {
            MediaCodecList(MediaCodecList.REGULAR_CODECS).codecInfos.any { info -> info.isEncoder && info.supportedTypes.any { it.equals(mime, true) } }
        } catch (_: Exception) {
            false
        }
    }
}
