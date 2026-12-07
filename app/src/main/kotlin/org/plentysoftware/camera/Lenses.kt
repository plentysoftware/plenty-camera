package org.plentysoftware.camera

import kotlin.math.sqrt

/** The kinds of lens Camera groups the phone's cameras into. */
enum class LensKind { ULTRA_WIDE, MAIN, TELEPHOTO, MACRO, FRONT }

/** One camera the phone lets apps use. */
data class Lens(
    val id: String,
    val kind: LensKind,
    /** The focal length as it would be on a full-frame camera, in mm (0 if the phone doesn't say). */
    val equivalentMm: Float,
    /** What a zoom button should ask for to use this lens: 0.5 for an ultra-wide, 1 for the main, 2 or 5 for a telephoto. */
    val zoom: Float,
)

/** Sorting the phone's cameras into lenses. Plain maths, so it's tested on its own (LensesTest). */
object Lenses {
    private const val FULL_FRAME_DIAGONAL_MM = 43.27f

    /** A focal length in full-frame terms, from the real focal length and the sensor's size. 0 when either is unknown. */
    fun equivalentMm(focalMm: Float, sensorWidthMm: Float, sensorHeightMm: Float): Float {
        if (focalMm <= 0f || sensorWidthMm <= 0f || sensorHeightMm <= 0f) return 0f
        val diagonal = sqrt(sensorWidthMm * sensorWidthMm + sensorHeightMm * sensorHeightMm)
        return focalMm * FULL_FRAME_DIAGONAL_MM / diagonal
    }

    /**
     * Which kind of lens a back camera is. Under 20 mm is an ultra-wide, 20 to 40 the main one, over 40 a telephoto.
     * A close-up camera (focusing within about 10 cm) on a small sensor is a macro lens.
     */
    fun kindOfBack(equivalentMm: Float, closestFocusDiopters: Float, megapixels: Float): LensKind = when {
        closestFocusDiopters >= 10f && megapixels in 0.1f..5.5f -> LensKind.MACRO
        equivalentMm <= 0f -> LensKind.MAIN
        equivalentMm < 20f -> LensKind.ULTRA_WIDE
        equivalentMm <= 40f -> LensKind.MAIN
        else -> LensKind.TELEPHOTO
    }

    /** The zoom a button asks for, to land on this lens: how much longer than the main lens it is. */
    fun zoomFor(kind: LensKind, equivalentMm: Float, mainMm: Float): Float = when (kind) {
        LensKind.ULTRA_WIDE -> if (equivalentMm > 0f && mainMm > 0f) roundZoom(equivalentMm / mainMm) else 0.5f
        LensKind.TELEPHOTO -> if (equivalentMm > 0f && mainMm > 0f) roundZoom(equivalentMm / mainMm) else 2f
        else -> 1f
    }

    /** 0.5, 0.6, 1, 2, 3, 5: zoom buttons read as whole or half steps. */
    fun roundZoom(z: Float): Float = when {
        z < 1f -> (Math.round(z * 10f) / 10f).coerceIn(0.3f, 0.9f)
        z < 2.5f -> Math.round(z * 2f) / 2f
        else -> Math.round(z).toFloat()
    }

    /** How a zoom button reads: ".5", "1×", "2", "2.7×". Only whole and tenth steps. */
    fun label(zoom: Float, selected: Boolean): String {
        val r = Math.round(zoom * 10f) / 10f
        val text = if (r < 1f) "." + Math.round(r * 10f).toString()
        else if (r == r.toInt().toFloat()) r.toInt().toString()
        else r.toString()
        return if (selected) "$text×" else text
    }

    /** The zoom buttons to show: only the lenses the phone really has (ultra-wide, main, telephoto). Never a made-up 2× or 5×. */
    fun buttons(lenses: List<Lens>): List<Float> {
        val out = sortedSetOf<Float>()
        out.add(1f)
        lenses.filter { it.kind == LensKind.ULTRA_WIDE || it.kind == LensKind.TELEPHOTO }.forEach { out.add(it.zoom) }
        return out.toList()
    }

    /** The button for the lens in use at this zoom: the longest lens that is not past it (or the widest, when zoomed out further). */
    fun lensFor(buttons: List<Float>, zoom: Float): Float =
        buttons.filter { it <= zoom + 0.05f }.maxOrNull() ?: (buttons.minOrNull() ?: 1f)
}
