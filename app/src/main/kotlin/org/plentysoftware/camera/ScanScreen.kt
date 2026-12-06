package org.plentysoftware.camera

import android.app.Activity
import android.content.ClipData
import android.content.ClipDescription
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.Typeface
import android.net.Uri
import android.os.Build
import android.os.PersistableBundle
import android.provider.CalendarContract
import android.provider.Settings
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.TextView
import org.fossify.commons.extensions.getTextSize
import org.fossify.commons.extensions.toast
import org.plentysoftware.share.PlentyFileProvider
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import java.io.File

/**
 * The Scan tab. Codes are read live from the picture, on this phone, and each kind of code gets the sensible next step
 * (and never opens anything by itself unless that's turned on and the link checks out). Pages are found, straightened and
 * cleaned, and made into a PDF. Text is read from a picture with Tesseract. Nothing here uses the network.
 */
class ScanScreen(
    private val a: Activity,
    private val prefs: CameraPrefs,
    private val stage: FrameLayout,
    private val showCard: (View?) -> Unit,
    private val busy: (Boolean) -> Unit,
    private val pickFromPhoto: () -> Unit,
) {
    companion object {
        val MODES = listOf("auto" to R.string.cam_scan_auto, "codes" to R.string.cam_scan_codes, "documents" to R.string.cam_scan_documents, "text" to R.string.cam_scan_text)
        const val MAX_PAGES = 20
        private const val WALLET = "org.plentysoftware.wallet"
        private const val NOTES = "org.plentysoftware.notes"
    }

    private val dp = { v: Int -> PlentyUi.dp(a, v) }
    private val size get() = a.getTextSize()
    private val accent get() = PlentyTheme.buttonColor(a)
    private val sheet = Color.argb(245, 24, 24, 24)
    private val pages = ArrayList<Bitmap>()
    private var working = false
    private var cardUp = false
    private var fromPhotoButton: TextView? = null

    private val reader = CodeReader { found -> a.runOnUiThread { onCode(found) } }

    private fun mode() = prefs.scanMode
    private fun codesOn() = mode() == "auto" || mode() == "codes"

    fun analyser(): CodeReader {
        reader.enabled = codesOn() && !cardUp
        ensureButton()
        return reader
    }

    /** In Codes the picture is all there is, so no shutter. */
    fun hidesShutter() = mode() == "codes"

    fun modeChanged() {
        reader.enabled = codesOn() && !cardUp
        reader.forget()
        ensureButton()
        if (mode() != "documents") { /* the pages stay until they're saved or thrown away */ }
    }

    fun stop() {
        reader.enabled = false
        fromPhotoButton?.let { stage.removeView(it) }
        fromPhotoButton = null
    }

    fun resume() {
        cardUp = false
        reader.forget()
        reader.enabled = codesOn()
    }

    fun tapped(x: Float, y: Float) = false

    private fun ensureButton() {
        if (fromPhotoButton != null) return
        val b = TextView(a).apply {
            text = a.getString(R.string.cam_scan_from_photo)
            setTextColor(Color.WHITE)
            gravity = Gravity.CENTER
            minHeight = dp(48)
            setPadding(dp(16), 0, dp(16), 0)
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size * 0.9f)
            background = PlentyUi.rounded(a, Color.argb(150, 0, 0, 0), 24)
            isClickable = true
            setOnClickListener { pickFromPhoto() }
        }
        fromPhotoButton = b
        stage.addView(b, FrameLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT, Gravity.BOTTOM or Gravity.START).apply { setMargins(dp(12), 0, 0, dp(12)) })
    }

    // ---------------------------------------------------------------- taking and reading

    /** The shutter on the Scan tab (not in Codes). */
    fun shutter(engine: CameraEngine) {
        if (working || !engine.canTakePhoto()) return
        working = true
        busy(true)
        val file = File(a.cacheDir, "scan_" + System.nanoTime() + ".jpg")
        engine.takePhoto(file, false, null, object : CameraEngine.PhotoResult {
            override fun saved() { Thread { val bmp = Bitmaps.load(a, Uri.fromFile(file), 2800); file.delete(); finish(bmp) }.start() }
            override fun failed(message: String) { file.delete(); a.runOnUiThread { working = false; busy(false); a.toast(R.string.cam_photo_failed) } }
        })
    }

    fun fromPhoto(uri: Uri) {
        if (working) return
        working = true
        busy(true)
        Thread { finish(Bitmaps.load(a, uri, 2800)) }.start()
    }

    private fun finish(bmp: Bitmap?) {
        try {
            if (bmp == null) { a.runOnUiThread { a.toast(R.string.cam_scan_nothing) }; return }
            when (mode()) {
                "documents" -> addPage(bmp)
                "text" -> readText(bmp)
                "codes" -> readCode(bmp, fallbackToast = true)
                else -> if (!readCode(bmp, fallbackToast = false)) {
                    val (small, _) = PageScan.shrink(bmp)
                    if (PageScan.findPaper(PageScan.gray(small)) != null) addPage(bmp) else readText(bmp)
                }
            }
        } catch (_: Throwable) {
            a.runOnUiThread { a.toast(R.string.cam_scan_nothing) }
        } finally {
            a.runOnUiThread { working = false; busy(false) }
        }
    }

    private fun readCode(bmp: Bitmap, fallbackToast: Boolean): Boolean {
        val found = reader.read(bmp)
        if (found == null) { if (fallbackToast) a.runOnUiThread { a.toast(R.string.cam_scan_no_code) }; return false }
        a.runOnUiThread { onCode(found) }
        return true
    }

    private fun addPage(bmp: Bitmap) {
        val warped = PageScan.warp(bmp, PageScan.detect(bmp))
        val page = PageScan.apply(warped, PageScan.Look.AUTO)
        a.runOnUiThread {
            if (pages.size >= MAX_PAGES) { a.toast(R.string.cam_scan_max_pages); return@runOnUiThread }
            pages.add(page)
            pageCard()
        }
    }

    private fun readText(bmp: Bitmap) {
        val text = TextScan.tidy(TextScan.read(a, bmp).text).trim()
        a.runOnUiThread {
            if (text.isEmpty()) { a.toast(R.string.cam_scan_no_text); return@runOnUiThread }
            card(a.getString(R.string.cam_kind_text), text, 8, listOf(
                a.getString(R.string.cam_copy) to { copy(text, false) },
                a.getString(R.string.cam_share) to { shareText(text) },
            ) + (if (JustTaken.installed(a, NOTES) || JustTaken.installed(a, "$NOTES.debug")) listOf(a.getString(R.string.cam_send_to_notes) to { sendText(text, if (JustTaken.installed(a, NOTES)) NOTES else "$NOTES.debug") }) else emptyList()))
        }
    }

    // ---------------------------------------------------------------- pages

    private fun pageCard() {
        val n = pages.size
        card(a.resources.getQuantityString(R.plurals.cam_pages, n, n), a.getString(R.string.cam_pages_body), 3, listOf(
            a.getString(R.string.cam_save_pdf) to { savePdf() },
            a.getString(R.string.cam_add_page) to { dismiss() },
            a.getString(R.string.cam_start_again) to { pages.clear(); dismiss() },
        ))
    }

    private fun savePdf() {
        if (pages.isEmpty()) return
        busy(true)
        val copy = ArrayList(pages)
        Thread {
            val saved = try {
                val w = Storage.openDocument(a, Storage.fileName("SCAN", "pdf"))
                try { PdfOut.write(copy, w.stream()); w.finish() } catch (e: Exception) { w.abandon(); throw e }
            } catch (_: Exception) { null }
            a.runOnUiThread {
                busy(false)
                if (saved == null) { a.toast(R.string.cam_cant_save); return@runOnUiThread }
                pages.clear()
                card(a.getString(R.string.cam_pdf_saved), a.getString(R.string.cam_pdf_saved_body, saved.name), 2, listOf(
                    a.getString(R.string.cam_open) to { openPdf(saved) },
                    a.getString(R.string.cam_share) to { sharePdf(saved) },
                    a.getString(R.string.cam_done) to { dismiss() },
                ))
            }
        }.start()
    }

    private fun openPdf(saved: Storage.Saved) {
        try { a.startActivity(Intent(Intent.ACTION_VIEW).setDataAndType(saved.uri, "application/pdf").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)) } catch (_: Exception) { a.toast(R.string.cam_no_pdf_viewer) }
    }

    private fun sharePdf(saved: Storage.Saved) {
        val uri = JustTaken.shareCopy(a, saved, false) ?: return a.toast(R.string.cam_cant_share)
        val i = Intent(Intent.ACTION_SEND).setType("application/pdf").putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        i.clipData = ClipData.newRawUri("", uri)
        a.startActivity(Intent.createChooser(i, null))
    }

    // ---------------------------------------------------------------- what a code is for

    private fun onCode(f: CodeReader.Found) {
        if (cardUp) return
        val text = f.text
        val share = a.getString(R.string.cam_share) to { shareText(text) }
        val copyIt = a.getString(R.string.cam_copy) to { copy(text, false) }
        when (f.kind) {
            CodeKinds.Kind.LINK -> {
                val check = CodeKinds.checkLink(text)
                val warn = check?.warning?.let { warningText(it) }
                if (check != null && check.warning == null && check.secure && prefs.scanOpenLinks) { openLink(text); return }
                card(a.getString(R.string.cam_kind_link), (check?.host ?: text) + "\n" + text + (warn?.let { "\n\n$it" } ?: ""), 6, listOf(
                    a.getString(if (warn == null) R.string.cam_open else R.string.cam_open_anyway) to { openLink(text) }, copyIt, share,
                ))
            }
            CodeKinds.Kind.WIFI -> {
                val w = CodeKinds.parseWifi(text)
                if (w == null) { plain(f); return }
                val actions = ArrayList<Pair<String, () -> Unit>>()
                if (Build.VERSION.SDK_INT >= 30 && w.security.uppercase() != "WEP") actions.add(a.getString(R.string.cam_connect) to { connect(w) })
                if (w.password.isNotEmpty()) actions.add(a.getString(R.string.cam_copy_password) to { copy(w.password, true) })
                card(a.getString(R.string.cam_kind_wifi), w.name + (if (w.password.isNotEmpty()) "\n" + a.getString(R.string.cam_password_is, w.password) else ""), 4, actions)
            }
            CodeKinds.Kind.CONTACT -> card(a.getString(R.string.cam_kind_contact), contactSummary(text), 6, listOf(a.getString(R.string.cam_add_contact) to { addContact(text) }, copyIt))
            CodeKinds.Kind.EVENT -> {
                val e = CodeKinds.parseEvent(text)
                if (e == null) { plain(f); return }
                card(a.getString(R.string.cam_kind_event), e.title + (if (e.location.isNotEmpty()) "\n" + e.location else ""), 4, listOf(a.getString(R.string.cam_add_event) to { addEvent(e) }, copyIt))
            }
            CodeKinds.Kind.PLACE -> {
                val p = CodeKinds.parseGeo(text)
                if (p == null) { plain(f); return }
                card(a.getString(R.string.cam_kind_place), if (p.label.isNotEmpty()) p.label else "%.5f, %.5f".format(p.lat, p.lon), 3, listOf(a.getString(R.string.cam_show_on_map) to { showPlace(p) }, copyIt))
            }
            CodeKinds.Kind.EMAIL -> {
                val addr = text.removePrefix("mailto:").removePrefix("MAILTO:").substringBefore('?')
                card(a.getString(R.string.cam_kind_email), addr, 3, listOf(a.getString(R.string.cam_write_email) to { launch(Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:" + Uri.encode(addr)))) }, copyIt))
            }
            CodeKinds.Kind.PHONE -> {
                val num = text.removePrefix("tel:").removePrefix("TEL:").trim()
                card(a.getString(R.string.cam_kind_phone), num, 2, listOf(a.getString(R.string.cam_call) to { launch(Intent(Intent.ACTION_DIAL, Uri.parse("tel:" + Uri.encode(num)))) }, copyIt))
            }
            CodeKinds.Kind.TEXT_MESSAGE -> {
                val body = text.substringAfter(':').substringAfter(':', "")
                val num = text.substringAfter(':').substringBefore(':').substringBefore('?')
                card(a.getString(R.string.cam_kind_sms), num + (if (body.isNotEmpty()) "\n" + body else ""), 4, listOf(
                    a.getString(R.string.cam_write_message) to { launch(Intent(Intent.ACTION_SENDTO, Uri.parse("smsto:" + Uri.encode(num))).putExtra("sms_body", body)) }, copyIt))
            }
            CodeKinds.Kind.LOYALTY -> {
                val pkg = listOf(WALLET, "$WALLET.debug").firstOrNull { JustTaken.installed(a, it) }
                val actions = ArrayList<Pair<String, () -> Unit>>()
                if (pkg != null) actions.add(a.getString(R.string.cam_add_to_wallet) to { addToWallet(pkg, f) })
                actions.add(copyIt)
                card(a.getString(R.string.cam_kind_loyalty), CodeKinds.spaced(text) + "\n" + CodeKinds.formatName(f.format), 3, actions)
            }
            else -> plain(f)
        }
    }

    private fun plain(f: CodeReader.Found) = card(a.getString(R.string.cam_kind_text), f.text, 8, listOf(
        a.getString(R.string.cam_copy) to { copy(f.text, false) }, a.getString(R.string.cam_share) to { shareText(f.text) }))

    private fun warningText(w: CodeKinds.Warning) = a.getString(when (w) {
        CodeKinds.Warning.NOT_SECURE -> R.string.cam_warn_not_secure
        CodeKinds.Warning.ADDRESS_ONLY -> R.string.cam_warn_address_only
        CodeKinds.Warning.LOOKALIKE -> R.string.cam_warn_lookalike
        CodeKinds.Warning.SIGN_IN_IN_ADDRESS -> R.string.cam_warn_sign_in
        CodeKinds.Warning.TOO_LONG -> R.string.cam_warn_too_long
    })

    private fun contactSummary(vcard: String): String {
        fun field(n: String) = Regex("(?m)^$n[^:\\r\\n]*:(.*)$", RegexOption.IGNORE_CASE).find(vcard)?.groupValues?.get(1)?.trim().orEmpty()
        val name = field("FN").ifEmpty { field("N").replace(";", " ").trim() }
        return listOf(name, field("TEL"), field("EMAIL"), field("ORG")).filter { it.isNotBlank() }.joinToString("\n").ifBlank { vcard.take(200) }
    }

    // ---------------------------------------------------------------- doing it

    private fun launch(i: Intent) {
        try { a.startActivity(i) } catch (_: Exception) { a.toast(R.string.cam_nothing_to_open_with) }
    }

    private fun openLink(url: String) {
        val u = if (url.contains("://")) url else "https://$url"
        launch(Intent(Intent.ACTION_VIEW, Uri.parse(u)).addCategory(Intent.CATEGORY_BROWSABLE))
    }

    private fun connect(w: CodeKinds.Wifi) {
        if (Build.VERSION.SDK_INT < 30) return
        try {
            val b = android.net.wifi.WifiNetworkSuggestion.Builder().setSsid(w.name)
            if (w.hidden) b.setIsHiddenSsid(true)
            if (w.password.isNotEmpty() && w.security.uppercase() != "NOPASS") b.setWpa2Passphrase(w.password)
            val i = Intent(Settings.ACTION_WIFI_ADD_NETWORKS).putParcelableArrayListExtra(Settings.EXTRA_WIFI_NETWORK_LIST, arrayListOf(b.build()))
            a.startActivity(i)
        } catch (_: Exception) { a.toast(R.string.cam_cant_connect) }
    }

    private fun addContact(vcard: String) {
        try {
            val file = PlentyFileProvider.file(a, "contact.vcf")
            file.writeText(vcard)
            val i = Intent(Intent.ACTION_VIEW).setDataAndType(PlentyFileProvider.uri(a, file), "text/x-vcard").addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            a.startActivity(i)
        } catch (_: Exception) { a.toast(R.string.cam_nothing_to_open_with) }
    }

    private fun addEvent(e: CodeKinds.Event) {
        val i = Intent(Intent.ACTION_INSERT).setData(CalendarContract.Events.CONTENT_URI)
            .putExtra(CalendarContract.Events.TITLE, e.title).putExtra(CalendarContract.Events.EVENT_LOCATION, e.location)
        e.start?.let { i.putExtra(CalendarContract.EXTRA_EVENT_BEGIN_TIME, it) }
        e.end?.let { i.putExtra(CalendarContract.EXTRA_EVENT_END_TIME, it) }
        launch(i)
    }

    private fun showPlace(p: CodeKinds.Place) {
        val label = if (p.label.isNotEmpty()) "(" + Uri.encode(p.label) + ")" else ""
        launch(Intent(Intent.ACTION_VIEW, Uri.parse("geo:${p.lat},${p.lon}?q=${p.lat},${p.lon}$label")))
    }

    private fun addToWallet(pkg: String, f: CodeReader.Found) {
        val i = Intent(Intent.ACTION_SEND).setType("text/plain").setPackage(pkg)
            .putExtra(Intent.EXTRA_TEXT, f.text).putExtra("org.plentysoftware.BARCODE_FORMAT", f.format)
        launch(i)
    }

    private fun sendText(text: String, pkg: String) = launch(Intent(Intent.ACTION_SEND).setType("text/plain").setPackage(pkg).putExtra(Intent.EXTRA_TEXT, text))

    private fun shareText(text: String) = launch(Intent.createChooser(Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, text), null))

    /** To the clipboard; a password is marked so Android keeps it out of the clipboard preview. */
    private fun copy(text: String, secret: Boolean) {
        val cm = a.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        val clip = ClipData.newPlainText("", text)
        if (secret && Build.VERSION.SDK_INT >= 33) clip.description.extras = PersistableBundle().apply { putBoolean(ClipDescription.EXTRA_IS_SENSITIVE, true) }
        cm.setPrimaryClip(clip)
        if (Build.VERSION.SDK_INT < 33) a.toast(R.string.cam_copied)
    }

    // ---------------------------------------------------------------- the card

    private fun dismiss() {
        cardUp = false
        showCard(null)
        reader.forget()
        reader.enabled = codesOn()
    }

    private fun card(title: String, body: String, bodyLines: Int, actions: List<Pair<String, () -> Unit>>) {
        cardUp = true
        reader.enabled = false
        val readable = PlentyTheme.readableAccent(accent, sheet, true)
        val box = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(18), dp(16), dp(18), dp(10))
            background = PlentyUi.rounded(a, sheet, 24)
            isClickable = true
        }
        box.addView(TextView(a).apply { text = title; setTextColor(readable); setTypeface(typeface, Typeface.BOLD); setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size * 0.9f) })
        box.addView(TextView(a).apply {
            text = body
            setTextColor(Color.WHITE)
            maxLines = bodyLines
            ellipsize = android.text.TextUtils.TruncateAt.END
            setTextIsSelectable(false)
            setPadding(0, dp(6), 0, dp(10))
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size)
        })
        val row = LinearLayout(a).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.END }
        actions.forEachIndexed { i, (label, run) ->
            val primary = i == 0
            row.addView(TextView(a).apply {
                text = label
                gravity = Gravity.CENTER
                minHeight = dp(48)
                setPadding(dp(14), 0, dp(14), 0)
                setTextColor(if (primary) PlentyTheme.onColor(accent) else readable)
                setTypeface(typeface, Typeface.BOLD)
                setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size)
                if (primary) background = PlentyUi.rounded(a, accent, 24)
                isClickable = true
                setOnClickListener { run() }
            }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = dp(6) })
        }
        box.addView(android.widget.HorizontalScrollView(a).apply { isHorizontalScrollBarEnabled = false; addView(row); layoutDirection = View.LAYOUT_DIRECTION_LOCALE })
        box.addView(TextView(a).apply {
            text = a.getString(R.string.cam_close)
            gravity = Gravity.CENTER
            minHeight = dp(48)
            setTextColor(Color.argb(200, 255, 255, 255))
            setTextSize(android.util.TypedValue.COMPLEX_UNIT_PX, size * 0.9f)
            isClickable = true
            setOnClickListener { dismiss() }
        })
        showCard(box)
    }
}
