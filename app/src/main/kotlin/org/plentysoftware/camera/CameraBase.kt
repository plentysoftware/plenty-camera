package org.plentysoftware.camera

import org.fossify.commons.activities.BaseSimpleActivity

/** The base of Camera's screens: the Plenty look (Make it yours, text size, App lock) comes with it. */
abstract class CameraBaseActivity : BaseSimpleActivity() {
    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null

    /** Over the lock screen (the lock-screen camera and what it just took). */
    protected fun showOverLock() {
        if (android.os.Build.VERSION.SDK_INT >= 27) {
            setShowWhenLocked(true)
            setTurnScreenOn(true)
        } else {
            @Suppress("DEPRECATION")
            window.addFlags(android.view.WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED or android.view.WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON)
        }
    }
}
