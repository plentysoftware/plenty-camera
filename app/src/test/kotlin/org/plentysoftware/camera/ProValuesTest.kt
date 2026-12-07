package org.plentysoftware.camera

import org.junit.Assert.assertEquals
import org.junit.Test

class ProValuesTest {
    @Test fun shutterWords() {
        assertEquals("1/125", ProValues.shutterLabel(8_000_000L))
        assertEquals("1/60", ProValues.shutterLabel(16_666_667L))
        assertEquals("4\"", ProValues.shutterLabel(4_000_000_000L))
        assertEquals("0.5\"", ProValues.shutterLabel(500_000_000L))
    }

    @Test fun onlyStepsThePhoneCanDo() {
        assertEquals(listOf(100, 125, 160, 200), ProValues.isoSteps(100, 200))
        assertEquals(listOf(1_000_000_000L, 2_000_000_000L), ProValues.shutterSteps(900_000_000L, 2_500_000_000L))
        assertEquals(listOf(100), ProValues.isoSteps(100, 100))
    }

    @Test fun sliderMapsToNearestStep() {
        assertEquals(0, ProValues.indexAt(0, 5))
        assertEquals(4, ProValues.indexAt(100, 5))
        assertEquals(2, ProValues.indexAt(50, 5))
        assertEquals(50, ProValues.progressFor(2, 5))
    }

    @Test fun focusWords() {
        assertEquals("∞", ProValues.focusLabel(0f))
        assertEquals("10 cm", ProValues.focusLabel(10f))
        assertEquals("2.0 m", ProValues.focusLabel(0.5f))
        assertEquals(5f, ProValues.focusDiopters(50, 10f), 0.001f)
    }
}
