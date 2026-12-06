package org.plentysoftware.camera

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.hardware.Sensor
import android.hardware.SensorEvent
import android.hardware.SensorEventListener
import android.hardware.SensorManager
import android.view.View
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.cos
import kotlin.math.sin

/** The grid over the picture: thirds, thin and soft so it never hides what's being framed. */
class GridView(context: Context) : View(context) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        color = Color.argb(150, 255, 255, 255)
        strokeWidth = resources.displayMetrics.density
        setShadowLayer(2f * resources.displayMetrics.density, 0f, 0f, Color.argb(120, 0, 0, 0))
    }

    init {
        setLayerType(LAYER_TYPE_SOFTWARE, null)
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
        isClickable = false
    }

    override fun onDraw(c: Canvas) {
        val w = width.toFloat()
        val h = height.toFloat()
        for (i in 1..2) {
            c.drawLine(w * i / 3, 0f, w * i / 3, h, paint)
            c.drawLine(0f, h * i / 3, w, h * i / 3, paint)
        }
    }
}

/**
 * The level: a short line across the middle of the picture that tilts with the phone and turns accent-yellow when the
 * phone is level. It uses the phone's gravity sensor, only while it's showing.
 */
class LevelView(context: Context) : View(context), SensorEventListener {
    private val manager = context.getSystemService(Context.SENSOR_SERVICE) as SensorManager
    private val sensor: Sensor? = manager.getDefaultSensor(Sensor.TYPE_GRAVITY) ?: manager.getDefaultSensor(Sensor.TYPE_ACCELEROMETER)
    private var tilt = 0f
    private var onLevel: ((Boolean) -> Unit)? = null
    private var wasLevel = false
    var levelColour = 0xFFF5B33A.toInt()
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        strokeWidth = 3f * resources.displayMetrics.density
        strokeCap = Paint.Cap.ROUND
        setShadowLayer(3f * resources.displayMetrics.density, 0f, 0f, Color.argb(140, 0, 0, 0))
    }

    init {
        setLayerType(LAYER_TYPE_SOFTWARE, null)
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    /** Called when the phone becomes level or stops being level (for spoken framing help). */
    fun listenLevel(l: (Boolean) -> Unit) { onLevel = l }

    val available get() = sensor != null

    fun start() {
        sensor?.let { manager.registerListener(this, it, SensorManager.SENSOR_DELAY_UI) }
    }

    fun stop() = manager.unregisterListener(this)

    override fun onSensorChanged(e: SensorEvent) {
        // roll: how far the phone is turned from upright or from flat sideways (whichever is nearer)
        val x = e.values[0]
        val y = e.values[1]
        val deg = Math.toDegrees(atan2(x.toDouble(), y.toDouble())).toFloat()
        var t = deg
        // the phone upright (portrait) reads 0 or 180; sideways reads ±90: measure from the nearest
        t = ((t % 90f) + 90f) % 90f
        if (t > 45f) t -= 90f
        tilt = t
        val lvl = abs(t) < 1.2f
        if (lvl != wasLevel) { wasLevel = lvl; onLevel?.invoke(lvl) }
        invalidate()
    }

    override fun onAccuracyChanged(s: Sensor?, a: Int) {}

    override fun onDraw(c: Canvas) {
        val cx = width / 2f
        val cy = height / 2f
        val half = width * 0.16f
        val level = abs(tilt) < 1.2f
        paint.color = if (level) levelColour else Color.WHITE
        val r = Math.toRadians((-tilt).toDouble())
        val dx = (half * cos(r)).toFloat()
        val dy = (half * sin(r)).toFloat()
        c.drawLine(cx - dx, cy - dy, cx + dx, cy + dy, paint)
        if (level) {
            // the target: a short fixed line each side, so "level" is where the two meet
            c.drawLine(cx - half * 1.5f, cy, cx - half * 1.2f, cy, paint)
            c.drawLine(cx + half * 1.2f, cy, cx + half * 1.5f, cy, paint)
        }
    }
}

/** A ring where the camera was told to focus; it fades by itself. */
class FocusRing(context: Context) : View(context) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = 2f * resources.displayMetrics.density
    }

    init {
        visibility = GONE
        importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    fun showAt(x: Float, y: Float, colour: Int) {
        paint.color = colour
        val size = (64 * resources.displayMetrics.density).toInt()
        layoutParams = (layoutParams as? android.widget.FrameLayout.LayoutParams ?: android.widget.FrameLayout.LayoutParams(size, size)).also {
            it.width = size
            it.height = size
        }
        translationX = x - size / 2f
        translationY = y - size / 2f
        visibility = VISIBLE
        alpha = 1f
        scaleX = 1.3f
        scaleY = 1.3f
        animate().cancel()
        animate().scaleX(1f).scaleY(1f).setDuration(180).withEndAction {
            animate().alpha(0f).setStartDelay(900).setDuration(300).withEndAction { visibility = GONE }.start()
        }.start()
    }

    override fun onDraw(c: Canvas) {
        c.drawCircle(width / 2f, height / 2f, width / 2f - paint.strokeWidth, paint)
    }
}
