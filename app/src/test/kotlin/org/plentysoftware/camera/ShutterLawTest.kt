package org.plentysoftware.camera

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ShutterLawTest {
    @Test fun japanAndKoreaMustMakeASound() {
        assertTrue(ShutterLaw.requiredIn(listOf("jp")))
        assertTrue(ShutterLaw.requiredIn(listOf(null, "KR")))
    }

    @Test fun everywhereElseItsTheirChoice() {
        assertFalse(ShutterLaw.requiredIn(listOf("AU", "us", null, "")))
        assertFalse(ShutterLaw.requiredIn(emptyList()))
    }
}
