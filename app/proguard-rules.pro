-keep class org.plentysoftware.camera.** { *; }

# OpenCV (Panorama): its Java side is called from native code
-keep class org.opencv.** { *; }
-dontwarn org.opencv.**
