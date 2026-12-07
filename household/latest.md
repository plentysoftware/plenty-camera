# household: cancelled

- commit: dadaf3e1fd22bc39de8cbc94e5d1b5d55bf2e6ec
- ref: main
- run: https://github.com/plentysoftware/plenty-camera/actions/runs/47748614889
- time: 2026-12-07T04:24:58Z

## Errors
```
```
## End of the log
```
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/connect/FamilyContacts.kt:301:24 Unnecessary non-null assertion (!!) on a non-null receiver of type 'JsonObject'.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:54:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:55:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:56:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ColourDialog.kt:57:13 'lateinit' is unnecessary: definitely initialized in constructors.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/ConnectPage.kt:218:37 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsFile.kt:247:25 'when' expression over a subject of type 'Any?' is not exhaustive. Add a 'null' or 'else' branch.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsScreen.kt:489:30 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/settings/PlentySettingsScreen.kt:574:13 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/share/PlentyEverything.kt:590:26 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/share/PlentyTransferActivity.kt:333:52 Condition is always 'true'.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/sync/SyncCore.kt:284:33 Unnecessary non-null assertion (!!) on a non-null receiver of type 'Pair<String, FileRef>'.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/theme/PlentyRegion.kt:84:45 'constructor(p0: String!, p1: String!): Locale' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/ui/PlentyUi.kt:436:30 'var isChecked: Boolean' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:155:16 'var statusBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:156:16 'var navigationBarColor: Int' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:344:20 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:366:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/plenty-apps/commons/src/main/kotlin/org/plentysoftware/welcome/PlentyWelcome.kt:426:32 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.

> Task :plenty-apps:commons:compileDebugJavaWithJavac
> Task :plenty-apps:commons:compressDebugJavaRes
> Task :plenty-apps:commons:bundleLibCompileToJarDebug
> Task :plenty-apps:commons:bundleLibRuntimeToDirDebug

> Task :app:compileFossDebugKotlin
w: file:///home/runner/work/plenty-camera/plenty-camera/app/src/main/kotlin/org/plentysoftware/camera/CameraEngine.kt:45:8 Annotation 'androidx.camera.camera2.interop.ExperimentalCamera2Interop' is not annotated with '@RequiresOptIn'. '@OptIn' has no effect.
w: file:///home/runner/work/plenty-camera/plenty-camera/app/src/main/kotlin/org/plentysoftware/camera/MainActivity.kt:788:48 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/app/src/main/kotlin/org/plentysoftware/camera/MainActivity.kt:896:42 'fun announceForAccessibility(p0: CharSequence!): Unit' is deprecated. Deprecated in Java.
w: file:///home/runner/work/plenty-camera/plenty-camera/app/src/main/kotlin/org/plentysoftware/camera/MainActivity.kt:1176:18 This declaration overrides a deprecated member but is not marked as deprecated itself. Add the '@Deprecated' annotation or suppress the diagnostic.

> Task :app:compileFossDebugJavaWithJavac
> Task :app:compressFossDebugJavaRes
> Task :app:mergeFossDebugJavaResource
> Task :app:dexBuilderFossDebug
> Task :app:mergeProjectDexFossDebug
> Task :app:mergeLibDexFossDebug
> Task :app:packageFossDebug
> Task :app:createFossDebugApkListingFileRedirect
> Task :app:assembleFossDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_2-1796617302004.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-camera/plenty-camera/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 1m 43s
62 actionable tasks: 62 executed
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

> Task :plenty-apps:commons:preBuild UP-TO-DATE
> Task :app:preBuild UP-TO-DATE
> Task :app:preFossDebugBuild UP-TO-DATE
> Task :plenty-apps:commons:preDebugBuild UP-TO-DATE
> Task :app:mergeFossDebugNativeDebugMetadata NO-SOURCE
> Task :plenty-apps:commons:generateDebugResources
> Task :plenty-apps:commons:packageDebugResources
> Task :plenty-apps:commons:processDebugNavigationResources
> Task :plenty-apps:commons:parseDebugLocalResources
> Task :plenty-apps:commons:dataBindingMergeDependencyArtifactsDebug
> Task :plenty-apps:commons:generateDebugRFile
> Task :app:dataBindingMergeDependencyArtifactsFossDebug
> Task :app:generateFossDebugResources
> Task :plenty-apps:commons:dataBindingGenBaseClassesDebug
> Task :plenty-apps:commons:generateDebugAssets UP-TO-DATE
> Task :plenty-apps:commons:mergeDebugAssets
> Task :plenty-apps:commons:javaPreCompileDebug
> Task :plenty-apps:commons:writeDebugAarMetadata
> Task :plenty-apps:commons:extractDeepLinksDebug
> Task :plenty-apps:commons:mapDebugSourceSetPaths

> Task :plenty-apps:commons:processDebugManifest
/home/runner/work/plenty-camera/plenty-camera/.household/plenty-connect/android/plenty-apps/commons/src/main/AndroidManifest.xml:63:5-65:31 Warning:
	uses-permission#${applicationId}.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION was tagged at AndroidManifest.xml:63 to remove other declarations but no other declaration present
/home/runner/work/plenty-camera/plenty-camera/.household/plenty-connect/android/plenty-apps/commons/src/main/AndroidManifest.xml:68:5-70:31 Warning:
	uses-permission#com.samsung.android.providers.context.permission.WRITE_USE_APP_FEATURE_SURVEY was tagged at AndroidManifest.xml:68 to remove other declarations but no other declaration present
/home/runner/work/plenty-camera/plenty-camera/.household/plenty-connect/android/plenty-apps/commons/src/main/AndroidManifest.xml:111:9-114:57 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:111 to replace other declarations but no other declaration present

> Task :plenty-apps:commons:mergeDebugJniLibFolders
> Task :plenty-apps:commons:mergeDebugNativeLibs NO-SOURCE
> Task :plenty-apps:commons:copyDebugJniLibsProjectOnly
> Task :plenty-apps:commons:compileDebugLibraryResources
> Task :app:packageFossDebugResources
> Task :app:processFossDebugNavigationResources
> Task :app:generateFossDebugBuildConfig
> Task :app:parseFossDebugLocalResources
> Task :app:javaPreCompileFossDebug
> Task :app:generateFossDebugAssets UP-TO-DATE
> Task :app:generateFossDebugRFile
> Task :app:mergeFossDebugResources
> Task :app:mergeFossDebugAssets
> Task :app:dataBindingGenBaseClassesFossDebug
> Task :app:compressFossDebugAssets
> Task :app:generateFossDebugGlobalSynthetics
> Task :app:desugarFossDebugFileDependencies
> Task :app:checkFossDebugDuplicateClasses
> Task :app:checkFossDebugAarMetadata
> Task :plenty-apps:commons:kspDebugKotlin
> Task :app:mergeExtDexFossDebug
> Task :plenty-apps:commons:compileDebugKotlin
```
