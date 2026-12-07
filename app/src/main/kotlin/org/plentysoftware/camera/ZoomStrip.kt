package org.plentysoftware.camera

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.ViewConfiguration
import android.widget.LinearLayout
import kotlin.math.abs

/**
 * The row of lens buttons. A tap on a button is a normal click. Holding anywhere on the row for a moment and then sliding
 * sideways zooms smoothly (slide right to zoom in, left to zoom out), so the buttons double as a manual zoom.
 */
class ZoomStrip(context: Context) : LinearLayout(context) {
    /** The hold has started. */
    var onHold: (() -> Unit)? = null

    /** The finger moved this many pixels from where it first touched (right is positive). */
    var onDrag: ((Float) -> Unit)? = null

    /** The finger lifted after a hold. */
    var onRelease: (() -> Unit)? = null

    private val handler = Handler(Looper.getMainLooper())
    private val slop = ViewConfiguration.get(context).scaledTouchSlop
    private var downX = 0f
    private var holding = false

    private val holdRun = Runnable {
        holding = true
        parent?.requestDisallowInterceptTouchEvent(true)
        performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
        onHold?.invoke()
    }

    override fun onInterceptTouchEvent(e: MotionEvent): Boolean {
        when (e.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                downX = e.rawX
                holding = false
                handler.removeCallbacks(holdRun)
                handler.postDelayed(holdRun, ViewConfiguration.getLongPressTimeout().toLong())
            }
            MotionEvent.ACTION_MOVE -> {
                if (holding) onDrag?.invoke(e.rawX - downX)
                else if (abs(e.rawX - downX) > slop) handler.removeCallbacks(holdRun)
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                handler.removeCallbacks(holdRun)
                finish()
            }
        }
        return holding
    }

    override fun onTouchEvent(e: MotionEvent): Boolean {
        when (e.actionMasked) {
            MotionEvent.ACTION_MOVE -> if (holding) onDrag?.invoke(e.rawX - downX)
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> { handler.removeCallbacks(holdRun); finish() }
        }
        return true
    }

    private fun finish() {
        if (!holding) return
        holding = false
        onRelease?.invoke()
    }
}
