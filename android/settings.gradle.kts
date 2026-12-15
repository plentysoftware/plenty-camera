// Plenty Camera's Android wrapper: no code of its own but the stubs that keep 0.3.3's class names. Android's
// NativeActivity (plenty-shell's PlentyActivity) starts the Rust library (built by `cargo ndk` into
// ../crates/app/jniLibs); plenty-shell's classes, and its camera (CameraX), do the rest.
pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}
dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "plenty-camera"
include(":app")
include(":shell")
project(":shell").projectDir = file("../plenty-core/crates/plenty-shell/android")
include(":shell-camera")
project(":shell-camera").projectDir = file("../plenty-core/crates/plenty-shell/android-camera")
