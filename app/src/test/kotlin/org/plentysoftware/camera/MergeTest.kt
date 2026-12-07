package org.plentysoftware.camera

import org.junit.Assert.assertEquals
import org.junit.Test

class MergeTest {
    private fun px(r: Int, g: Int, b: Int) = (0xFF shl 24) or (r shl 16) or (g shl 8) or b

    @Test fun framesPerLevel() {
        assertEquals(4, Merge.framesFor(Processing.MEDIUM))
        assertEquals(8, Merge.framesFor(Processing.HEAVY))
    }

    @Test fun similarPixelsAreAveragedAndMovedOnesAreLeftOut() {
        val ref = intArrayOf(px(100, 100, 100), px(100, 100, 100))
        val sum = IntArray(6)
        val count = IntArray(2)
        for (i in 0..1) { sum[i * 3] = 100; sum[i * 3 + 1] = 100; sum[i * 3 + 2] = 100; count[i] = 1 }
        Merge.accumulate(sum, count, ref, px(110, 110, 110), 0, 28)  // close: joins in
        Merge.accumulate(sum, count, ref, px(250, 250, 250), 1, 28)  // far (something moved): left out
        assertEquals(2, count[0])
        assertEquals(210, sum[0])
        assertEquals(1, count[1])
    }
}
