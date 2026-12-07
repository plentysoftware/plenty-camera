package org.plentysoftware.camera

import android.app.Activity
import android.graphics.Color
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.SeekBar
import android.widget.TextView
import org.fossify.commons.extensions.getTextSize
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import kotlin.math.roundToInt

/** What the Pro tab has set by hand. A null is "automatic". */
class ProSettings(var iso: Int? = null, var shutterNs: Long? = null, var focus: Float? = null, var awb: Int? = null) {
    val any get() = iso != null || shutterNs != null || focus != null || awb != null
}

/** The steps and words behind the Pro sliders. Plain maths, tested in ProValuesTest. */
object ProValues {
    private val SHUTTERS = listOf(
        125_000L, 250_000L, 500_000L, 1_000_000L, 2_000_000L, 4_000_000L, 8_000_000L, 16_666_667L, 33_333_333L, 66_666_667L, 125_000_000L,
        250_000_000L, 500_000_000L, 1_000_000_000L, 2_000_000_000L, 4_000_000_000L, 8_000_000_000L, 15_000_000_000L, 30_000_000_000L,
    )
    private val ISOS = listOf(50, 64, 100, 125, 160, 200, 250, 320, 400, 500, 640, 800, 1000, 1250, 1600, 2000, 2500, 3200, 4000, 5000, 6400, 8000, 10000, 12800)

    /** The usual shutter times this camera can do. */
    fun shutterSteps(minNs: Long, maxNs: Long): List<Long> = SHUTTERS.filter { it in minNs..maxNs }.ifEmpty { listOf(minNs.coerceAtMost(maxNs)) }

    fun isoSteps(min: Int, max: Int): List<Int> = ISOS.filter { it in min..max }.ifEmpty { listOf(min) }

    /** "1/125" for a fast shutter, 0.5" and 4" for a slow one. */
    fun shutterLabel(ns: Long): String {
        if (ns >= 1_000_000_000L) {
            val s = ns / 1e9
            return (if (s == s.toLong().toDouble()) s.toLong().toString() else "%.1f".format(s)) + "\""
        }
        val d = (1e9 / ns).roundToInt()
        return if (d <= 1) "1\"" else "1/$d"
    }

    /** Where a position on a slider (0 to 100) lands on a list: the nearest step. */
    fun indexAt(progress: Int, size: Int): Int = ((progress / 100f) * (size - 1)).roundToInt().coerceIn(0, (size - 1).coerceAtLeast(0))

    fun progressFor(index: Int, size: Int): Int = if (size <= 1) 0 else (index * 100f / (size - 1)).roundToInt()

    /** Focus by hand: 0 is far away (infinity), the top is the closest this lens can focus. In diopters, one over the distance in metres. */
    fun focusDiopters(progress: Int, closest: Float): Float = closest * progress / 100f

    /** "12 cm" or "Far". */
    fun focusLabel(diopters: Float): String = if (diopters < 0.3f) "∞" else {
        val cm = 100f / diopters
        if (cm >= 100f) "%.1f m".format(cm / 100f) else "%d cm".format(cm.roundToInt())
    }
}

/**
 * The Pro tab: the camera with your hands on it. Brightness (exposure), ISO, shutter speed, focus and white balance, for a
 * photo or a video. Each starts on Auto and you take over only what you tap. It only shows on phones that allow manual control.
 */
class ProControls(private val a: Activity, private val stage: FrameLayout, private val prefs: CameraPrefs, private val changed: () -> Unit) {
    var video = false
        private set

    private enum class Which { EV, ISO, SHUTTER, FOCUS, WB }

    private var engine: CameraEngine? = null
    private val dp = { v: Int -> PlentyUi.dp(a, v) }
    private val panel = LinearLayout(a)
    private val chips = LinearLayout(a)
    private val detail = LinearLayout(a)
    private val title = TextView(a)
    private val bar = SeekBar(a)
    private val autoButton = TextView(a)
    private val chipViews = HashMap<Which, TextView>()
    private var open = Which.EV
    private var steps = 0f

