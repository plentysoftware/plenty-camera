package org.plentysoftware.camera

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class CameraPrefsTest {
    @Test fun everyDefaultPassesItsOwnRule() {
        for ((key, rule) in CameraPrefs.TEXTS) {
            val d = CameraPrefs.DEFAULTS[key] as? String ?: continue
            assertTrue("default of $key", rule(d))
        }
    }

    @Test fun everyKeyIsCamerasOwn() {
        assertTrue(CameraPrefs.DEFAULTS.keys.all { it.startsWith("plenty_camera_") })
        assertTrue(CameraPrefs.TEXTS.keys.all { it.startsWith("plenty_camera_") })
    }

    @Test fun thisPhonesFolderAndModelsCheckNeverTravel() {
        assertFalse(CameraPrefs.DEFAULTS.containsKey(CameraPrefs.SAVE_FOLDER))
        assertFalse(CameraPrefs.DEFAULTS.containsKey(CameraPrefs.MODELS_CHECKED))
    }

    @Test fun privateByDefault() {
        assertEquals(false, CameraPrefs.DEFAULTS[CameraPrefs.LOCATION])
        assertEquals(true, CameraPrefs.DEFAULTS[CameraPrefs.REMOVE_LOCATION])
        assertEquals(false, CameraPrefs.DEFAULTS[CameraPrefs.SHUTTER_SOUND])
        assertEquals(false, CameraPrefs.DEFAULTS[CameraPrefs.MOTION_PHOTOS])
    }

    @Test fun rulesRefuseStrangeWords() {
        assertFalse(CameraPrefs.TEXTS.getValue(CameraPrefs.VIDEO_RES)("8k"))
        assertFalse(CameraPrefs.TEXTS.getValue(CameraPrefs.FLASH)("blinding"))
        assertTrue(CameraPrefs.TEXTS.getValue(CameraPrefs.VOLUME_KEYS)("zoom"))
    }

    @Test fun processingFallsBackToWhatIsBuilt() {
        assertEquals(Processing.LIGHT, Processing.effective(Processing.MEDIUM, setOf(Processing.NONE, Processing.LIGHT)))
        assertEquals(Processing.HEAVY, Processing.effective(Processing.HEAVY))
        assertEquals(Processing.NONE, Processing.effective(Processing.NONE))
        assertEquals(Processing.MEDIUM, Processing.effective(Processing.HEAVY, setOf(Processing.NONE, Processing.LIGHT, Processing.MEDIUM)))
    }

    @Test fun tabsAndShapesParse() {
        assertEquals(Tab.SCAN, Tab.of("scan"))
        assertEquals(Tab.PHOTO, Tab.of("nonsense"))
        assertEquals(Shape.SQUARE, Shape.of("1:1"))
        assertEquals(Shape.FULL, Shape.of(null))
    }
}
