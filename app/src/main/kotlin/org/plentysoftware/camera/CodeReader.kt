package org.plentysoftware.camera

import android.graphics.Bitmap
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import zxingcpp.BarcodeReader

/**
 * Reads QR codes and every common barcode (QR, EAN/UPC, Code 128, Data Matrix, PDF417, Aztec and more) with zxing-cpp,
 * on this phone. The [onFound] callback gets the first code in a frame, away from the main thread.
 */
class CodeReader(private val onFound: (Found) -> Unit) : ImageAnalysis.Analyzer {
    data class Found(val text: String, val format: String, val kind: CodeKinds.Kind, val bytes: ByteArray?)

    private val reader = BarcodeReader(BarcodeReader.Options().apply {
        formats = setOf(
            BarcodeReader.Format.QR_CODE, BarcodeReader.Format.MICRO_QR_CODE, BarcodeReader.Format.EAN_13, BarcodeReader.Format.EAN_8,
            BarcodeReader.Format.UPC_A, BarcodeReader.Format.UPC_E, BarcodeReader.Format.CODE_128, BarcodeReader.Format.CODE_39,
            BarcodeReader.Format.CODE_93, BarcodeReader.Format.ITF, BarcodeReader.Format.CODABAR, BarcodeReader.Format.DATA_MATRIX,
            BarcodeReader.Format.PDF_417, BarcodeReader.Format.AZTEC,
        )
        tryRotate = true
        tryHarder = false
    })

    @Volatile var enabled = true
    private var lastText = ""
    private var lastAt = 0L

    override fun analyze(image: ImageProxy) {
        try {
            if (!enabled) return
            val results = reader.read(image)
            val r = results.firstOrNull { !it.text.isNullOrEmpty() } ?: return
            val text = r.text ?: return
            val now = System.currentTimeMillis()
            // the same code seen again within two seconds is the same find
            if (text == lastText && now - lastAt < 2000) { lastAt = now; return }
            lastText = text
            lastAt = now
            val format = r.format.name
            onFound(Found(text, format, CodeKinds.classify(text, format), r.bytes))
        } catch (_: Throwable) {
        } finally {
            image.close()
        }
    }

    /** Reads a picture (Scan from a photo). */
    fun read(bitmap: Bitmap): Found? = try {
        reader.read(bitmap).firstOrNull { !it.text.isNullOrEmpty() }?.let { r ->
            val text = r.text ?: return null
            Found(text, r.format.name, CodeKinds.classify(text, r.format.name), r.bytes)
        }
    } catch (_: Throwable) {
        null
    }

    fun forget() { lastText = "" }
}
