package org.plentysoftware.camera

import org.junit.Assert.assertEquals
import org.junit.Test

class PicturesTest {
    @Test fun neverMakeMeWaitDropsToLightWhenPicturesPileUp() {
        val all = setOf(Processing.NONE, Processing.LIGHT, Processing.MEDIUM, Processing.HEAVY)
        assertEquals(Processing.HEAVY, Pictures.levelFor(Processing.HEAVY, 0, true, all))
        assertEquals(Processing.LIGHT, Pictures.levelFor(Processing.HEAVY, Pictures.PILE_UP, true, all))
        assertEquals(Processing.HEAVY, Pictures.levelFor(Processing.HEAVY, 9, false, all))
        assertEquals(Processing.NONE, Pictures.levelFor(Processing.NONE, 9, true, all))
    }

    @Test fun aLevelNotBuiltYetIsTheBestOneThatIs() {
        val light = setOf(Processing.NONE, Processing.LIGHT)
        assertEquals(Processing.LIGHT, Pictures.levelFor(Processing.MEDIUM, 0, true, light))
        assertEquals(Processing.LIGHT, Pictures.levelFor(Processing.HEAVY, 0, false, light))
        assertEquals(Processing.HEAVY, Pictures.levelFor(Processing.HEAVY, 0, false))
        assertEquals(Processing.NONE, Pictures.levelFor(Processing.NONE, 0, false))
    }

    @Test fun sharpestWins() {
        assertEquals(2, Pictures.bestOf(listOf(1.0, 5.0, 9.0, 3.0)))
        assertEquals(0, Pictures.bestOf(listOf(4.0, 4.0, 4.0)))
        assertEquals(-1, Pictures.bestOf(emptyList()))
    }

    @Test fun burstNames() {
        assertEquals("IMG_20261206_231500_BURST001.jpg", Pictures.burstName("20261206_231500", 0, false))
        assertEquals("IMG_20261206_231500_BURST003_COVER.jpg", Pictures.burstName("20261206_231500", 2, true))
    }

    @Test fun blurIsLowerThanSharp() {
        val w = 16
        val h = 16
        val flat = IntArray(w * h) { 128 }
        val edges = IntArray(w * h) { if ((it % w) % 2 == 0) 0 else 255 }
        assertEquals(0.0, Pictures.laplacianVariance(flat, w, h), 0.0001)
        org.junit.Assert.assertTrue(Pictures.laplacianVariance(edges, w, h) > 1000.0)
        assertEquals(0.0, Pictures.laplacianVariance(IntArray(4), 2, 2), 0.0)
    }
}
