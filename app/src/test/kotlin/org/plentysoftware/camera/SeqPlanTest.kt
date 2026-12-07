package org.plentysoftware.camera

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class SeqPlanTest {
    @Test fun astroAutoIsTwoMinutes() {
        assertEquals(120, SeqPlan.astroSeconds(0))
        assertEquals(240, SeqPlan.astroSeconds(4))
    }

    @Test fun lapseSpeedFollowsTheSettingsDefault() {
        assertEquals(10, SeqPlan.lapseSpeed("auto", "auto"))
        assertEquals(30, SeqPlan.lapseSpeed("auto", "30"))
        assertEquals(120, SeqPlan.lapseSpeed("120", "auto"))
    }

    @Test fun oneMinuteAtTimes10GivesSixSeconds() {
        val interval = SeqPlan.lapseIntervalMs("10", "auto")
        val frames = (60_000 / interval).toInt()
        assertEquals(6f, SeqPlan.lapseVideoSeconds(frames), 0.2f)
    }

    @Test fun intervalIsNeverFasterThanTheCameraCanKeepUp() {
        assertTrue(SeqPlan.lapseIntervalMs("5", "auto") >= SeqPlan.MIN_LAPSE_MS)
        assertEquals(500L, SeqPlan.lapseIntervalMs("walk", "auto"))
    }

    @Test fun videoSizeIsEvenAndNoBiggerThan1080p() {
        assertEquals(1920 to 1440, SeqPlan.lapseSize(4000, 3000))
        assertEquals(1440 to 1920, SeqPlan.lapseSize(3000, 4000))
        assertEquals(640 to 480, SeqPlan.lapseSize(641, 481))
    }

    @Test fun choicesCycle() {
        assertEquals(1, SeqPlan.next(SeqPlan.LAPSE, 0))
        assertEquals(0, SeqPlan.next(SeqPlan.LAPSE, SeqPlan.LAPSE.size - 1))
    }
}
