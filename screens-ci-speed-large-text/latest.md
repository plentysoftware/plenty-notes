# screens-ci-speed-large-text: success

- commit: 4d39413fcbc2772816464e291c97eea8d13b5a4e
- ref: ci-speed
- run: https://github.com/plentysoftware/plenty-notes/actions/runs/50578991765
- time: 2026-12-20T04:37:05Z

## Errors
```
```
## End of the log
```
> Task :shell:extractDeepLinksDebug

> Task :shell:processDebugManifest
/home/runner/work/plenty-notes/plenty-notes/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:108:9-109:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:108 to replace other declarations but no other declaration present

> Task :app:mergeDebugResources

> Task :app:processDebugMainManifest
/home/runner/work/plenty-notes/plenty-notes/android/app/src/main/AndroidManifest.xml:20:37-70 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.
/home/runner/work/plenty-notes/plenty-notes/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.POST_NOTIFICATIONS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-notes/plenty-notes/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.USE_FINGERPRINT was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present
/home/runner/work/plenty-notes/plenty-notes/android/app/src/debug/AndroidManifest.xml Warning:
	uses-permission#android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS was tagged at AndroidManifest.xml:0 to remove other declarations but no other declaration present

> Task :app:processDebugManifest
> Task :shell:mapDebugSourceSetPaths
> Task :app:processDebugManifestForPackage
> Task :shell:compileDebugLibraryResources
> Task :app:mergeDebugJniLibFolders
> Task :shell:mergeDebugJniLibFolders
> Task :shell:mergeDebugNativeLibs NO-SOURCE
> Task :shell:copyDebugJniLibsProjectOnly
> Task :app:mergeDebugNativeLibs

> Task :app:stripDebugDebugSymbols
Unable to strip the following libraries, packaging them as they are: libplenty_notes.so. Run with --info option to learn more.

> Task :app:validateSigningDebug
> Task :app:writeDebugAppMetadata
> Task :app:writeDebugSigningConfigVersions
> Task :shell:checkDebugAarMetadata
> Task :shell:stripDebugDebugSymbols NO-SOURCE
> Task :shell:copyDebugJniLibsProjectAndLocalJars
> Task :shell:extractDebugAnnotations
> Task :shell:extractDeepLinksForAarDebug
> Task :shell:mergeDebugGeneratedProguardFiles
> Task :app:processDebugResources
> Task :shell:mergeDebugConsumerProguardFiles
> Task :app:dexBuilderDebug
> Task :shell:prepareDebugArtProfile
> Task :shell:prepareLintJarForPublish
> Task :app:mergeProjectDexDebug
> Task :shell:mergeDebugJavaResource
> Task :shell:syncDebugLibJars
> Task :shell:bundleDebugAar
> Task :shell:assembleDebug
> Task :app:mergeExtDexDebug
> Task :app:mergeLibDexDebug

> Task :app:packageDebug
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createDebugApkListingFileRedirect
> Task :app:assembleDebug
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_6-1797739723402.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-notes/plenty-notes/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 24s
63 actionable tasks: 63 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
/tmp/tmp.cHKy8aSkos: 1 file pushed, 0 skipped. 2.6 MB/s (189 bytes in 0.000s)
screenshots allowed
Added 5 notes
walk: large-text: Settings › Your data
walk: large-text: Settings › Your data › Choose what to export
walk: large-text: Settings › Your data › Choose what to import
walk: large-text: Settings › Your data › Transfer between devices
walk: large-text: Settings › Your data › Transfer between devices › Save to a folder
walk: large-text: Settings › Your data › Transfer between devices › Share
walk: large-text: Settings › Your data › Transfer between devices › Send to a device nearby
walk: large-text: Settings › Your data › Transfer between devices › From a file
walk: large-text: Settings › Your data › Bring in notes
walk: large-text: Settings › Your data › What's stored
walk: large-text: Settings › Notes folder
walk: large-text: Settings › Notes folder › Pick a folder
walk: large-text: Settings › Make it yours
walk: large-text: Settings › Make it yours › Add the New note widget
walk: large-text: Settings › Make it yours › Add the A note widget
walk: large-text: Settings › Make it yours › Add the Pinned notes widget
walk: large-text: Settings › Make it yours › Add the Quick Settings tile
walk: large-text: Settings › Make it yours › Widget style, Match the app
walk: large-text: Settings › Make it yours › Theme, Follow phone
walk: large-text: Settings › Make it yours › App colour
walk: large-text: Settings › Make it yours › Accent
walk: large-text: Settings › Make it yours › Same colours in every Plenty app
walk: large-text: Settings › Make it yours › Style, Plenty
walk: large-text: Settings › Make it yours › Corners, Round
walk: large-text: Settings › Make it yours › Spacing, Normal
walk: large-text: Settings › Make it yours › Names under the tabs, Always
walk: large-text: Settings › Format
walk: large-text: Settings › Format › Units, Region default: Metric
walk: large-text: Settings › Format › Temperature, Region default: Celsius (°C)
walk: large-text: Settings › Format › Currency, Region default: AUD
walk: large-text: Settings › Format › Thousands marks, $1,234.00
walk: large-text: Settings › Format › Energy, Region default: Kilojoules (kJ)
walk: large-text: Settings › Format › Date format, Region default: 20/12/2026
walk: large-text: Settings › Format › Time format, Region default: 12-hour
walk: large-text: Settings › Format › First day of the week, Region default: Monday
walk: large-text: Settings › About
walk: large-text: Settings › About › App version, 0.22.1
walk: large-text: Settings › About › Core version, 0.33.0
walk: large-text: Settings › About › Made by, Plenty Software
walk: large-text: Settings › About › What's new
walk: large-text: Settings › About › This copy isn't signed with Plenty Software's key. It may be a test copy, or it may have been changed. Get the app from the Plenty Apps repository in F-Droid to be sure.
walk: large-text: Settings › About › Privacy
looks at the screen: 564; shard 3 of 3 walked 5 of the 16 top-level Settings rows it saw
36 screenshots, 0 problems: out/report.md
```
