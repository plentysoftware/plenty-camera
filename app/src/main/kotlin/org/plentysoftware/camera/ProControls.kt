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

/**
 * The Pro tab: the camera with your hands on it. In 0.1.0 that's how bright the picture is (exposure), for a photo or a
 * video; ISO, shutter speed, white balance and focus by hand arrive in 0.2.0. It only shows on phones that allow manual
 * control at all.
 */
class ProControls(private val a: Activity, private val stage: FrameLayout, private val prefs: CameraPrefs, private val changed: () -> Unit) {
    var video = false
        private set

    private var engine: CameraEngine? = null
    private val dp = { v: Int -> PlentyUi.dp(a, v) }
    private val panel = LinearLayout(a)
    private val title = TextView(a)
    private val bar = SeekBar(a)
    private var steps = 0f

    init {
        val size = a.getTextSize()
        panel.orientation = LinearLayout.VERTICAL
        panel.setPadding(dp(18), dp(10), dp(18), dp(10))
        panel.background = PlentyUi.rounded(a, Color.argb(170, 0, 0, 0), 20)
        panel.visibility = View.GONE
        title.setTextColor(Color.WHITE)
        title.setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size * 0.9f)
        panel.addView(title)
        panel.addView(bar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(48)))
        bar.progressTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(a))
        bar.thumbTintList = android.content.res.ColorStateList.valueOf(PlentyTheme.buttonColor(a))
        bar.contentDescription = a.getString(R.string.cam_exposure)
        bar.setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
            override fun onProgressChanged(s: SeekBar, value: Int, fromUser: Boolean) {
                if (!fromUser) return
                val range = engine?.exposureRange() ?: return
                val index = range.first + value
                engine?.setExposure(index)
                show(index)
            }
            override fun onStartTrackingTouch(s: SeekBar) {}
            override fun onStopTrackingTouch(s: SeekBar) {}
        })
        stage.addView(panel, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP).apply { setMargins(dp(12), dp(48), dp(12), 0) })
    }

    fun setVideo(v: Boolean) { video = v }

    fun visible(on: Boolean) { panel.visibility = if (on) View.VISIBLE else View.GONE }

    /** Called each time the camera is (re)opened for this tab. */
    fun attach(e: CameraEngine) {
        engine = e
        val range = e.exposureRange()
        if (range == null || range.first == range.second) { panel.visibility = View.GONE; return }
        steps = e.exposureStep()
        bar.max = range.second - range.first
        val now = e.exposureIndex()
        bar.progress = now - range.first
        show(now)
    }

    private fun show(index: Int) {
        val ev = index * steps
        title.text = a.getString(R.string.cam_exposure_is, (if (ev > 0) "+" else "") + ((ev * 10).roundToInt() / 10f).toString())
    }

    /** A tap to focus also puts exposure back on automatic metering for that spot; nothing to redraw here yet. */
    fun afterTap() {}
}
