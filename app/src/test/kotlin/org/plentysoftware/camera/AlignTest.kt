package org.plentysoftware.camera

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Test
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.sin

class AlignTest {
    /** A bumpy picture with no repeats, as a pattern of waves. */
    private fun scene(x: Int, y: Int): Int {
        val v = 128 + 50 * sin(x * 0.043) * cos(y * 0.051) + 40 * sin(x * 0.0171 + y * 0.0123) + 30 * cos(x * 0.0937 - y * 0.0677)
        return v.toInt().coerceIn(0, 255)
    }

    private fun frame(x0: Int, y0: Int, w: Int = 240, h: Int = 320): Stitching.Frame {
        val px = IntArray(w * h) { i -> val g = scene(x0 + i % w, y0 + i / w); (0xFF shl 24) or (g shl 16) or (g shl 8) or g }
        return Stitching.Frame(w, h, px)
    }

    @Test fun findsASidewaysMove() {
        val s = Align.shift(frame(0, 0), frame(110, 0))
        assertNotNull(s)
        assertEquals(110f, s!!.first.toFloat(), 4f)
        assertEquals(0f, s.second.toFloat(), 4f)
    }

    @Test fun findsAMoveAndASlightDrop() {
        val s = Align.shift(frame(0, 0), frame(100, 12))
        assertNotNull(s)
        assertEquals(100f, s!!.first.toFloat(), 4f)
        assertEquals(12f, s.second.toFloat(), 4f)
    }

    @Test fun findsALeftwardMove() {
        val s = Align.shift(frame(120, 0), frame(10, 0))
        assertNotNull(s)
        assertEquals(-110f, s!!.first.toFloat(), 4f)
    }

    @Test fun blendMixesColours() {
        val white = (0xFF shl 24) or 0xFFFFFF
        val black = 0xFF shl 24
        assertEquals(black, Stitching.blend(black, white, 0f))
        assertEquals(white, Stitching.blend(black, white, 1f))
        assertEquals(127, Stitching.blend(black, white, 0.5f) and 0xFF)
    }
}
