package org.plentysoftware.camera

import android.Manifest
import android.annotation.SuppressLint
import android.content.Intent
import android.content.pm.PackageManager
import android.content.res.ColorStateList
import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.Typeface
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import android.view.GestureDetector
import android.view.Gravity
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.ScaleGestureDetector
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.ImageButton
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.activity.result.contract.ActivityResultContracts
import androidx.camera.core.ImageCapture
import androidx.camera.video.VideoRecordEvent
import androidx.camera.view.PreviewView
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.fossify.commons.extensions.getTextSize
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.ui.PlentyBottomBar
import org.plentysoftware.ui.PlentyUi
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import kotlin.math.abs
import kotlin.math.max

/**
 * Plenty Camera's one screen: the family's top bar with what people change most (flash, timer, shape, how much picture
 * processing, Settings), the picture with its zoom buttons, the shutter row, and Photo, Video, Scan and Pro along the
 * bottom. Everything else is one swipe up (quick settings) or in Settings, never more buttons on the picture.
 */
open class MainActivity : CameraBaseActivity() {
    /** The camera over the lock screen: no Settings, no older pictures, nothing sent from here. */
    protected open val secure: Boolean = false

    private val prefs by lazy { CameraPrefs(this) }
    private val caps by lazy { Capabilities.get(this) }
    private val handler = Handler(Looper.getMainLooper())
    private val sounds by lazy { Sounds() }

    private lateinit var root: FrameLayout
    private lateinit var previewView: PreviewView
    private lateinit var engine: CameraEngine
    private lateinit var stage: FrameLayout
    private lateinit var frame: FrameLayout
    private lateinit var topBar: LinearLayout
    private lateinit var bottom: PlentyBottomBar
    private lateinit var shutterRow: LinearLayout
    private lateinit var zoomRow: ZoomStrip
    private lateinit var zoomReadout: TextView
    private lateinit var modeRow: LinearLayout
    private lateinit var status: TextView
    private lateinit var hint: TextView
    private lateinit var countdown: TextView
    private lateinit var grid: GridView
    private lateinit var level: LevelView
    private lateinit var focusRing: FocusRing
    private lateinit var shutterButton: FrameLayout
    private lateinit var shutterInner: View
    private lateinit var thumb: ImageView
    private lateinit var thumbCount: TextView
    private lateinit var flipButton: ImageButton
    private lateinit var flashButton: ImageButton
    private lateinit var timerButton: ImageButton
    private lateinit var shapeChip: TextView
    private lateinit var optionChip: TextView
    private lateinit var processChip: TextView
    private lateinit var settingsButton: ImageButton
    private lateinit var permissionCard: LinearLayout
    private lateinit var screenFlashView: View
    private var sheet: View? = null
    private var scanCard: View? = null
    private var scanner: ScanScreen? = null
    private var pro: ProControls? = null

    private var tab = Tab.PHOTO
    private var photoMode = PhotoMode.PHOTO
    private var videoMode = VideoMode.VIDEO
    private var recording = false

    /** A Long exposure, Astro or Time-lapse run in progress, if any. */
    private var run: Runner? = null
    private var longChoice = 0

    // Slow motion: Camera2's high-speed recording, which owns the camera while that mode is open
    private lateinit var slowView: android.view.SurfaceView
    private var slow: SlowMotion? = null
    private var slowRecording = false
    private var slowFps = 120
    private var slowStart = 0L
    private var astroChoice = 0
    private var lapseChoice = 0
    private var paused = false
    private var recordingStart = 0L
    private var videoWriter: Storage.Writer? = null
    private var counting = false
    private var lastSaved: Storage.Saved? = null
    private var lastMegapixels = 0f
    private var lastShape = Shape.FULL
    private var holdingShutter = false
    private var burst: MutableList<File>? = null
    private var burstStamp = ""
    private var started = false

    // what's changed on the screen since Camera opened (kept only if "Remember quick settings" is on)
    private var shape = Shape.FULL
    private var timerSeconds = 0
    private var flashMode = "auto"
    private var gridOn = false
    private var levelOn = false
    private var locationOn = false
    private var soundOn = false
    private var rawOn: Boolean
        get() = prefs.alsoRaw
        set(v) { prefs.alsoRaw = v }

    /** Another app asked for a picture or a video (Wallet, Plants...): the one asked for, and where to put it. */
    private var requested: String? = null
    private var requestedOutput: Uri? = null

    /** A tab the opening intent asked for (the Video or Scan shortcut, the camera key). */
    private var asked: Tab? = null

