package org.plentysoftware.camera

import android.app.Activity
import android.graphics.Color
import android.graphics.Typeface
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.LinearLayout
import android.widget.TextView
import org.fossify.commons.extensions.getTextSize
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi

/**
 * The sheet that rises over the picture with a swipe up: the things you change between shots, each one a row of choices or
 * a switch. Everything else is in Settings (the last row opens it). Only what this phone can do is listed.
 */
object QuickSettings {
    data class State(
        val shape: Shape, val timer: Int, val grid: Boolean, val level: Boolean, val location: Boolean,
        val sound: Boolean, val raw: Boolean, val volumeKeys: String,
    )

    interface Actions {
        fun shape(s: Shape)
        fun timer(seconds: Int)
        fun grid(on: Boolean)
        fun level(on: Boolean)
        fun location(on: Boolean)
        fun sound(on: Boolean)
        fun volumeKeys(v: String)
        fun raw(on: Boolean)
        fun allSettings()
        fun close()
    }

    fun build(activity: Activity, accent: Int, state: State, actions: Actions, caps: Capabilities, dp: (Int) -> Int): View {
        val sheetColour = Color.argb(245, 24, 24, 24)
        val box = LinearLayout(activity).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(18), dp(10), dp(18), dp(18))
            background = PlentyUi.rounded(activity, sheetColour, 28, bottom = false)
            isClickable = true
        }
        val size = activity.getTextSize()
        val readable = PlentyTheme.readableAccent(accent, sheetColour, true)

        box.addView(View(activity).apply { background = PlentyUi.rounded(activity, Color.argb(120, 255, 255, 255), 3) },
            LinearLayout.LayoutParams(dp(40), dp(5)).apply { gravity = Gravity.CENTER_HORIZONTAL; bottomMargin = dp(8) })

        fun label(text: String) = TextView(activity).apply {
            this.text = text
            setTextColor(Color.argb(200, 255, 255, 255))
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size * 0.85f)
            setPadding(0, dp(10), 0, dp(4))
        }

        fun choices(title: String, names: List<String>, picked: Int, onPick: (Int) -> Unit) {
            box.addView(label(title))
            val row = LinearLayout(activity).apply { orientation = LinearLayout.HORIZONTAL }
            names.forEachIndexed { i, n ->
                val on = i == picked
                row.addView(TextView(activity).apply {
                    text = n
                    gravity = Gravity.CENTER
                    minHeight = dp(48)
                    setTextColor(if (on) PlentyTheme.onColor(accent) else Color.WHITE)
                    setTypeface(typeface, if (on) Typeface.BOLD else Typeface.NORMAL)
                    setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size)
                    background = PlentyUi.rounded(activity, if (on) accent else Color.argb(60, 255, 255, 255), 24)
                    isClickable = true
                    contentDescription = if (on) activity.getString(R.string.cam_selected, n) else n
                    setOnClickListener { onPick(i) }
                }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = dp(6) })
            }
            box.addView(row)
        }

        fun switchRow(title: String, on: Boolean, onChange: (Boolean) -> Unit) {
            val row = LinearLayout(activity).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL; minimumHeight = dp(52); isClickable = true }
            row.addView(TextView(activity).apply { text = title; setTextColor(Color.WHITE); setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size) },
                LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            val sw = android.widget.Switch(activity).apply {
                isChecked = on
                thumbTintList = android.content.res.ColorStateList.valueOf(if (on) readable else Color.LTGRAY)
                trackTintList = android.content.res.ColorStateList.valueOf(if (on) PlentyTheme.mix(readable, Color.BLACK, 0.55f) else Color.DKGRAY)
                contentDescription = title
                setOnCheckedChangeListener { cb, v ->
                    val b = cb as android.widget.Switch
                    b.thumbTintList = android.content.res.ColorStateList.valueOf(if (v) readable else Color.LTGRAY)
                    b.trackTintList = android.content.res.ColorStateList.valueOf(if (v) PlentyTheme.mix(readable, Color.BLACK, 0.55f) else Color.DKGRAY)
                    onChange(v)
                }
            }
            row.addView(sw)
            row.setOnClickListener { sw.toggle() }
            box.addView(row)
        }

        val shapes = listOf(Shape.RATIO_4_3, Shape.RATIO_16_9, Shape.SQUARE, Shape.FULL)
        choices(activity.getString(R.string.cam_q_shape), listOf("4:3", "16:9", "1:1", activity.getString(R.string.cam_shape_full)), shapes.indexOf(state.shape)) { actions.shape(shapes[it]); actions.close() }
        val timers = listOf(0, 3, 10)
        choices(activity.getString(R.string.cam_timer), listOf(activity.getString(R.string.cam_off), "3 s", "10 s"), timers.indexOf(state.timer).coerceAtLeast(0)) { actions.timer(timers[it]); actions.close() }
        box.addView(label(activity.getString(R.string.cam_q_help)))
        switchRow(activity.getString(R.string.cam_grid), state.grid) { actions.grid(it) }
        switchRow(activity.getString(R.string.cam_level), state.level) { actions.level(it) }
        switchRow(activity.getString(R.string.cam_location), state.location) { actions.location(it) }
        switchRow(activity.getString(R.string.cam_shutter_sound), state.sound || ShutterLaw.required(activity)) { if (!ShutterLaw.required(activity)) actions.sound(it) }
        // "Also save RAW" arrives with the picture formats in 0.2.0; it isn't listed until it works
        val keys = listOf("shutter", "zoom", "off")
        choices(activity.getString(R.string.cam_volume_keys), listOf(activity.getString(R.string.cam_keys_shutter), activity.getString(R.string.cam_keys_zoom), activity.getString(R.string.cam_off)), keys.indexOf(state.volumeKeys).coerceAtLeast(0)) { actions.volumeKeys(keys[it]) }

        box.addView(TextView(activity).apply {
            text = activity.getString(R.string.cam_all_settings)
            gravity = Gravity.CENTER
            minHeight = dp(52)
            setTextColor(readable)
            setTypeface(typeface, Typeface.BOLD)
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size)
            isClickable = true
            setOnClickListener { actions.allSettings() }
        }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(8) })

        return android.widget.ScrollView(activity).apply { addView(box); isFillViewport = false; background = null }.let { sv ->
            // the sheet never takes more than two thirds of the screen; the rest scrolls
            val maxH = (activity.resources.displayMetrics.heightPixels * 0.68f).toInt()
            android.widget.FrameLayout(activity).apply {
                addView(sv, android.widget.FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
                viewTreeObserver.addOnGlobalLayoutListener {
                    if (sv.height > maxH) sv.layoutParams = sv.layoutParams.also { it.height = maxH }
                }
            }
        }
    }
}
