# screens-rust: failure

- commit: 44f329ae736c2d2c020c3c0e96b113f2985da0e4
- ref: rust
- run: https://github.com/plentysoftware/plenty-camera/actions/runs/49687645547
- time: 2026-12-16T01:00:51Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:processDebugMainManifest' (registered by plugin 'com.android.internal.application').
> Manifest merger failed with multiple errors, see logs

* Try:
> Run with --stacktrace option to get the stack trace.
```
## End of the log
```
   Compiling plenty-ocr v0.23.0 (/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-ocr)
    Finished `release` profile [optimized] target(s) in 4m 31s
     Copying libraries to /home/runner/work/plenty-camera/plenty-camera/crates/app/jniLibs
plenty-ocr models ready in android/app/src/main/assets
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
> Task :app:preBuild UP-TO-DATE
> Task :app:preDebugBuild UP-TO-DATE
> Task :app:mergeDebugNativeDebugMetadata NO-SOURCE
> Task :app:generateDebugResources
> Task :app:packageDebugResources
> Task :shell:preBuild UP-TO-DATE
> Task :shell:preDebugBuild UP-TO-DATE
> Task :shell:processDebugNavigationResources
> Task :shell-camera:preBuild UP-TO-DATE
> Task :shell-camera:preDebugBuild UP-TO-DATE
> Task :shell-camera:processDebugNavigationResources
> Task :app:processDebugNavigationResources
> Task :shell:generateDebugResources
> Task :shell:packageDebugResources
> Task :shell-camera:generateDebugResources
> Task :shell:javaPreCompileDebug
> Task :app:parseDebugLocalResources
> Task :shell-camera:packageDebugResources
> Task :shell:parseDebugLocalResources
> Task :shell-camera:javaPreCompileDebug
> Task :app:javaPreCompileDebug
> Task :app:generateDebugAssets UP-TO-DATE
> Task :shell:generateDebugAssets UP-TO-DATE
> Task :shell-camera:parseDebugLocalResources
> Task :shell:generateDebugRFile
> Task :app:generateDebugRFile
> Task :shell:mergeDebugAssets
> Task :shell:compileDebugKotlin NO-SOURCE

> Task :shell:compileDebugJavaWithJavac
Note: Some input files use or override a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :shell-camera:generateDebugAssets UP-TO-DATE
> Task :shell-camera:mergeDebugAssets
> Task :shell-camera:generateDebugRFile
> Task :shell:bundleLibCompileToJarDebug
> Task :app:mergeDebugAssets
> Task :shell-camera:compileDebugKotlin NO-SOURCE

> Task :shell-camera:compileDebugJavaWithJavac
Note: /home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-shell/android-camera/src/main/java/org/plentysoftware/shell/camera/PlentyCamera.java uses or overrides a deprecated API.
Note: Recompile with -Xlint:deprecation for details.

> Task :shell-camera:bundleLibCompileToJarDebug
> Task :app:compileDebugKotlin NO-SOURCE
> Task :app:compileDebugJavaWithJavac
> Task :app:compressDebugAssets
> Task :app:generateDebugGlobalSynthetics
> Task :app:compressDebugJavaRes NO-SOURCE
> Task :shell:compressDebugJavaRes NO-SOURCE
> Task :shell-camera:compressDebugJavaRes NO-SOURCE
> Task :app:mergeDebugJavaResource
> Task :app:desugarDebugFileDependencies
> Task :app:checkDebugDuplicateClasses
> Task :shell:bundleLibRuntimeToDirDebug
> Task :shell-camera:bundleLibRuntimeToDirDebug
> Task :shell:writeDebugAarMetadata
> Task :shell-camera:writeDebugAarMetadata
> Task :app:checkDebugAarMetadata
> Task :app:mapDebugSourceSetPaths
> Task :app:compileDebugNavigationResources
> Task :app:createDebugCompatibleScreenManifests
> Task :app:extractDeepLinksDebug
> Task :shell:extractDeepLinksDebug
> Task :app:mergeLibDexDebug
> Task :shell-camera:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/plenty-camera/plenty-camera/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:79:9-80:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:79 to replace other declarations but no other declaration present

> Task :shell:mapDebugSourceSetPaths
> Task :shell-camera:processDebugManifest
> Task :shell:compileDebugLibraryResources
> Task :app:mergeDebugResources
> Task :app:mergeExtDexDebug

> Task :app:processDebugMainManifest FAILED
/home/runner/work/plenty-camera/plenty-camera/android/app/src/main/AndroidManifest.xml:41:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/plenty-camera/plenty-camera/android/app/src/debug/AndroidManifest.xml Error:
	uses-sdk:minSdkVersion 26 cannot be smaller than version 28 declared in library [androidx.heifwriter:heifwriter:1.1.0] /home/runner/.gradle/caches/9.8.2/transforms/9b0a3e5b07ace8e4ca1a2b4da43b0b8c/transformed/heifwriter-1.1.0/AndroidManifest.xml as the library might be using APIs not available in 26
	Suggestion: use a compatible library with a minSdk of at most 26,
		or increase this project's minSdk version to at least 28,
		or use tools:overrideLibrary="androidx.heifwriter" to force usage (may lead to runtime failures)

See https://developer.android.com/r/studio-ui/build/manifest-merger for more information about the manifest merger.

gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797382757496.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-camera/plenty-camera/android/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:processDebugMainManifest' (registered by plugin 'com.android.internal.application').
> Manifest merger failed with multiple errors, see logs

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 1m 15s
50 actionable tasks: 50 executed
```
