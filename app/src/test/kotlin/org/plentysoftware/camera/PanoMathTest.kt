package org.plentysoftware.camera

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class PanoMathTest {
    @Test fun stepIsHalfThePictureAndKeptSensible() {
        assertEquals(25f, PanoMath.stepDegrees(50f), 0.01f)
        assertEquals(8f, PanoMath.stepDegrees(5f), 0.01f)
        assertEquals(40f, PanoMath.stepDegrees(170f), 0.01f)
    }

    @Test fun turnTakesTheShortWayRound() {
        assertEquals(20f, PanoMath.turn(350f, 10f), 0.01f)
        assertEquals(-20f, PanoMath.turn(10f, 350f), 0.01f)
        assertEquals(90f, PanoMath.turn(0f, 90f), 0.01f)
    }

    @Test fun dueOnlyAfterTurningFarEnough() {
        assertFalse(PanoMath.due(0f, 10f, 25f))
        assertTrue(PanoMath.due(0f, 26f, 25f))
        assertTrue(PanoMath.due(0f, -30f, 25f))
    }

    @Test fun trimCutsTheBlackEnds() {
        val share = floatArrayOf(0.1f, 0.5f, 1f, 1f, 1f, 0.9f, 0.2f)
        assertEquals(2 to 5, PanoMath.trim(share))
    }
}
