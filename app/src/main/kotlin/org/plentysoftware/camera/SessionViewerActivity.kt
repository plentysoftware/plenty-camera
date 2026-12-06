package org.plentysoftware.camera

import android.graphics.Bitmap
import android.graphics.Color
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.activity.OnBackPressedCallback
import org.fossify.commons.activities.BaseSimpleActivity
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi

/**
 * What was taken since the phone was last unlocked, and nothing else. Over the lock screen. Swipe or tap the arrows to
 * move between them; there's no way from here to anything older.
 */
class SessionViewerActivity : CameraBaseActivity() {
    private var index = 0
    private lateinit var image: ImageView
    private lateinit var count: TextView
    private var list: List<android.net.Uri> = emptyList()

    override fun onCreate(savedInstanceState: Bundle?) {
        showOverLock()
        super.onCreate(savedInstanceState)
        list = SecureSession.all(this)
        val root = FrameLayout(this).apply { setBackgroundColor(Color.BLACK) }
        image = ImageView(this).apply { scaleType = ImageView.ScaleType.FIT_CENTER; contentDescription = getString(R.string.cam_last_photo) }
        root.addView(image, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        count = TextView(this).apply { setTextColor(Color.WHITE); gravity = Gravity.CENTER; setPadding(0, PlentyUi.dp(this@SessionViewerActivity, 24), 0, 0) }
        root.addView(count, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP))
        val row = LinearLayout(this).apply { gravity = Gravity.CENTER; setPadding(0, 0, 0, PlentyUi.dp(this@SessionViewerActivity, 24)) }
        row.addView(button(getString(R.string.cam_previous)) { move(-1) })
        row.addView(button(getString(R.string.cam_back_to_camera)) { finish() })
        row.addView(button(getString(R.string.cam_next)) { move(1) })
        root.addView(row, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM))
        setContentView(root)
        index = (list.size - 1).coerceAtLeast(0)
        show()
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) { override fun handleOnBackPressed() { finish() } })
    }

    private fun button(text: String, onClick: () -> Unit) = TextView(this).apply {
        this.text = text
        setTextColor(PlentyTheme.onColor(PlentyTheme.buttonColor(this@SessionViewerActivity)))
        gravity = Gravity.CENTER
        minHeight = PlentyUi.dp(context, 48)
        setPadding(PlentyUi.dp(context, 18), 0, PlentyUi.dp(context, 18), 0)
        background = PlentyUi.rounded(context, PlentyTheme.buttonColor(context), 24)
        isClickable = true
        setOnClickListener { onClick() }
        layoutParams = LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = PlentyUi.dp(context, 6); marginEnd = PlentyUi.dp(context, 6) }
    }

    private fun move(by: Int) {
        if (list.isEmpty()) return
        index = (index + by).coerceIn(0, list.size - 1)
        show()
    }

    private fun show() {
        if (list.isEmpty()) { image.setImageDrawable(null); count.text = getString(R.string.cam_nothing_yet); return }
        count.text = getString(R.string.cam_n_of, index + 1, list.size)
        val uri = list[index]
        Thread {
            val bmp: Bitmap? = Bitmaps.load(this, uri, 1600)
            runOnUiThread { image.setImageBitmap(bmp) }
        }.start()
    }
}
