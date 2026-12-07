# household-release: cancelled

- commit: e9db44d7154e9da963d426ef365f2863ad05f2a8
- ref: main
- run: https://github.com/plentysoftware/plenty-camera/actions/runs/47747750711
- time: 2026-12-07T04:21:08Z

## Errors
```
```
## End of the log
```
w: file:///home/runner/work/plenty-camera/plenty-camera/app/src/main/kotlin/org/plentysoftware/camera/CameraEngine.kt:45:8 Annotation 'androidx.camera.camera2.interop.ExperimentalCamera2Interop' is not annotated with '@RequiresOptIn'. '@OptIn' has no effect.
w: file:///home/runner/work/plenty-camera/plenty-camera/app/src/main/kotlin/org/plentysoftware/camera/MainActivity.kt:788:48 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/app/src/main/kotlin/org/plentysoftware/camera/MainActivity.kt:896:42 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/app/src/main/kotlin/org/plentysoftware/camera/MainActivity.kt:1176:18 This declaration overrides a deprecated member but is not marked as deprecated itself. Add the '@Deprecated' annotation or suppress the diagnostic.

> Task :app:compileFossReleaseJavaWithJavac
> Task :app:mergeFossReleaseGeneratedProguardFiles
> Task :app:compressFossReleaseJavaRes
> Task :app:mergeFossReleaseJavaResource
> Task :app:expandFossReleaseArtProfileWildcards
> Task :app:minifyFossReleaseWithR8
> Task :app:convertShrunkResourcesToBinaryFossRelease
> Task :app:compileFossReleaseArtProfile
> Task :app:optimizeFossReleaseResources
> Task :app:packageFossRelease
> Task :app:createFossReleaseApkListingFileRedirect
> Task :app:assembleFossRelease
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_2-1796616843578.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-camera/plenty-camera/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 5m 22s
69 actionable tasks: 69 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
Type-safe project accessors is an incubating feature.

> Configure project :app
WARNING: The option setting 'android.enableJetifier=true' is deprecated.
The current default is 'false'.
It will be removed in version 10.0 of the Android Gradle plugin.
Add android.sync.suppressAgpWarnings=UNSUPPORTED_PROJECT_OPTION_USE to the gradle.properties file to suppress this warning.

> Configure project :plenty-apps:commons
WARNING: The option setting 'android.enableJetifier=true' is deprecated.
The current default is 'false'.
It will be removed in version 10.0 of the Android Gradle plugin.
Add android.sync.suppressAgpWarnings=UNSUPPORTED_PROJECT_OPTION_USE to the gradle.properties file to suppress this warning.

> Task :app:preBuild UP-TO-DATE
> Task :plenty-apps:commons:preBuild UP-TO-DATE
> Task :app:preFossReleaseBuild UP-TO-DATE
> Task :plenty-apps:commons:preReleaseBuild UP-TO-DATE
> Task :app:mergeFossReleaseJniLibFolders
> Task :plenty-apps:commons:mergeReleaseJniLibFolders
> Task :plenty-apps:commons:mergeReleaseNativeLibs NO-SOURCE
> Task :plenty-apps:commons:dataBindingMergeDependencyArtifactsRelease
> Task :plenty-apps:commons:generateReleaseResources
> Task :plenty-apps:commons:copyReleaseJniLibsProjectOnly
> Task :plenty-apps:commons:packageReleaseResources
> Task :plenty-apps:commons:processReleaseNavigationResources
> Task :app:checkFossReleaseDuplicateClasses
> Task :plenty-apps:commons:prepareReleaseArtProfile
> Task :plenty-apps:commons:javaPreCompileRelease
> Task :plenty-apps:commons:writeReleaseAarMetadata
> Task :plenty-apps:commons:extractDeepLinksRelease
> Task :plenty-apps:commons:mapReleaseSourceSetPaths

> Task :plenty-apps:commons:processReleaseManifest
/home/runner/work/plenty-camera/plenty-camera/.household/plenty-connect/android/plenty-apps/commons/src/main/AndroidManifest.xml:63:5-65:31 Warning:
	uses-permission#${applicationId}.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION was tagged at AndroidManifest.xml:63 to remove other declarations but no other declaration present
/home/runner/work/plenty-camera/plenty-camera/.household/plenty-connect/android/plenty-apps/commons/src/main/AndroidManifest.xml:68:5-70:31 Warning:
	uses-permission#com.samsung.android.providers.context.permission.WRITE_USE_APP_FEATURE_SURVEY was tagged at AndroidManifest.xml:68 to remove other declarations but no other declaration present
/home/runner/work/plenty-camera/plenty-camera/.household/plenty-connect/android/plenty-apps/commons/src/main/AndroidManifest.xml:111:9-114:57 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:111 to replace other declarations but no other declaration present

> Task :plenty-apps:commons:generateReleaseAssets UP-TO-DATE
> Task :plenty-apps:commons:parseReleaseLocalResources
> Task :plenty-apps:commons:mergeReleaseAssets
> Task :app:dataBindingMergeDependencyArtifactsFossRelease
> Task :app:mergeFossReleaseNativeLibs
> Task :app:generateFossReleaseResources

> Task :app:stripFossReleaseDebugSymbols
Unable to strip the following libraries, packaging them as they are: libandroidx.graphics.path.so. Run with --info option to learn more.

> Task :plenty-apps:commons:compileReleaseLibraryResources
> Task :plenty-apps:commons:dataBindingGenBaseClassesRelease
> Task :plenty-apps:commons:generateReleaseRFile
> Task :app:extractFossReleaseNativeSymbolTables
> Task :app:packageFossReleaseResources
> Task :app:mergeFossReleaseNativeDebugMetadata NO-SOURCE
> Task :app:mergeFossReleaseResources
> Task :app:processFossReleaseNavigationResources
> Task :app:generateFossReleaseBuildConfig
> Task :app:javaPreCompileFossRelease
> Task :app:parseFossReleaseLocalResources
> Task :app:mergeFossReleaseArtProfile
> Task :app:dataBindingGenBaseClassesFossRelease
> Task :app:generateFossReleaseRFile
> Task :app:checkFossReleaseAarMetadata
> Task :app:mapFossReleaseSourceSetPaths
> Task :app:compileFossReleaseNavigationResources
> Task :app:createFossReleaseCompatibleScreenManifests
> Task :app:extractDeepLinksFossRelease

> Task :app:processFossReleaseMainManifest
/home/runner/work/plenty-camera/plenty-camera/.household/plenty-connect/android/app/src/main/AndroidManifest.xml Warning:
	uses-permission#com.samsung.android.providers.context.permission.WRITE_USE_APP_FEATURE_SURVEY was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present

> Task :app:processFossReleaseManifest
> Task :app:extractProguardFiles
> Task :app:mergeFossReleaseStartupProfile
> Task :app:generateFossReleaseAssets UP-TO-DATE
> Task :app:mergeFossReleaseAssets
> Task :app:compressFossReleaseAssets
> Task :app:extractFossReleaseVersionControlInfo
> Task :app:writeFossReleaseAppMetadata
> Task :app:writeFossReleaseSigningConfigVersions
> Task :app:processFossReleaseManifestForPackage
> Task :app:processFossReleaseResources
> Task :plenty-apps:commons:kspReleaseKotlin
> Task :plenty-apps:commons:compileReleaseKotlin
```
