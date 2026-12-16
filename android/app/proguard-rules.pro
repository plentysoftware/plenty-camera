# plenty-shell's classes, the camera's among them (org.plentysoftware.shell.camera.PlentyCamera), are called from Rust
# over JNI by name: never renamed or dropped.
-keep class org.plentysoftware.shell.** { *; }
# The app's own classes keep 0.3.3's names from the manifest (CameraTile; the activity-aliases MainActivity,
# SecureCameraActivity and SettingsEntry point at the shell's PlentyActivity).
-keep class org.plentysoftware.camera.** { *; }
# zxing-android-embedded's ScanContract names androidx.activity's ActivityResultContract, which isn't in the app
# (Plenty Core's shell starts the scanner by intent, never through ScanContract).
-dontwarn androidx.activity.result.contract.ActivityResultContract
