# screens-ci-speed-dark: success

- commit: 4d39413fcbc2772816464e291c97eea8d13b5a4e
- ref: ci-speed
- run: https://github.com/plentysoftware/plenty-notes/actions/runs/50578991765
- time: 2026-12-20T04:37:28Z

## Errors
```
```
## End of the log
```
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
/tmp/tmp.1qrNU5fqik: 1 file pushed, 0 skipped. 3.4 MB/s (189 bytes in 0.000s)
screenshots allowed
Added 5 notes
walk: dark: Settings › Other ways to sync
walk: dark: Settings › Other ways to sync › Sync with another device, Off
walk: dark: Settings › Other ways to sync › Sync with another device, Off › Pair a device
walk: dark: Settings › Other ways to sync › Sync through a folder, Off
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Choose folder, None
walk: dark: Settings › Other ways to sync › Sync through a folder, Off › Lock the sync files, With the backup password
walk: dark: Settings › Backups
walk: dark: Settings › Backups › Backup folder, Not chosen
walk: dark: Settings › Backups › How often, Off
walk: dark: Settings › Backups › Keep, The newest 7
walk: dark: Settings › Backups › Password for backups
walk: dark: Settings › Backups › Cancel
walk: dark: Settings › Backups › Back up now, Never
walk: dark: Settings › Notes folder
walk: dark: Settings › Notes folder › Pick a folder
walk: dark: Settings › Permissions
walk: dark: Settings › Permissions › Camera, Not allowed. Take a photo for a note, and scan a code to join Plenty Connect or for Transfer between devices.
walk: dark: Settings › Permissions › App permissions
walk: dark: Settings › Accessibility
walk: dark: Settings › Accessibility › Text size, Normal
walk: dark: Settings › Accessibility › Bold text. Heavier letters everywhere, easier to read.
walk: dark: Settings › Accessibility › Bold text
walk: dark: Settings › Accessibility › High contrast
walk: dark: Settings › Accessibility › Easier reading spacing. More space between letters and lines. Can help with dyslexia.
walk: dark: Settings › Accessibility › Easier reading spacing
walk: dark: Settings › Accessibility › Show ticks on switches
walk: dark: Settings › Accessibility › Bigger buttons. Every button, tab and row at least finger-sized.
walk: dark: Settings › Accessibility › Bigger buttons
walk: dark: Settings › Accessibility › No swiping. Nothing happens by swiping; use the buttons instead.
walk: dark: Settings › Accessibility › No swiping
walk: dark: Settings › Accessibility › Less motion
walk: dark: Settings › Accessibility › Messages stay longer. Short messages at the bottom of the screen stay longer.
walk: dark: Settings › Accessibility › Messages stay longer
walk: dark: Settings › Accessibility › Phone's accessibility settings
walk: dark: Settings › Format
walk: dark: Settings › Format › Units, Region default: Metric
walk: dark: Settings › Format › Temperature, Region default: Celsius (°C)
walk: dark: Settings › Format › Currency, Region default: AUD
walk: dark: Settings › Format › Thousands marks, $1,234.00
walk: dark: Settings › Format › Energy, Region default: Kilojoules (kJ)
walk: dark: Settings › Format › Date format, Region default: 20/12/2026
walk: dark: Settings › Format › Time format, Region default: 12-hour
walk: dark: Settings › Format › First day of the week, Region default: Monday
walk: dark: Settings › Help
walk: dark: Settings › Plenty Software
looks at the screen: 415; shard 2 of 2 walked 8 of the 16 top-level Settings rows it saw
45 screenshots, 0 problems: out/report.md
```