    private val askCamera = registerForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
        if (ok) openCamera() else showPermissionNeeded()
    }
    private val askMic = registerForActivityResult(ActivityResultContracts.RequestPermission()) { startRecordingNow() }
    private val askLocation = registerForActivityResult(ActivityResultContracts.RequestMultiplePermissions()) { r ->
        locationOn = r.values.any { it }
        if (locationOn) toast(R.string.cam_location_on) else toast(R.string.cam_location_not_allowed)
        saveQuick()
        drawBars()
    }
    private val pickPhoto = registerForActivityResult(ActivityResultContracts.GetContent()) { uri -> uri?.let { scanner?.fromPhoto(it) } }

    private fun dp(v: Int) = PlentyUi.dp(this, v)
    private val bar get() = PlentyTheme.shownBarColor(this)
    private val onBar get() = PlentyTheme.onColor(bar)
    private val accent get() = PlentyTheme.buttonColor(this)

    // ---------------------------------------------------------------- start

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        readRequest(intent)
        loadStartState()
        buildScreen()
        if (!secure) { SecureSession.clear(this); org.plentysoftware.welcome.PlentyWelcome.maybeShow(this) }
        savedInstanceState?.getString("tab")?.let { tab = Tab.of(it) }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        readRequest(intent)
        if (requested == "video") selectTab(Tab.VIDEO)
        else if (requested == "image") selectTab(Tab.PHOTO)
        else asked?.let { selectTab(it) }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString("tab", tab.id)
    }

    private fun readRequest(i: Intent?) {
        requested = when (i?.action) {
            MediaStore.ACTION_IMAGE_CAPTURE, MediaStore.ACTION_IMAGE_CAPTURE_SECURE -> "image"
            MediaStore.ACTION_VIDEO_CAPTURE -> "video"
            else -> null
        }
        asked = when (i?.action) {
            MediaStore.INTENT_ACTION_VIDEO_CAMERA -> Tab.VIDEO
            SCAN_ACTION -> Tab.SCAN
            MediaStore.INTENT_ACTION_STILL_IMAGE_CAMERA, MediaStore.INTENT_ACTION_STILL_IMAGE_CAMERA_SECURE -> Tab.PHOTO
            else -> null
        }
        requestedOutput = if (requested != null) {
            if (Build.VERSION.SDK_INT >= 33) i?.getParcelableExtra(MediaStore.EXTRA_OUTPUT, Uri::class.java)
            else @Suppress("DEPRECATION") i?.getParcelableExtra(MediaStore.EXTRA_OUTPUT)
        } else null
    }

    /** Camera opens with Settings' defaults, or with the last used choices if "Remember quick settings" is on. */
    private fun loadStartState() {
        shape = prefs.shape
        timerSeconds = timerOf(prefs.timer)
        flashMode = prefs.flash
        gridOn = prefs.grid
        levelOn = prefs.level
        locationOn = prefs.location && Where.allowed(this)
        soundOn = prefs.shutterSound
        // the last used ones are saved in the same keys when remembering is on (saveQuick), so the same read gives both
        tab = if (prefs.rememberMode) Tab.of(prefs.lastTab) else Tab.PHOTO
        if (tab == Tab.PRO && !caps.manualControls) tab = Tab.PHOTO
        if (secure && (tab == Tab.SCAN || tab == Tab.PRO)) tab = Tab.PHOTO
        videoMode = VideoMode.VIDEO
        photoMode = PhotoMode.PHOTO
        asked?.let { tab = it }
        if (requested == "video") tab = Tab.VIDEO else if (requested == "image") tab = Tab.PHOTO
    }

    private fun timerOf(s: String) = when (s) { "3" -> 3; "10" -> 10; else -> 0 }

    /** Changes made on the camera screen last only until it closes, unless "Remember quick settings" is on. */
    private fun saveQuick() {
        if (secure || !prefs.rememberQuick) return
        prefs.shape = shape
        prefs.timer = if (timerSeconds == 0) "off" else timerSeconds.toString()
        prefs.flash = flashMode
        prefs.grid = gridOn
        prefs.level = levelOn
        prefs.location = locationOn
        prefs.shutterSound = soundOn
    }

    // ---------------------------------------------------------------- the screen

    private fun buildScreen() {
        root = FrameLayout(this).apply { setBackgroundColor(Color.BLACK) }
        val column = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }

        topBar = buildTopBar()
        column.addView(topBar, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))

        stage = FrameLayout(this).apply { setBackgroundColor(Color.BLACK); clipChildren = true }
        frame = FrameLayout(this).apply { setBackgroundColor(Color.BLACK) }
        previewView = PreviewView(this).apply {
            implementationMode = PreviewView.ImplementationMode.COMPATIBLE
            scaleType = PreviewView.ScaleType.FILL_CENTER
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        frame.addView(previewView, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        slowView = android.view.SurfaceView(this).apply { visibility = View.GONE; importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO }
        frame.addView(slowView, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT, Gravity.CENTER))
        grid = GridView(this).apply { visibility = View.GONE }
        frame.addView(grid, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        level = LevelView(this).apply { visibility = View.GONE; levelColour = accent }
        frame.addView(level, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        focusRing = FocusRing(this)
        frame.addView(focusRing, FrameLayout.LayoutParams(dp(64), dp(64)))
        stage.addView(frame, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT, Gravity.CENTER))

        status = overlayText(0.9f, true).apply { visibility = View.GONE }
        stage.addView(status, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.TOP or Gravity.CENTER_HORIZONTAL).apply { topMargin = dp(10) })
        hint = overlayText(1f, false).apply { visibility = View.GONE }
        stage.addView(hint, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.CENTER_HORIZONTAL or Gravity.TOP).apply { topMargin = dp(52) })
        countdown = TextView(this).apply {
            setTextColor(Color.WHITE)
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_SP, 96f)
            setTypeface(typeface, Typeface.BOLD)
            setShadowLayer(8f, 0f, 0f, Color.BLACK)
            visibility = View.GONE
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        stage.addView(countdown, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.CENTER))

        zoomRow = ZoomStrip(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            onHold = { holdZoom() }
            onDrag = { dx -> dragZoom(dx) }
            onRelease = { zoomReadout.visibility = View.GONE; drawZoom() }
        }
        stage.addView(zoomRow, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL).apply { bottomMargin = dp(10) })
        zoomReadout = TextView(this).apply {
            gravity = Gravity.CENTER
            setTextColor(Color.WHITE)
            setTypeface(typeface, Typeface.BOLD)
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, getTextSizePx() * 1.4f)
            setPadding(dp(16), dp(6), dp(16), dp(6))
            background = PlentyUi.rounded(this@MainActivity, Color.argb(160, 0, 0, 0), 24)
            visibility = View.GONE
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        stage.addView(zoomReadout, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL).apply { bottomMargin = dp(72) })

        permissionCard = buildPermissionCard().apply { visibility = View.GONE }
        stage.addView(permissionCard, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.CENTER))

        column.addView(stage, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))

        modeRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER; setBackgroundColor(Color.BLACK); setPadding(0, dp(6), 0, 0) }
        column.addView(modeRow, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))

        shutterRow = buildShutterRow()
        column.addView(shutterRow, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))

        bottom = PlentyBottomBar(this)
        column.addView(bottom, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        root.addView(column, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))

        screenFlashView = View(this).apply { setBackgroundColor(Color.WHITE); visibility = View.GONE; isClickable = false }
        root.addView(screenFlashView, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        setContentView(root)

        engine = CameraEngine(this, this, previewView)
        stage.setOnTouchListener(stageTouch())
        stage.addOnLayoutChangeListener { _, l, t, r, b, ol, ot, orr, ob -> if (r - l != orr - ol || b - t != ob - ot) fitFrame() }
        drawTabs()
        drawBars()
    }

    private fun overlayText(scale: Float, pill: Boolean) = TextView(this).apply {
        setTextColor(Color.WHITE)
        setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, getTextSizePx() * scale)
        gravity = Gravity.CENTER
        setPadding(dp(14), dp(6), dp(14), dp(6))
        if (pill) background = PlentyUi.rounded(context, Color.argb(170, 0, 0, 0), 20)
        else setShadowLayer(6f, 0f, 0f, Color.BLACK)
    }

    private fun getTextSizePx(): Float = getTextSize()

    private fun buildTopBar(): LinearLayout {
        val b = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(8), 0, dp(6), dp(8))
        }
        ViewCompat.setOnApplyWindowInsetsListener(b) { v, insets ->
            val top = insets.getInsets(WindowInsetsCompat.Type.statusBars() or WindowInsetsCompat.Type.displayCutout()).top
            v.setPadding(v.paddingLeft, top + dp(if (PlentyUi.isShort(this)) 0 else 4), v.paddingRight, v.paddingBottom)
            insets
        }
        flashButton = PlentyUi.iconButton(this, R.drawable.cam_ic_flash_auto, getString(R.string.cam_flash), onBar) { cycleFlash() }
        timerButton = PlentyUi.iconButton(this, R.drawable.cam_ic_timer, getString(R.string.cam_timer), onBar) { cycleTimer() }
        shapeChip = chip { cycleShape() }
        processChip = chip { cycleProcessing() }
        optionChip = chip { cycleOption() }
        settingsButton = PlentyUi.iconButton(this, org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.cam_settings), onBar) {
            startActivity(Intent(this, CameraSettingsActivity::class.java))
        }
        b.addView(flashButton)
        b.addView(timerButton)
        b.addView(shapeChip, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = dp(4) })
        b.addView(processChip, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = dp(8) })
        b.addView(optionChip, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = dp(8) })
        b.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        if (!secure) b.addView(settingsButton)
        return b
    }

    /** A text button on the bar: 48 dp tall, the words in the bar's own text colour. */
    private fun chip(onClick: () -> Unit) = TextView(this).apply {
        gravity = Gravity.CENTER
        minHeight = dp(48)
        minWidth = dp(48)
        setPadding(dp(10), 0, dp(10), 0)
        setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, getTextSizePx())
        setTypeface(typeface, Typeface.BOLD)
        isClickable = true
        isFocusable = true
        setOnClickListener { onClick() }
        val tv = android.util.TypedValue()
        theme.resolveAttribute(android.R.attr.selectableItemBackground, tv, true)
        setBackgroundResource(tv.resourceId)
    }

    private fun buildShutterRow(): LinearLayout {
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setBackgroundColor(Color.BLACK)
            setPadding(dp(24), dp(10), dp(24), dp(10))
        }
        thumb = ImageView(this).apply {
            scaleType = ImageView.ScaleType.CENTER_CROP
            background = PlentyUi.rounded(this@MainActivity, Color.argb(90, 255, 255, 255), 14)
            clipToOutline = true
            outlineProvider = object : android.view.ViewOutlineProvider() {
                override fun getOutline(v: View, o: android.graphics.Outline) = o.setRoundRect(0, 0, v.width, v.height, dp(14).toFloat())
            }
            contentDescription = getString(R.string.cam_last_photo)
            isClickable = true
            isFocusable = true
            setOnClickListener { openLast() }
        }
        thumbCount = TextView(this).apply {
            setTextColor(Color.BLACK)
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_SP, 12f)
            setTypeface(typeface, Typeface.BOLD)
            gravity = Gravity.CENTER
            minWidth = dp(20)
            setPadding(dp(5), 0, dp(5), 0)
            visibility = View.GONE
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        val thumbBox = FrameLayout(this)
        thumbBox.addView(thumb, FrameLayout.LayoutParams(dp(56), dp(56), Gravity.CENTER))
        thumbBox.addView(thumbCount, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, dp(20), Gravity.TOP or Gravity.END))
        shutterInner = View(this)
        shutterButton = FrameLayout(this).apply {
            isClickable = true
            isFocusable = true
            contentDescription = getString(R.string.cam_take_photo)
            addView(shutterInner, FrameLayout.LayoutParams(dp(62), dp(62), Gravity.CENTER))
            setOnTouchListener(shutterTouch())
        }
        flipButton = PlentyUi.iconButton(this, R.drawable.cam_ic_flip, getString(R.string.cam_flip), Color.WHITE) { flipCamera() }
        flipButton.layoutParams = LinearLayout.LayoutParams(dp(56), dp(56))
        row.addView(thumbBox, LinearLayout.LayoutParams(dp(64), dp(64)))
        row.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        row.addView(shutterButton, LinearLayout.LayoutParams(dp(80), dp(80)))
        row.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        row.addView(flipButton)
        return row
    }

    private fun buildPermissionCard(): LinearLayout = LinearLayout(this).apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.CENTER_HORIZONTAL
        setPadding(dp(32), dp(24), dp(32), dp(24))
        addView(TextView(context).apply {
            text = getString(R.string.cam_permission_title)
            setTextColor(Color.WHITE)
            setTypeface(typeface, Typeface.BOLD)
            gravity = Gravity.CENTER
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, getTextSizePx() * 1.3f)
        })
        addView(TextView(context).apply {
            text = getString(R.string.cam_permission_body)
            setTextColor(Color.argb(220, 255, 255, 255))
            gravity = Gravity.CENTER
            setPadding(0, dp(8), 0, dp(16))
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, getTextSizePx())
        })
        addView(TextView(context).apply {
            text = getString(R.string.cam_allow_camera)
            gravity = Gravity.CENTER
            minHeight = dp(48)
            setPadding(dp(28), 0, dp(28), 0)
            setTextColor(PlentyTheme.onColor(accent))
            setTypeface(typeface, Typeface.BOLD)
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, getTextSizePx())
            background = PlentyUi.rounded(context, accent, 26)
            isClickable = true
            setOnClickListener { askForCamera() }
        })
    }

    private fun askForCamera() {
        if (!shouldShowRequestPermissionRationale(Manifest.permission.CAMERA) && getSharedPreferences("camera_asked", MODE_PRIVATE).getBoolean("camera", false)) {
            SharedPages.openAppDetails(this)
        } else {
            getSharedPreferences("camera_asked", MODE_PRIVATE).edit().putBoolean("camera", true).apply()
            askCamera.launch(Manifest.permission.CAMERA)
        }
    }

    // ---------------------------------------------------------------- drawing

    private fun drawTabs() {
        val tabs = buildList {
            add(PlentyBottomBar.Tab(Tab.PHOTO.id, R.drawable.cam_ic_photo, getString(R.string.cam_tab_photo)))
            add(PlentyBottomBar.Tab(Tab.VIDEO.id, R.drawable.cam_ic_video, getString(R.string.cam_tab_video)))
            if (!secure) add(PlentyBottomBar.Tab(Tab.SCAN.id, R.drawable.cam_ic_scan, getString(R.string.cam_tab_scan)))
            if (caps.manualControls && !secure) add(PlentyBottomBar.Tab(Tab.PRO.id, R.drawable.cam_ic_pro, getString(R.string.cam_tab_pro)))
        }
        bottom.setTabs(tabs, tab.id)
        bottom.onSelect = { selectTab(Tab.of(it)) }
    }

    /** Paints everything that depends on a setting or the theme. */
    private fun drawBars() {
        topBar.background = PlentyUi.rounded(this, bar, 28, top = false)
        listOf(flashButton, timerButton, settingsButton).forEach { it.imageTintList = ColorStateList.valueOf(onBar) }
        flashButton.setImageResource(when (flashMode) { "on" -> R.drawable.cam_ic_flash_on; "off" -> R.drawable.cam_ic_flash_off; else -> R.drawable.cam_ic_flash_auto })
        flashButton.contentDescription = getString(R.string.cam_flash_is, flashName())
        flashButton.visibility = if (tab == Tab.PHOTO || tab == Tab.VIDEO || tab == Tab.PRO) View.VISIBLE else View.GONE
        timerButton.imageTintList = ColorStateList.valueOf(if (timerSeconds > 0) accentOnBar() else onBar)
        timerButton.contentDescription = if (timerSeconds > 0) getString(R.string.cam_timer_is, timerSeconds) else getString(R.string.cam_timer_off)
        timerButton.visibility = if (tab == Tab.PHOTO || tab == Tab.PRO) View.VISIBLE else View.GONE
        shapeChip.setTextColor(onBar)
        shapeChip.text = shapeName(shape)
        shapeChip.contentDescription = getString(R.string.cam_shape_is, shapeName(shape))
        shapeChip.visibility = if (tab == Tab.PHOTO || tab == Tab.PRO) View.VISIBLE else View.GONE
        processChip.setTextColor(onBar)
        processChip.text = processingName(currentLevel())
        processChip.contentDescription = getString(R.string.cam_processing_is, processingName(currentLevel()))
        processChip.visibility = if (tab == Tab.PHOTO) View.VISIBLE else View.GONE
        optionChip.setTextColor(onBar)
        val optionText = optionLabel()
        optionChip.visibility = if (optionText != null) View.VISIBLE else View.GONE
        if (optionText != null) { optionChip.text = optionText; optionChip.contentDescription = getString(R.string.cam_option_is, optionText) }
        val hintRes = when {
            run != null -> 0
            tab == Tab.PHOTO && photoMode == PhotoMode.ASTRO -> R.string.cam_hint_astro
            tab == Tab.PHOTO && photoMode == PhotoMode.PANORAMA -> R.string.cam_hint_pano
            (tab == Tab.PHOTO && photoMode == PhotoMode.LONG_EXPOSURE) || (tab == Tab.VIDEO && videoMode == VideoMode.TIME_LAPSE) -> R.string.cam_hint_still
            else -> 0
        }
        if (hintRes != 0) { hint.text = getString(hintRes); hint.visibility = View.VISIBLE } else hint.visibility = View.GONE
        grid.visibility = if (gridOn) View.VISIBLE else View.GONE
        level.visibility = if (levelOn) View.VISIBLE else View.GONE
        if (levelOn && started) level.start() else level.stop()
        shutterInner.background = shutterBackground()
        shutterButton.contentDescription = when {
            tab == Tab.VIDEO && recording -> getString(R.string.cam_stop_recording)
            tab == Tab.VIDEO -> getString(R.string.cam_start_recording)
            tab == Tab.SCAN -> getString(R.string.cam_scan_now)
            else -> getString(R.string.cam_take_photo)
        }
        shutterRow.visibility = if (tab == Tab.SCAN && scanner?.hidesShutter() == true) View.INVISIBLE else View.VISIBLE
        flipButton.visibility = if (tab == Tab.SCAN || (caps.hasFront && caps.hasBack)) View.VISIBLE else View.INVISIBLE
        if (tab == Tab.SCAN) { flipButton.setImageResource(R.drawable.cam_ic_torch); flipButton.contentDescription = getString(R.string.cam_torch) }
        else { flipButton.setImageResource(R.drawable.cam_ic_flip); flipButton.contentDescription = getString(R.string.cam_flip) }
        drawModes()
        drawZoom()
    }

    private fun accentOnBar() = PlentyTheme.readableAccent(accent, bar, true)

    private fun shutterBackground(): android.graphics.drawable.Drawable {
        val ring = android.graphics.drawable.GradientDrawable().apply { shape = android.graphics.drawable.GradientDrawable.OVAL; setColor(Color.TRANSPARENT); setStroke(dp(4), Color.WHITE) }
        val fill = android.graphics.drawable.GradientDrawable().apply {
            shape = if (recording || run != null || slowRecording) android.graphics.drawable.GradientDrawable.RECTANGLE else android.graphics.drawable.GradientDrawable.OVAL
            if (recording || run != null || slowRecording) cornerRadius = dp(10).toFloat()
            setColor(when { tab == Tab.VIDEO || run != null -> 0xFFE5484D.toInt(); tab == Tab.SCAN -> accent; else -> Color.WHITE })
        }
        val inset = if (recording || run != null || slowRecording) dp(18) else dp(6)
        return android.graphics.drawable.LayerDrawable(arrayOf(ring, android.graphics.drawable.InsetDrawable(fill, inset)))
    }

    private fun shapeName(s: Shape) = when (s) { Shape.RATIO_4_3 -> "4:3"; Shape.RATIO_16_9 -> "16:9"; Shape.SQUARE -> "1:1"; Shape.FULL -> getString(R.string.cam_shape_full) }

    private fun processingName(p: Processing) = getString(when (p) { Processing.NONE -> R.string.cam_level_none; Processing.LIGHT -> R.string.cam_level_light; Processing.MEDIUM -> R.string.cam_level_medium; Processing.HEAVY -> R.string.cam_level_heavy })

    private fun flashName() = getString(when (flashMode) { "on" -> R.string.cam_on; "off" -> R.string.cam_off; else -> R.string.cam_auto })

    /** The level a picture would be taken with now. */
    private fun currentLevel() = Pictures.levelFor(prefs.processing, Pictures.pending(), prefs.neverWait)

    private fun drawModes() {
        modeRow.removeAllViews()
        val names: List<Pair<String, Boolean>> = when (tab) {
            Tab.PHOTO -> PhotoModes.available(this, prefs, caps).map { getString(PhotoModes.nameOf(it)) to (it == photoMode) }
            Tab.VIDEO -> VideoModes.available(caps).map { getString(VideoModes.nameOf(it)) to (it == videoMode) }
            Tab.SCAN -> ScanScreen.MODES.map { getString(it.second) to (it.first == prefs.scanMode) }
            Tab.PRO -> listOf(getString(R.string.cam_tab_photo) to !proVideo(), getString(R.string.cam_tab_video) to proVideo())
        }
        if (names.size <= 1) { modeRow.visibility = View.GONE; return }
        modeRow.visibility = View.VISIBLE
        names.forEachIndexed { i, (name, on) ->
            modeRow.addView(TextView(this).apply {
                text = name
                gravity = Gravity.CENTER
                minHeight = dp(48)
                setPadding(dp(14), 0, dp(14), 0)
                setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, getTextSizePx() * 0.95f)
                setTextColor(if (on) accentOnBlack() else Color.argb(200, 255, 255, 255))
                setTypeface(typeface, if (on) Typeface.BOLD else Typeface.NORMAL)
                isClickable = true
                contentDescription = if (on) getString(R.string.cam_mode_selected, name) else name
                setOnClickListener { pickMode(i) }
            })
        }
    }

    private fun accentOnBlack() = PlentyTheme.readableAccent(accent, Color.BLACK, true)

    private fun proVideo() = pro?.video == true

    private fun pickMode(i: Int) {
        if (run != null) return
        when (tab) {
            Tab.PHOTO -> PhotoModes.available(this, prefs, caps).getOrNull(i)?.let {
                val before = PhotoModes.extensionOf(photoMode)
                photoMode = it
                if (prefs.rememberMode) prefs.lastPhotoMode = it.id
                // a phone's own mode needs the camera opened its way
                if (before != PhotoModes.extensionOf(it)) bindCamera()
            }
            Tab.VIDEO -> VideoModes.available(caps).getOrNull(i)?.let {
                val was = videoMode
                videoMode = it
                if (prefs.rememberMode) prefs.lastVideoMode = it.id
                // Time-lapse takes pictures, so it opens the camera the way Photo does
                if ((was == VideoMode.TIME_LAPSE) != (it == VideoMode.TIME_LAPSE) || (was == VideoMode.SLOW_MOTION) != (it == VideoMode.SLOW_MOTION)) bindCamera()
            }
            Tab.SCAN -> { prefs.scanMode = ScanScreen.MODES[i].first; scanner?.modeChanged() }
            Tab.PRO -> { pro?.setVideo(i == 1); bindCamera() }
        }
        drawBars()
    }

    /** The lens buttons: only the lenses the phone really has. Holding the row and sliding zooms in between. */
    private fun drawZoom() {
        zoomRow.removeAllViews()
        if (tab == Tab.SCAN) { zoomRow.visibility = View.GONE; return }
        val (_, hi) = engine.zoomRange()
        val buttons = if (engine.front) emptyList() else Lenses.buttons(caps.lenses)
        // one lens still shows its button, so there's something to hold and slide when the zoom goes past 1
        if (buttons.isEmpty() || (buttons.size == 1 && hi <= 1.05f && caps.maxDigitalZoom <= 1.05f)) { zoomRow.visibility = View.GONE; return }
        zoomRow.visibility = View.VISIBLE
        val now = Lenses.lensFor(buttons, shownZoom())
        zoomRow.background = PlentyUi.rounded(this, Color.argb(120, 0, 0, 0), 24)
        zoomRow.setPadding(dp(4), 0, dp(4), 0)
        buttons.forEach { z ->
            val on = z == now
            zoomRow.addView(TextView(this).apply {
                text = if (on) Lenses.label(shownZoom(), true) else Lenses.label(z, false)
                gravity = Gravity.CENTER
                minWidth = dp(48)
                minHeight = dp(48)
                setTextColor(if (on) accentOnBlack() else Color.WHITE)
                setTypeface(typeface, if (on) Typeface.BOLD else Typeface.NORMAL)
                setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, getTextSizePx() * 0.9f)
                isClickable = true
                contentDescription = getString(R.string.cam_zoom_to, Lenses.label(z, false)) + ". " + getString(R.string.cam_zoom_hold)
                setOnClickListener { zoomTo(z) }
            })
        }
    }


    /** Sizes the picture to the chosen shape inside the space between the bars. */
    private fun fitFrame() {
        val w = stage.width
        val h = stage.height
        if (w == 0 || h == 0) return
        val ratio = shape.ratio
        var fw = w
        var fh = h
        if (ratio > 0f && tab != Tab.SCAN) {
            val tall = h >= w
            val target = if (tall) 1f / ratio else ratio
            if (w.toFloat() / h > target) fw = (h * target).toInt() else fh = (w / target).toInt()
        }
        val lp = frame.layoutParams as FrameLayout.LayoutParams
        if (lp.width != fw || lp.height != fh) {
            lp.width = fw
            lp.height = fh
            lp.gravity = Gravity.TOP or Gravity.CENTER_HORIZONTAL
            frame.layoutParams = lp
            frame.post { if (started) bindCamera() }
        }
    }

    // ---------------------------------------------------------------- lifecycle

    override fun onResume() {
        super.onResume()
        window.setStatusBarAppearance(bar)
        window.setNavigationBarAppearance(bar)
        drawBars()
        listenToPictures()
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED) openCamera()
        else showPermissionNeeded()
        refreshThumbnail()
    }

    override fun onPause() {
        super.onPause()
        if (recording) stopRecording()
        run?.stop()
        if (slowRecording) stopSlow(reopen = false) else if (slow != null) closeSlow()
        started = false
        level.stop()
        scanner?.stop()
        if (prefs.rememberMode && !secure) prefs.lastTab = tab.id
        if (::engine.isInitialized) engine.stop()
        Pictures.listener = null
        cancelCountdown()
    }

    override fun onDestroy() {
        handler.removeCallbacksAndMessages(null)
        try { sounds.release() } catch (_: Exception) {}
        super.onDestroy()
    }

    private fun showPermissionNeeded() {
        permissionCard.visibility = View.VISIBLE
        zoomRow.visibility = View.GONE
    }

    private fun openCamera() {
        permissionCard.visibility = View.GONE
        if (started) return
        engine.start {
            started = true
            findPhoneModes()
            if (levelOn) level.start()
            bindCamera()
        }
    }

    /** Which of the phone's own modes (Portrait, Night) work with the back camera now in use. */
    private fun findPhoneModes() {
        // the phone maker's own Night and Portrait are closed-source code: only used when the person has switched them on
        PhotoModes.phoneModes = if (!prefs.useOwnModes) emptySet() else PhotoModes.PHONE_MODES.filter { m -> PhotoModes.extensionOf(m)?.let { engine.extensionAvailable(it) } == true }.toSet()
        if (photoMode != PhotoMode.PHOTO && photoMode !in PhotoModes.phoneModes) photoMode = PhotoMode.PHOTO
        engine.photoExtension = PhotoModes.extensionOf(photoMode)
    }

    /** Opens the camera for the tab that's showing. */
    private fun bindCamera() {
        if (!started) return
        if (tab == Tab.VIDEO && videoMode == VideoMode.SLOW_MOTION) { slow?.close(); slow = null; openSlow(); drawBars(); return }
        if (slow != null) closeSlow()
        engine.setFlash(captureFlash())
        val analyser = if (tab == Tab.SCAN) scanner().analyser() else null
        val bindTab = when { tab == Tab.PRO && proVideo() -> Tab.VIDEO; tab == Tab.VIDEO && videoMode == VideoMode.TIME_LAPSE -> Tab.PHOTO; else -> tab }
        engine.photoExtension = if (tab == Tab.PHOTO && !engine.front) PhotoModes.extensionOf(photoMode) else null
        engine.bind(bindTab, prefs, analyser) { ok ->
            if (!ok) { toast(R.string.cam_cant_open); return@bind }
            setupScreenFlash()
            drawBars()
            pro?.attach(engine)
        }
    }

    private fun scanner(): ScanScreen = scanner ?: ScanScreen(this, prefs, stage, ::showScanCard, ::scanBusy) { pickPhoto.launch("image/*") }.also { scanner = it }

    private fun showScanCard(card: View?) {
        scanCard?.let { stage.removeView(it) }
        scanCard = card
        if (card != null) stage.addView(card, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM).apply { setMargins(dp(12), dp(12), dp(12), dp(12)) })
        drawBars()
    }

    private fun scanBusy(on: Boolean) { status.visibility = if (on) View.VISIBLE else View.GONE; status.text = getString(R.string.cam_reading) }

    private fun setupScreenFlash() {
        // a selfie in the dark: the screen goes white for the moment of the picture (the front camera has no flash of its own)
        if (engine.front && prefs.screenFlash && flashMode == "on") {
            engine.setScreenFlash(object : ImageCapture.ScreenFlash {
                private var oldBrightness = -1f
                override fun apply(expirationTimeMillis: Long, listener: ImageCapture.ScreenFlashListener) {
                    runOnUiThread {
                        oldBrightness = window.attributes.screenBrightness
                        window.attributes = window.attributes.also { it.screenBrightness = 1f }
                        screenFlashView.visibility = View.VISIBLE
                        listener.onCompleted()
                    }
                }
                override fun clear() {
                    runOnUiThread {
                        screenFlashView.visibility = View.GONE
                        window.attributes = window.attributes.also { it.screenBrightness = oldBrightness }
                    }
                }
            })
        } else engine.setScreenFlash(null)
    }

    // ---------------------------------------------------------------- tabs, flash, timer, shape, lens

    private fun selectTab(t: Tab) {
        if (run != null) return
        if (t == tab && started) return
        if (recording) stopRecording()
        tab = t
        if (t == Tab.PRO && pro == null) pro = ProControls(this, stage, prefs) { drawBars() }
        pro?.visible(t == Tab.PRO)
        if (t != Tab.SCAN) { showScanCard(null); scanner?.stop() }
        if (bottom.selected != t.id) bottom.select(t.id)
        fitFrame()
        bindCamera()
        drawBars()
    }

    /** The front camera has no flash of its own: "on" lights the screen instead. */
    private fun captureFlash() = when (flashMode) {
        "on" -> if (engine.front && prefs.screenFlash) ImageCapture.FLASH_MODE_SCREEN else ImageCapture.FLASH_MODE_ON
        "off" -> ImageCapture.FLASH_MODE_OFF
        else -> ImageCapture.FLASH_MODE_AUTO
    }

    private fun cycleFlash() {
        flashMode = when (flashMode) { "auto" -> "on"; "on" -> "off"; else -> "auto" }
        engine.setFlash(captureFlash())
        setupScreenFlash()
        if (tab == Tab.VIDEO) engine.setTorch(flashMode == "on")
        saveQuick()
        drawBars()
        announce(getString(R.string.cam_flash_is, flashName()))
    }

    private fun cycleTimer() {
        timerSeconds = when (timerSeconds) { 0 -> 3; 3 -> 10; else -> 0 }
        saveQuick()
        drawBars()
        announce(if (timerSeconds > 0) getString(R.string.cam_timer_is, timerSeconds) else getString(R.string.cam_timer_off))
    }

    private fun cycleShape() {
        val list = listOf(Shape.FULL, Shape.RATIO_4_3, Shape.RATIO_16_9, Shape.SQUARE)
        setShape(list[(list.indexOf(shape) + 1) % list.size])
    }

    private fun setShape(s: Shape) {
        shape = s
        saveQuick()
        fitFrame()
        drawBars()
        announce(getString(R.string.cam_shape_is, shapeName(shape)))
    }

    private fun cycleProcessing() {
        val list = Processing.entries.filter { it in Processing.AVAILABLE }
        val now = Processing.effective(prefs.processing)
        prefs.processing = list[(list.indexOf(now) + 1) % list.size]
        drawBars()
        announce(getString(R.string.cam_processing_is, processingName(prefs.processing)))
    }

    private fun flipCamera() {
        if (run != null) return
        if (tab == Tab.SCAN) { engine.setTorch(!engine.torch); return }
        if (recording) return
        engine.front = !engine.front
        engine.setZoom(1f)
        engine.lensId = null
        lensZoom = 1f
        findPhoneModes()
        bindCamera()
    }

    /** A zoom button: a phone with separate cameras for each lens gets that camera; otherwise the zoom ratio does it. */
    private fun zoomTo(z: Float) {
        val mainId = caps.lenses.firstOrNull { it.kind == LensKind.MAIN }?.id
        val lens = caps.lenses.firstOrNull { it.kind != LensKind.FRONT && it.kind != LensKind.MACRO && abs(it.zoom - z) < 0.01f }
        if (lens != null && lens.id != mainId && prefs.switchLenses) {
            lensZoom = z
            engine.lensId = lens.id
            engine.setZoom(1f)
            bindCamera()
        } else {
            val wasSeparate = engine.lensId != null
            engine.lensId = null
            engine.setZoom(z)
            if (wasSeparate) bindCamera()
        }
        drawZoom()
    }

    /** The zoom the buttons show as selected. */
    private var lensZoom = 1f
    private fun shownZoom() = if (engine.lensId != null) lensZoom * engine.zoom else engine.zoom

    // hold the lens buttons and slide: smooth zoom across every lens the phone has, then digital
    private var holdStartZoom = 1f

    private fun holdZoom() {
        holdStartZoom = shownZoom()
        zoomReadout.text = Lenses.label(holdStartZoom, true)
        zoomReadout.visibility = View.VISIBLE
    }

    private fun dragZoom(dx: Float) {
        val (lo, hi) = engine.zoomRange()
        val mainId = caps.lenses.firstOrNull { it.kind == LensKind.MAIN }?.id
        val sep = if (prefs.switchLenses) caps.lenses.filter { (it.kind == LensKind.ULTRA_WIDE || it.kind == LensKind.TELEPHOTO) && it.id != mainId } else emptyList()
        val widest = minOf(if (engine.lensId == null) lo else lensZoom * lo, sep.minOfOrNull { it.zoom } ?: 1f)
        val longest = (if (engine.lensId == null) hi else lensZoom * hi).coerceAtLeast(sep.maxOfOrNull { it.zoom } ?: 1f)
        // 90 dp of slide doubles the zoom
        val target = (holdStartZoom * Math.pow(2.0, (dx / dp(90)).toDouble()).toFloat()).coerceIn(widest, maxOf(widest, longest))
        setTotalZoom(target, sep)
        zoomReadout.text = Lenses.label(shownZoom(), true)
    }

    /** Zoom to this much overall: the longest real lens that reaches it does the first part, the rest is digital. */
    private fun setTotalZoom(t: Float, separate: List<Lens>) {
        val pool = separate.map { it.id to it.zoom } + (null to 1f)
        val pick = pool.filter { it.second <= t + 0.001f }.maxByOrNull { it.second } ?: pool.minByOrNull { it.second } ?: (null to 1f)
        val changed = engine.lensId != pick.first
        engine.lensId = pick.first
        lensZoom = pick.second
        engine.setZoom(t / pick.second)
        if (changed) bindCamera()
    }

    private fun announce(text: String) { stage.announceForAccessibility(text) }

    // ---------------------------------------------------------------- touch: focus, pinch, swipes

    @SuppressLint("ClickableViewAccessibility")
    private fun stageTouch(): View.OnTouchListener {
        val scale = ScaleGestureDetector(this, object : ScaleGestureDetector.SimpleOnScaleGestureListener() {
            override fun onScale(d: ScaleGestureDetector): Boolean {
                val (lo, hi) = engine.zoomRange()
                if (engine.lensId == null) engine.setZoom((engine.zoom * d.scaleFactor).coerceIn(lo, hi))
                else engine.setZoom((engine.zoom * d.scaleFactor).coerceIn(1f, hi))
                drawZoom()
                return true
            }
        })
        val gestures = GestureDetector(this, object : GestureDetector.SimpleOnGestureListener() {
            override fun onDown(e: MotionEvent) = true
            override fun onSingleTapUp(e: MotionEvent): Boolean {
                if (sheet != null) { closeSheet(); return true }
                if (tab == Tab.SCAN && scanner?.tapped(e.x, e.y) == true) return true
                val fx = e.x - frame.left
                val fy = e.y - frame.top
                if (fx in 0f..frame.width.toFloat() && fy in 0f..frame.height.toFloat()) {
                    engine.focus(fx, fy)
                    focusRing.showAt(fx, fy, accent)
                    pro?.afterTap()
                }
                return true
            }
            override fun onDoubleTap(e: MotionEvent): Boolean {
                if (prefs.doubleTapFlip && !recording && tab != Tab.SCAN) flipCamera()
                return true
            }
            override fun onFling(e1: MotionEvent?, e2: MotionEvent, vx: Float, vy: Float): Boolean {
                if (e1 == null) return false
                val dx = e2.x - e1.x
                val dy = e2.y - e1.y
                if (abs(dy) > abs(dx) && dy < -dp(60) && !secure) { openSheet(); return true }
                if (abs(dx) > abs(dy) && abs(dx) > dp(80) && !recording && !org.plentysoftware.theme.PlentyTheme.noSwiping(this@MainActivity)) {
                    val names = modeCount()
                    if (names > 1) { stepMode(if (dx < 0) 1 else -1); return true }
                }
                return false
            }
        })
        return View.OnTouchListener { _, ev ->
            scale.onTouchEvent(ev)
            if (!scale.isInProgress) gestures.onTouchEvent(ev)
            true
        }
    }

    private fun modeCount() = when (tab) { Tab.PHOTO -> PhotoModes.available(this, prefs, caps).size; Tab.VIDEO -> VideoModes.available(caps).size; Tab.SCAN -> ScanScreen.MODES.size; Tab.PRO -> 2 }

    private fun stepMode(by: Int) {
        val n = modeCount()
        val cur = when (tab) {
            Tab.PHOTO -> PhotoModes.available(this, prefs, caps).indexOf(photoMode)
            Tab.VIDEO -> VideoModes.available(caps).indexOf(videoMode)
            Tab.SCAN -> ScanScreen.MODES.indexOfFirst { it.first == prefs.scanMode }
            Tab.PRO -> if (proVideo()) 1 else 0
        }
        val next = (cur + by).coerceIn(0, n - 1)
        if (next != cur) pickMode(next)
    }

    // ---------------------------------------------------------------- the shutter

    @SuppressLint("ClickableViewAccessibility")
    private fun shutterTouch(): View.OnTouchListener {
        var downAt = 0L
        val holdBurst = Runnable {
            if (tab == Tab.PHOTO && prefs.holdForBurst && photoMode == PhotoMode.PHOTO && !counting && engine.canTakePhoto()) beginBurst()
        }
        return View.OnTouchListener { v, ev ->
            when (ev.actionMasked) {
                MotionEvent.ACTION_DOWN -> { downAt = System.currentTimeMillis(); v.isPressed = true; holdingShutter = true; handler.postDelayed(holdBurst, 450) }
                MotionEvent.ACTION_UP -> {
                    v.isPressed = false
                    holdingShutter = false
                    handler.removeCallbacks(holdBurst)
                    if (burst != null) endBurst() else if (System.currentTimeMillis() - downAt < 450) { v.performClick(); onShutter() }
                }
                MotionEvent.ACTION_CANCEL -> { v.isPressed = false; holdingShutter = false; handler.removeCallbacks(holdBurst); if (burst != null) endBurst() }
            }
            true
        }
    }

    /** The shutter, from the button, a volume key or a Bluetooth button. */
    fun onShutter() {
        if (!started) return
        if (run != null) { run?.stop(); return }
        if (counting) { cancelCountdown(); return }
        when (tab) {
            Tab.VIDEO -> if (videoMode == VideoMode.TIME_LAPSE) startLapse() else if (videoMode == VideoMode.SLOW_MOTION) toggleSlow() else if (recording) stopRecording() else startRecording()
            Tab.SCAN -> scanner?.shutter(engine)
            else -> if (timerSeconds > 0 && !(tab == Tab.PRO && proVideo())) startCountdown(timerSeconds) else if (tab == Tab.PRO && proVideo()) { if (recording) stopRecording() else startRecording() } else takePhoto()
        }
    }

    private fun startCountdown(seconds: Int) {
        counting = true
        var left = seconds
        countdown.visibility = View.VISIBLE
        val tick = object : Runnable {
            override fun run() {
                if (!counting) return
                if (left <= 0) { countdown.visibility = View.GONE; counting = false; takePhoto(); return }
                countdown.text = left.toString()
                if (left <= 3) countdown.announceForAccessibility(left.toString())
                left--
                handler.postDelayed(this, 1000)
            }
        }
        tick.run()
    }

    private fun cancelCountdown() {
        counting = false
        if (::countdown.isInitialized) countdown.visibility = View.GONE
    }

    private fun cacheFile(prefix: String) = File(cacheDir, prefix + System.nanoTime() + ".jpg")

    private fun takePhoto() {
        if (!engine.canTakePhoto()) { toast(R.string.cam_cant_take_here); return }
        if (tab == Tab.PHOTO && photoMode == PhotoMode.PANORAMA) { startPano(); return }
        if (tab == Tab.PHOTO && (photoMode == PhotoMode.ASTRO || photoMode == PhotoMode.LONG_EXPOSURE)) { startStack(); return }
        val level = currentLevel()
        val name = Storage.fileName("IMG", if (prefs.photoFormat == "heic" && !secure && requested != "image") "heic" else "jpg")
        if ((level == Processing.MEDIUM || level == Processing.HEAVY) && !engine.ultraHdr && !secure && requested != "image" && tab == Tab.PHOTO) {
            if (shutterSoundOn()) sounds.shutter()
            run = MergeRun(this, engine, runUi, prefs.mirrorSelfies, level, jpegQuality(), name, prefs.keepOriginal)
            drawBars()
            return
        }
        val file = cacheFile("shot_")
        val rawFile = if (engine.rawActive && !secure && requested != "image") File(cacheDir, "raw_" + System.nanoTime() + ".dng") else null
        val where = if (locationOn) Where.lastKnown(this) else null
        if (shutterSoundOn()) sounds.shutter()
        flashShutter()
        val pxMp = lastMegapixels
        val takenShape = shape
        engine.takePhoto(file, prefs.mirrorSelfies, where, object : CameraEngine.PhotoResult {
            override fun saved() {
                runOnUiThread { lastShape = takenShape }
                if (requested == "image") { runOnUiThread { deliverRequested(file) }; return }
                if (secure) { Pictures.enqueue(this@MainActivity, Pictures.Job(file, level, name, jpegQuality(), prefs.keepOriginal, asIs = engine.ultraHdr)) { s -> if (s != null) SecureSession.add(this@MainActivity, s.uri) }; return }
                Pictures.enqueue(this@MainActivity, Pictures.Job(file, level, name, jpegQuality(), prefs.keepOriginal, rawTemp = rawFile, asIs = engine.ultraHdr))
            }
            override fun failed(message: String) { file.delete(); rawFile?.delete(); runOnUiThread { toast(R.string.cam_photo_failed) } }
        }, rawFile)
    }

    // ---------------------------------------------------------------- Long exposure, Astro and Time-lapse

    private val runUi = object : SequenceRun.Ui {
        override fun progress(text: String) { runOnUiThread { status.visibility = View.VISIBLE; status.text = text } }
        override fun ended(saving: Boolean) { runOnUiThread { run = null; status.visibility = View.GONE; if (saving) toast(R.string.cam_seq_saving); drawBars() } }
        override fun failed() { runOnUiThread { run = null; status.visibility = View.GONE; toast(R.string.cam_seq_failed); drawBars() } }
    }

    private fun startStack() {
        val astro = photoMode == PhotoMode.ASTRO
        val choice = SeqPlan.LONG[longChoice]
        val kind = if (astro) StackKind.AVERAGE else choice.kind
        val seconds = if (astro) SeqPlan.astroSeconds(SeqPlan.ASTRO[astroChoice]) else choice.seconds
        if (shutterSoundOn()) sounds.shutter()
        run = SequenceRun.stack(this, engine, runUi, prefs.mirrorSelfies, kind, seconds, astro, jpegQuality())
        drawBars()
    }

    private fun startPano() {
        run = PanoramaRun(this, engine, runUi, prefs.mirrorSelfies, engine.fieldOfView(), jpegQuality())
        if (run != null && shutterSoundOn()) sounds.shutter()
        drawBars()
    }

    // ---- Slow motion

    private fun openSlow() {
        engine.release()
        previewView.visibility = View.GONE
        slowView.visibility = View.VISIBLE
        val id = caps.lenses.firstOrNull { it.kind == LensKind.MAIN }?.id ?: "0"
        val manager = getSystemService(CAMERA_SERVICE) as android.hardware.camera2.CameraManager
        val fps = SlowMotion.bestFps(manager, id, prefs.slowMotionFps)
        if (fps == 0) { toast(R.string.cam_slow_failed); leaveSlow(); return }
        slowFps = fps
        val s = SlowMotion(this, slowView, id, fps, object : SlowMotion.Callback {
            override fun ready() { drawBars() }
            override fun failed() { runOnUiThread { toast(R.string.cam_slow_failed); leaveSlow() } }
        })
        slow = s
        s.size?.let { sz ->
            val lp = slowView.layoutParams as FrameLayout.LayoutParams
            lp.width = frame.width.coerceAtLeast(1)
            lp.height = (lp.width.toFloat() * sz.width / sz.height).toInt()
            lp.gravity = Gravity.CENTER
            slowView.layoutParams = lp
        }
        s.open()
    }

    private fun closeSlow() {
        slow?.close()
        slow = null
        slowRecording = false
        if (::slowView.isInitialized) slowView.visibility = View.GONE
        previewView.visibility = View.VISIBLE
    }

    /** Slow motion couldn't open here: back to ordinary video. */
    private fun leaveSlow() {
        closeSlow()
        videoMode = VideoMode.VIDEO
        bindCamera()
    }

    private fun toggleSlow() {
        val s = slow ?: return
        if (slowRecording) { stopSlow(reopen = true); return }
        if (s.start()) { slowRecording = true; slowStart = System.currentTimeMillis(); if (shutterSoundOn() || soundOn) sounds.start(); drawBars(); tickSlow() } else toast(R.string.cam_cant_record)
    }

    private fun tickSlow() {
        if (!slowRecording) return
        status.visibility = View.VISIBLE
        status.text = "● " + Clock.length(System.currentTimeMillis() - slowStart) + " · " + slowFps / 30 + "×"
        handler.postDelayed({ tickSlow() }, 500)
    }

    private fun stopSlow(reopen: Boolean) {
        val s = slow ?: return
        slowRecording = false
        status.visibility = View.GONE
        if (shutterSoundOn() || soundOn) sounds.stop()
        val raw = s.stop()
        val factor = (slowFps / 30).coerceAtLeast(1)
        val app = applicationContext
        if (raw != null) {
            toast(R.string.cam_seq_saving)
            val name = Storage.fileName("VID", "mp4").replace(".mp4", "_SLOW.mp4")
            Pictures.enqueueWork {
                val slowed = File(app.cacheDir, "slowed_" + System.nanoTime() + ".mp4")
                try {
                    // slowed down to play at 30 pictures a second; if that fails the recording is kept as it was filmed
                    if (SlowMotion.slowDown(raw, slowed, factor)) Pictures.store(app, slowed, name) else Pictures.store(app, raw, name)
                } finally {
                    raw.delete()
                    slowed.delete()
                }
            }
        }
        s.close()
        slow = null
        if (reopen) bindCamera() else closeSlow()
    }

    private fun startLapse() {
        if (!engine.canTakePhoto()) { toast(R.string.cam_cant_take_here); return }
        if (shutterSoundOn()) sounds.start()
        run = SequenceRun.lapse(this, engine, runUi, prefs.mirrorSelfies, SeqPlan.lapseIntervalMs(SeqPlan.LAPSE[lapseChoice], prefs.timeLapseDefault), SeqPlan.lapseSpeed(SeqPlan.LAPSE[lapseChoice], prefs.timeLapseDefault))
        drawBars()
    }

    /** The words on the option chip for the mode that's open, or null when the mode has no choices. */
    private fun optionLabel(): String? = when {
        tab == Tab.PHOTO && photoMode == PhotoMode.LONG_EXPOSURE -> {
            val c = SeqPlan.LONG[longChoice]
            getString(if (c.kind == StackKind.AVERAGE) R.string.cam_long_smooth else R.string.cam_long_trails) + " · " + c.seconds + " s"
        }
        tab == Tab.PHOTO && photoMode == PhotoMode.ASTRO -> SeqPlan.ASTRO[astroChoice].let { if (it == 0) getString(R.string.cam_option_auto) else "$it min" }
        tab == Tab.VIDEO && videoMode == VideoMode.TIME_LAPSE -> SeqPlan.LAPSE[lapseChoice].let {
            when (it) { "auto" -> getString(R.string.cam_option_auto); "walk" -> getString(R.string.cam_option_walking); else -> "×$it" }
        }
        else -> null
    }

    private fun cycleOption() {
        if (run != null) return
        when {
            tab == Tab.PHOTO && photoMode == PhotoMode.LONG_EXPOSURE -> longChoice = SeqPlan.next(SeqPlan.LONG, longChoice)
            tab == Tab.PHOTO && photoMode == PhotoMode.ASTRO -> astroChoice = SeqPlan.next(SeqPlan.ASTRO, astroChoice)
            tab == Tab.VIDEO && videoMode == VideoMode.TIME_LAPSE -> lapseChoice = SeqPlan.next(SeqPlan.LAPSE, lapseChoice)
        }
        drawBars()
        optionLabel()?.let { announce(it) }
    }

    private fun jpegQuality() = when (prefs.photoQuality) { 1 -> 82; 2 -> 92; else -> 98 }

    private fun shutterSoundOn() = soundOn || ShutterLaw.required(this)

    private fun flashShutter() {
        if (PlentyTheme.reduceMotion(this)) return
        frame.animate().cancel()
        frame.alpha = 0.5f
        frame.animate().alpha(1f).setDuration(140).start()
    }

    private fun beginBurst() {
        burst = ArrayList()
        burstStamp = SimpleDateFormat("yyyyMMdd_HHmmss", Locale.US).format(Date())
        if (!shutterSoundOn()) { /* quiet while the burst runs */ }
        shootBurstFrame()
    }

    private fun shootBurstFrame() {
        val list = burst ?: return
        if (!holdingShutter || list.size >= BURST_MAX) { if (list.size >= BURST_MAX) endBurst(); return }
        val file = cacheFile("burst_")
        engine.takePhoto(file, prefs.mirrorSelfies, if (locationOn) Where.lastKnown(this) else null, object : CameraEngine.PhotoResult {
            override fun saved() { runOnUiThread { burst?.add(file); if (shutterSoundOn() && list.size == 1) sounds.shutter(); status.visibility = View.VISIBLE; status.text = getString(R.string.cam_burst_count, list.size); shootBurstFrame() } }
            override fun failed(message: String) { file.delete(); runOnUiThread { endBurst() } }
        })
    }

    private fun endBurst() {
        val list = burst ?: return
        burst = null
        status.visibility = View.GONE
        if (list.isEmpty()) return
        if (list.size == 1) {
            Pictures.enqueue(this, Pictures.Job(list[0], currentLevel(), Storage.fileName("IMG", "jpg"), jpegQuality(), prefs.keepOriginal))
        } else {
            Pictures.enqueueBurst(this, list, currentLevel(), jpegQuality(), prefs.keepOriginal, burstStamp)
        }
        flashShutter()
    }

    // ---------------------------------------------------------------- video

    private fun startRecording() {
        if (prefs.microphone.isNotEmpty() && ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED) {
            askMic.launch(Manifest.permission.RECORD_AUDIO)
            return
        }
        startRecordingNow()
    }

    private fun startRecordingNow() {
        if (recording) return
        val audio = ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED
        val name = Storage.fileName("VID", "mp4")
        val writer = try { Storage.open(this, name, "video/mp4") } catch (_: Exception) { toast(R.string.cam_cant_save); return }
        videoWriter = writer
        val ok = engine.startVideo(writer, audio) { e ->
            when (e) {
                is VideoRecordEvent.Start -> { recording = true; paused = false; recordingStart = System.currentTimeMillis(); if (shutterSoundOn() || soundOn) sounds.start(); drawBars(); tickRecording() }
                is VideoRecordEvent.Finalize -> finishRecording(e)
                else -> {}
            }
        }
        if (!ok) { writer.abandon(); videoWriter = null; toast(R.string.cam_cant_record) }
    }

    private fun tickRecording() {
        if (!recording) return
        status.visibility = View.VISIBLE
        status.text = (if (paused) getString(R.string.cam_paused) + "  " else "● ") + Clock.length(System.currentTimeMillis() - recordingStart)
        handler.postDelayed({ tickRecording() }, 500)
    }

    private fun stopRecording() {
        engine.stopVideo()
    }

    private fun finishRecording(e: VideoRecordEvent.Finalize) {
        recording = false
        status.visibility = View.GONE
        if (soundOn || ShutterLaw.required(this)) sounds.stop()
        val w = videoWriter
        videoWriter = null
        if (e.hasError() && e.error != VideoRecordEvent.Finalize.ERROR_NO_VALID_DATA && e.error != VideoRecordEvent.Finalize.ERROR_DURATION_LIMIT_REACHED) {
            w?.abandon()
            toast(R.string.cam_video_failed)
        } else if (w != null) {
            val saved = try { w.finish() } catch (_: Exception) { null }
            if (saved != null) {
                if (secure) SecureSession.add(this, saved.uri)
                lastSaved = saved
                if (requested == "video") deliverVideo(saved)
                refreshThumbnail()
            }
        }
        drawBars()
    }

    private fun pauseOrResume() {
        if (!recording) return
        if (paused) { engine.resumeVideo(); paused = false } else { engine.pauseVideo(); paused = true }
    }

    // ---------------------------------------------------------------- answering another app

    private fun deliverRequested(file: File) {
        val out = requestedOutput?.takeIf { it.scheme == "content" }
        try {
            if (requestedOutput != null && out == null) throw SecurityException("only a content address can be written to")
            if (out != null) {
                contentResolver.openOutputStream(out, "w")?.use { o -> file.inputStream().use { it.copyTo(o) } }
                setResult(RESULT_OK)
            } else {
                // no place given: a small picture comes back inside the answer
                val bmp = android.graphics.BitmapFactory.decodeFile(file.absolutePath, android.graphics.BitmapFactory.Options().apply { inSampleSize = 4 })
                setResult(RESULT_OK, Intent().putExtra("data", bmp))
            }
        } catch (_: Exception) {
            setResult(RESULT_CANCELED)
        }
        file.delete()
        finish()
    }

    private fun deliverVideo(saved: Storage.Saved) {
        val out = requestedOutput?.takeIf { it.scheme == "content" }
        try {
            if (requestedOutput != null && out == null) throw SecurityException("only a content address can be written to")
            if (out != null) {
                contentResolver.openOutputStream(out, "w")?.use { o -> contentResolver.openInputStream(saved.uri)?.use { it.copyTo(o) } }
                contentResolver.delete(saved.uri, null, null)
                setResult(RESULT_OK)
            } else setResult(RESULT_OK, Intent().setData(saved.uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION))
        } catch (_: Exception) {
            setResult(RESULT_CANCELED)
        }
        finish()
    }

    // ---------------------------------------------------------------- keys

    override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean {
        val shutterKey = keyCode == KeyEvent.KEYCODE_CAMERA || keyCode == KeyEvent.KEYCODE_HEADSETHOOK
        val volume = keyCode == KeyEvent.KEYCODE_VOLUME_UP || keyCode == KeyEvent.KEYCODE_VOLUME_DOWN
        if (event.repeatCount == 0) {
            if (shutterKey && prefs.bluetoothShutter) { onShutter(); return true }
            if (volume) when (prefs.volumeKeys) {
                "shutter" -> { onShutter(); return true }
                "zoom" -> {
                    val (lo, hi) = engine.zoomRange()
                    engine.setZoom((engine.zoom * (if (keyCode == KeyEvent.KEYCODE_VOLUME_UP) 1.25f else 0.8f)).coerceIn(lo, hi))
                    drawZoom()
                    return true
                }
            }
        } else if (volume && prefs.volumeKeys != "off") return true
        return super.onKeyDown(keyCode, event)
    }

    // ---------------------------------------------------------------- the last picture and Just taken

    private fun listenToPictures() {
        Pictures.listener = object : Pictures.Listener {
            override fun waiting(count: Int) = runOnUiThread { drawCount(count); drawBars() }
            override fun saved(saved: Storage.Saved) = runOnUiThread { lastSaved = saved; lastMegapixels = 0f; showThumb(saved) }
        }
        drawCount(Pictures.pending())
    }

    private fun drawCount(n: Int) {
        thumbCount.visibility = if (n > 0) View.VISIBLE else View.GONE
        thumbCount.text = n.toString()
        thumbCount.background = PlentyUi.rounded(this, accent, 10)
        thumbCount.setTextColor(PlentyTheme.onColor(accent))
        thumbCount.contentDescription = resources.getQuantityString(R.plurals.cam_processing_count, n, n)
        thumbCount.importantForAccessibility = if (n > 0) View.IMPORTANT_FOR_ACCESSIBILITY_YES else View.IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    private fun refreshThumbnail() {
        if (secure) { SecureSession.last(this)?.let { showThumb(Storage.Saved(it, "", "image/jpeg", 0)) }; return }
        Thread { val s = lastSaved ?: Storage.latest(this); runOnUiThread { if (s != null) { lastSaved = s; showThumb(s) } } }.start()
    }

    private fun showThumb(s: Storage.Saved) {
        Thread {
            val bmp = Bitmaps.load(this, s.uri, 256)
            runOnUiThread { if (bmp != null) thumb.setImageBitmap(bmp) else thumb.setImageResource(R.drawable.cam_ic_gallery) }
        }.start()
    }

    private fun openLast() {
        val s = lastSaved
        if (secure) { startActivity(Intent(this, SessionViewerActivity::class.java)); return }
        if (s == null) { openGallery(null); return }
        openSheet(justTaken = true)
    }

    private fun openGallery(uri: Uri?) {
        val packages = listOf("org.plentysoftware.gallery", "org.plentysoftware.gallery.debug")
        val pkg = packages.firstOrNull { try { packageManager.getPackageInfo(it, 0); true } catch (_: Exception) { false } }
        val i = if (uri != null) Intent(Intent.ACTION_VIEW).setDataAndType(uri, lastSaved?.mime ?: "image/*").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        else Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_APP_GALLERY).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        if (pkg != null) i.setPackage(pkg)
        try { startActivity(i) } catch (_: Exception) { toast(R.string.cam_no_gallery) }
    }

    // ---------------------------------------------------------------- sheets

    private fun openSheet(justTaken: Boolean = false) {
        closeSheet()
        val s = if (justTaken) JustTaken.build(this, lastSaved ?: return, lastShape, prefs, accent, ::closeSheet, ::openGallery, ::refreshAfterDelete)
        else QuickSettings.build(this, accent, QuickSettings.State(shape, timerSeconds, gridOn, levelOn, locationOn, soundOn, rawOn, prefs.volumeKeys), object : QuickSettings.Actions {
            override fun shape(s: Shape) { setShape(s) }
            override fun timer(seconds: Int) { timerSeconds = seconds; saveQuick(); drawBars() }
            override fun grid(on: Boolean) { gridOn = on; saveQuick(); drawBars() }
            override fun level(on: Boolean) { levelOn = on; saveQuick(); drawBars() }
            override fun location(on: Boolean) {
                if (on && !Where.allowed(this@MainActivity)) askLocation.launch(arrayOf(Manifest.permission.ACCESS_FINE_LOCATION, Manifest.permission.ACCESS_COARSE_LOCATION))
                else { locationOn = on; saveQuick(); drawBars() }
            }
            override fun sound(on: Boolean) { soundOn = on; saveQuick(); drawBars() }
            override fun volumeKeys(v: String) { prefs.volumeKeys = v }
            override fun raw(on: Boolean) { rawOn = on }
            override fun allSettings() { closeSheet(); startActivity(Intent(this@MainActivity, CameraSettingsActivity::class.java)) }
            override fun close() { closeSheet() }
        }, caps, ::dp)
        sheet = s
        root.addView(s, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM))
        s.translationY = dp(300).toFloat()
        s.animate().translationY(0f).setDuration(if (PlentyTheme.reduceMotion(this)) 0 else 180).start()
    }

    private fun closeSheet() {
        sheet?.let { root.removeView(it) }
        sheet = null
    }

    private fun refreshAfterDelete() {
        lastSaved = null
        thumb.setImageDrawable(null)
        refreshThumbnail()
    }

    override fun onBackPressed() {
        if (sheet != null) { closeSheet(); return }
        if (scanCard != null) { showScanCard(null); scanner?.resume(); return }
        @Suppress("DEPRECATION") super.onBackPressed()
    }

    companion object {
        const val SCAN_ACTION = "org.plentysoftware.camera.SCAN"
        const val BURST_MAX = 20
    }
}