    private val values = ProSettings()
    private var isoList: List<Int> = emptyList()
    private var shutterList: List<Long> = emptyList()
    private var awbList: List<Int> = emptyList()
    private var closest = 0f

    init {
        val size = a.getTextSize()
        panel.orientation = LinearLayout.VERTICAL
        panel.setPadding(dp(12), dp(6), dp(12), dp(8))
        panel.background = PlentyUi.rounded(a, Color.argb(170, 0, 0, 0), 20)
        panel.visibility = View.GONE
        chips.orientation = LinearLayout.HORIZONTAL
        panel.addView(chips, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        Which.values().forEach { w ->
            val t = TextView(a).apply {
                gravity = Gravity.CENTER
                minHeight = dp(48)
                setPadding(dp(4), 0, dp(4), 0)
                setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size * 0.8f)
                isClickable = true
                setOnClickListener { open = w; refresh() }
            }
            chipViews[w] = t
            chips.addView(t, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        }
        detail.orientation = LinearLayout.HORIZONTAL
        detail.gravity = Gravity.CENTER_VERTICAL
        title.setTextColor(Color.WHITE)
        title.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size * 0.85f)
        title.minWidth = dp(72)
        detail.addView(title)
        bar.max = 100
        bar.progressTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(a))
        bar.thumbTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(a))
        detail.addView(bar, LinearLayout.LayoutParams(0, dp(48), 1f))
        autoButton.text = a.getString(R.string.cam_option_auto)
        autoButton.gravity = Gravity.CENTER
        autoButton.minHeight = dp(48)
        autoButton.minWidth = dp(56)
        autoButton.setTextColor(PlentyTheme.buttonColor(a))
        autoButton.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size * 0.85f)
        autoButton.isClickable = true
        autoButton.setOnClickListener { setAuto(open) }
        detail.addView(autoButton)
        panel.addView(detail, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        bar.setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
            override fun onProgressChanged(s: SeekBar, value: Int, fromUser: Boolean) { if (fromUser) moved(value) }
            override fun onStartTrackingTouch(s: SeekBar) {}
            override fun onStopTrackingTouch(s: SeekBar) {}
        })
        stage.addView(panel, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP).apply { setMargins(dp(12), dp(48), dp(12), 0) })
    }

    fun setVideo(v: Boolean) { video = v }

    fun visible(on: Boolean) { panel.visibility = if (on) View.VISIBLE else View.GONE }

    /** Called each time the camera is (re)opened for this tab: reads what this camera allows and puts back what was set. */
    fun attach(e: CameraEngine) {
        engine = e
        val ev = e.exposureRange()
        steps = e.exposureStep()
        val limits = e.exposureLimits()
        isoList = if (limits != null) ProValues.isoSteps(limits.minIso, limits.maxIso) else emptyList()
        shutterList = if (limits != null) ProValues.shutterSteps(limits.minNs, limits.maxNs) else emptyList()
        awbList = e.whiteBalanceModes()
        closest = e.closestFocus()
        if ((ev == null || ev.first == ev.second) && limits == null) { panel.visibility = View.GONE; return }
        e.applyPro(values)
        refresh()
    }

    private fun available(w: Which) = when (w) {
        Which.EV -> engine?.exposureRange()?.let { it.first != it.second } == true
        Which.ISO -> isoList.size > 1
        Which.SHUTTER -> shutterList.size > 1
        Which.FOCUS -> closest > 0f
        Which.WB -> awbList.size > 1
    }

    private fun name(w: Which) = a.getString(when (w) { Which.EV -> R.string.cam_pro_ev; Which.ISO -> R.string.cam_pro_iso; Which.SHUTTER -> R.string.cam_pro_shutter; Which.FOCUS -> R.string.cam_pro_focus; Which.WB -> R.string.cam_pro_wb })

    private fun valueText(w: Which): String = when (w) {
        Which.EV -> { val ev = (engine?.exposureIndex() ?: 0) * steps; (if (ev > 0) "+" else "") + ((ev * 10).roundToInt() / 10f).toString() }
        Which.ISO -> values.iso?.toString() ?: a.getString(R.string.cam_option_auto)
        Which.SHUTTER -> values.shutterNs?.let { ProValues.shutterLabel(it) } ?: a.getString(R.string.cam_option_auto)
        Which.FOCUS -> values.focus?.let { ProValues.focusLabel(it) } ?: a.getString(R.string.cam_option_auto)
        Which.WB -> values.awb?.let { wbName(it) } ?: a.getString(R.string.cam_option_auto)
    }

    private fun wbName(mode: Int) = a.getString(when (mode) {
        5 -> R.string.cam_wb_daylight; 6 -> R.string.cam_wb_cloudy; 8 -> R.string.cam_wb_shade
        3, 4 -> R.string.cam_wb_fluorescent; 2 -> R.string.cam_wb_tungsten; else -> R.string.cam_option_auto
    })

    /** The white balance choices, in the order shown. */
    private fun wbChoices(): List<Int> = listOf(1, 5, 6, 8, 3, 2).filter { it in awbList || (it == 3 && 4 in awbList) }

    private fun refresh() {
        Which.values().forEach { w ->
            val t = chipViews[w] ?: return@forEach
            t.visibility = if (available(w)) View.VISIBLE else View.GONE
            t.text = name(w) + "\n" + valueText(w)
            t.setTextColor(if (w == open) PlentyTheme.buttonColor(a) else Color.WHITE)
            t.contentDescription = name(w) + ", " + valueText(w)
        }
        if (!available(open)) open = Which.values().firstOrNull { available(it) } ?: Which.EV
        title.text = name(open) + " " + valueText(open)
        autoButton.visibility = if (open == Which.EV) View.GONE else View.VISIBLE
        bar.contentDescription = name(open)
        bar.progress = when (open) {
            Which.EV -> { val r = engine?.exposureRange(); if (r == null) 0 else ((engine?.exposureIndex() ?: 0) - r.first) * 100 / (r.second - r.first).coerceAtLeast(1) }
            Which.ISO -> ProValues.progressFor(isoList.indexOfFirst { it == (values.iso ?: it) }.coerceAtLeast(0), isoList.size)
            Which.SHUTTER -> ProValues.progressFor(shutterList.indexOfFirst { it == (values.shutterNs ?: it) }.coerceAtLeast(0), shutterList.size)
            Which.FOCUS -> if (closest > 0f) ((values.focus ?: 0f) / closest * 100f).roundToInt() else 0
            Which.WB -> { val c = wbChoices(); ProValues.progressFor(c.indexOf(values.awb ?: 1).coerceAtLeast(0), c.size) }
        }
    }

    private fun moved(p: Int) {
        val e = engine ?: return
        when (open) {
            Which.EV -> { val r = e.exposureRange() ?: return; e.setExposure(r.first + (p * (r.second - r.first) / 100f).roundToInt()) }
            Which.ISO -> values.iso = isoList[ProValues.indexAt(p, isoList.size)]
            Which.SHUTTER -> values.shutterNs = shutterList[ProValues.indexAt(p, shutterList.size)]
            Which.FOCUS -> values.focus = ProValues.focusDiopters(p, closest)
            Which.WB -> { val c = wbChoices(); values.awb = c[ProValues.indexAt(p, c.size)].takeIf { it != 1 } }
        }
        e.applyPro(values)
        title.text = name(open) + " " + valueText(open)
        chipViews[open]?.text = name(open) + "\n" + valueText(open)
    }

    private fun setAuto(w: Which) {
        when (w) {
            Which.ISO -> values.iso = null
            Which.SHUTTER -> values.shutterNs = null
            Which.FOCUS -> values.focus = null
            Which.WB -> values.awb = null
            Which.EV -> {}
        }
        engine?.applyPro(values)
        refresh()
    }

    /** A tap to focus hands focus back to automatic for that spot. */
    fun afterTap() {
        if (values.focus != null) { values.focus = null; engine?.applyPro(values); refresh() }
    }
}
