package org.plentysoftware.camera

import android.os.Bundle

/**
 * Camera opened from the lock screen. It shows over the lock screen, has no Settings, no older pictures and nothing that
 * sends a picture anywhere; the thumbnail opens only what was taken in this visit ([SessionViewerActivity]).
 */
class SecureCameraActivity : MainActivity() {
    override val secure = true

    override fun onCreate(savedInstanceState: Bundle?) {
        showOverLock()
        SecureSession.endIfUnlocked(this)
        super.onCreate(savedInstanceState)
    }

    override fun onStart() {
        super.onStart()
        SecureSession.endIfUnlocked(this)
    }

    override fun onDestroy() {
        // leaving while the phone has been unlocked ends the visit
        SecureSession.endIfUnlocked(this)
        super.onDestroy()
    }
}
