package org.plentysoftware.camera

/** One choice on the Long exposure chip: how the frames are joined and for how long. */
data class LongChoice(val kind: StackKind, val seconds: Int)

/** The choices and sums behind Long exposure, Astro and Time-lapse. Plain maths, tested in SeqPlanTest. */
object SeqPlan {
    /** Most frames one run keeps (each is a full picture on the phone's storage until the run ends). */
    const val MAX_FRAMES = 60

    val LONG = listOf(
        LongChoice(StackKind.AVERAGE, 4), LongChoice(StackKind.AVERAGE, 8), LongChoice(StackKind.AVERAGE, 15),
        LongChoice(StackKind.LIGHTEN, 8), LongChoice(StackKind.LIGHTEN, 15), LongChoice(StackKind.LIGHTEN, 30),
    )

    /** Astro lengths in minutes; 0 is Auto. */
    val ASTRO = listOf(0, 1, 2, 3, 4)

    /** Time-lapse choices: "auto" (the Settings default), the speed-ups, and "walk" (Hyperlapse, for moving). */
    val LAPSE = listOf("auto", "5", "10", "30", "120", "walk")

    const val AUTO_ASTRO_MINUTES = 2
    const val LAPSE_FPS = 30

    fun astroSeconds(minutes: Int) = (if (minutes <= 0) AUTO_ASTRO_MINUTES else minutes) * 60

    /** How many times faster than real life a time-lapse choice runs. "auto" uses the Settings default ("auto" there is ×10). */
    fun lapseSpeed(choice: String, settingsDefault: String): Int = when (choice) {
        "auto" -> if (settingsDefault == "30") 30 else 10
        "walk" -> 8
        else -> choice.toIntOrNull()?.coerceIn(2, 600) ?: 10
    }

    /** Milliseconds between pictures for this speed: one video frame every 1/30 s means a picture every speed/30 s. Never faster than the camera can keep up with. */
    fun lapseIntervalMs(choice: String, settingsDefault: String): Long {
        val speed = lapseSpeed(choice, settingsDefault)
        val ms = speed * 1000L / LAPSE_FPS
        return if (choice == "walk") 500L else ms.coerceAtLeast(MIN_LAPSE_MS)
    }

    const val MIN_LAPSE_MS = 250L

    /** Where a picture sits in the video, in microseconds: real time divided by the speed-up, so the video is always that many times faster whatever the camera's pace. */
    fun lapsePtsUs(elapsedMs: Long, speed: Int): Long = elapsedMs * 1000L / speed.coerceAtLeast(1)

    /** How long the finished time-lapse video plays, in seconds, after [frames] pictures. */
    fun lapseVideoSeconds(elapsedMs: Long, speed: Int) = elapsedMs / 1000f / speed.coerceAtLeast(1)

    fun <T> next(list: List<T>, current: Int): Int = (current + 1) % list.size

    /** Longest side of the time-lapse video: 1080p. */
    const val LAPSE_LONG_SIDE = 1920

    /** The even width and height for a time-lapse video from a picture of this size. */
    fun lapseSize(w: Int, h: Int): Pair<Int, Int> {
        val scale = minOf(1f, LAPSE_LONG_SIDE / maxOf(w, h).toFloat())
        fun even(v: Float) = (v.toInt() / 2 * 2).coerceAtLeast(2)
        return even(w * scale) to even(h * scale)
    }
}
