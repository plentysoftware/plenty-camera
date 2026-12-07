package org.plentysoftware.camera

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class LensesTest {
    @Test fun equivalentFocalLength() {
        // a typical phone main camera: 6.81 mm on a 9.8 x 7.35 mm sensor is about 24 mm full frame
        val mm = Lenses.equivalentMm(6.81f, 9.8f, 7.35f)
        assertTrue(mm in 23f..25f)
        assertEquals(0f, Lenses.equivalentMm(0f, 9.8f, 7.35f), 0f)
        assertEquals(0f, Lenses.equivalentMm(6.8f, 0f, 7f), 0f)
    }

    @Test fun kindsByFocalLength() {
        assertEquals(LensKind.ULTRA_WIDE, Lenses.kindOfBack(14f, 0f, 12f))
        assertEquals(LensKind.MAIN, Lenses.kindOfBack(24f, 0f, 12f))
        assertEquals(LensKind.TELEPHOTO, Lenses.kindOfBack(77f, 0f, 12f))
        assertEquals(LensKind.MAIN, Lenses.kindOfBack(0f, 0f, 12f))
    }

    @Test fun macroIsASmallSensorThatFocusesClose() {
        assertEquals(LensKind.MACRO, Lenses.kindOfBack(24f, 20f, 2f))
        // a close-focusing big sensor is just the main camera
        assertEquals(LensKind.MAIN, Lenses.kindOfBack(24f, 12f, 50f))
    }

    @Test fun zoomButtonsFollowTheLens() {
        assertEquals(0.5f, Lenses.zoomFor(LensKind.ULTRA_WIDE, 12f, 24f), 0.001f)
        assertEquals(1f, Lenses.zoomFor(LensKind.MAIN, 24f, 24f), 0.001f)
        assertEquals(5f, Lenses.zoomFor(LensKind.TELEPHOTO, 120f, 24f), 0.001f)
        assertEquals(0.5f, Lenses.zoomFor(LensKind.ULTRA_WIDE, 0f, 0f), 0.001f)
    }

    @Test fun labels() {
        assertEquals(".5", Lenses.label(0.5f, false))
        assertEquals("1×", Lenses.label(1f, true))
        assertEquals("5", Lenses.label(5f, false))
    }

    @Test fun buttonsAreOnlyWhatThePhoneHas() {
        val main = Lens("0", LensKind.MAIN, 24f, 1f)
        val wide = Lens("2", LensKind.ULTRA_WIDE, 14f, 0.6f)
        val tele = Lens("3", LensKind.TELEPHOTO, 120f, 5f)
        assertEquals(listOf(1f), Lenses.buttons(listOf(main)))
        assertEquals(listOf(0.6f, 1f), Lenses.buttons(listOf(wide, main)))
        assertEquals(listOf(0.6f, 1f, 5f), Lenses.buttons(listOf(wide, main, tele)))
    }

    @Test fun theLensInUseIsTheLongestNotPastTheZoom() {
        val b = listOf(0.6f, 1f, 5f)
        assertEquals(0.6f, Lenses.lensFor(b, 0.6f), 0.001f)
        assertEquals(1f, Lenses.lensFor(b, 3.2f), 0.001f)
        assertEquals(5f, Lenses.lensFor(b, 5.0f), 0.001f)
        assertEquals(0.6f, Lenses.lensFor(b, 0.5f), 0.001f)
    }

    @Test fun selectedLabelShowsTheRealZoom() {
        assertEquals("2.7×", Lenses.label(2.7f, true))
        assertEquals("2.7×", Lenses.label(2.7000003f, true))
        assertEquals(".6×", Lenses.label(0.6f, true))
    }
}
