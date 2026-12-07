package org.plentysoftware.camera

import org.junit.Assert.assertEquals
import org.junit.Test

class StackingTest {
    private fun px(r: Int, g: Int, b: Int) = (0xFF shl 24) or (r shl 16) or (g shl 8) or b

    @Test fun averageOfFramesIsTheMiddle() {
        val sum = IntArray(3)
        Stacking.add(StackKind.AVERAGE, sum, intArrayOf(px(10, 20, 30)), 0)
        Stacking.add(StackKind.AVERAGE, sum, intArrayOf(px(30, 40, 50)), 1)
        val out = IntArray(1)
        Stacking.finish(StackKind.AVERAGE, sum, out, 2)
        assertEquals(px(20, 30, 40), out[0])
    }

    @Test fun lightenKeepsTheBrightestAtEachSpot() {
        val sum = IntArray(6)
        Stacking.add(StackKind.LIGHTEN, sum, intArrayOf(px(200, 200, 200), px(5, 5, 5)), 0)
        Stacking.add(StackKind.LIGHTEN, sum, intArrayOf(px(10, 10, 10), px(250, 250, 250)), 1)
        val out = IntArray(2)
        Stacking.finish(StackKind.LIGHTEN, sum, out, 2)
        assertEquals(px(200, 200, 200), out[0])
        assertEquals(px(250, 250, 250), out[1])
    }

    @Test fun oneFrameStaysAsItIs() {
        val sum = IntArray(3)
        Stacking.add(StackKind.AVERAGE, sum, intArrayOf(px(1, 2, 3)), 0)
        val out = IntArray(1)
        Stacking.finish(StackKind.AVERAGE, sum, out, 1)
        assertEquals(px(1, 2, 3), out[0])
    }
}
