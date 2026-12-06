package org.plentysoftware.camera

import android.graphics.Bitmap
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.pdf.PdfDocument
import java.io.OutputStream

/** Writes scanned pages into one PDF, with Android's own PDF writer: one picture per page, as sharp as it was scanned. */
object PdfOut {
    /** A4 in points; a page is fitted inside it, whichever way up it is. */
    private const val A4_W = 595
    private const val A4_H = 842

    /** The size of a page for a picture: A4 the right way round, or the picture's own shape when it's far from A4. */
    fun pageSize(w: Int, h: Int): Pair<Int, Int> {
        if (w <= 0 || h <= 0) return A4_W to A4_H
        val wide = w > h
        val a4 = if (wide) A4_H to A4_W else A4_W to A4_H
        val shape = w.toFloat() / h
        val a4Shape = a4.first.toFloat() / a4.second
        return if (shape / a4Shape in 0.8f..1.25f) a4 else {
            val long = 842
            if (wide) long to (long / shape).toInt().coerceAtLeast(100) else (long * shape).toInt().coerceAtLeast(100) to long
        }
    }

    fun write(pages: List<Bitmap>, out: OutputStream) {
        val doc = PdfDocument()
        try {
            pages.forEachIndexed { i, bmp ->
                val (pw, ph) = pageSize(bmp.width, bmp.height)
                val page = doc.startPage(PdfDocument.PageInfo.Builder(pw, ph, i + 1).create())
                val k = minOf(pw.toFloat() / bmp.width, ph.toFloat() / bmp.height)
                val w = bmp.width * k
                val h = bmp.height * k
                val left = (pw - w) / 2
                val top = (ph - h) / 2
                page.canvas.drawBitmap(bmp, null, RectF(left, top, left + w, top + h), Paint(Paint.FILTER_BITMAP_FLAG))
                doc.finishPage(page)
            }
            doc.writeTo(out)
        } finally {
            doc.close()
        }
    }
}
