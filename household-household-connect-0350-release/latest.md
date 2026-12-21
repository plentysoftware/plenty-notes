# household-household-connect-0350-release: success

- commit: 9dee13d7d11f812fc365ef9bc42b610ec5dd7640
- ref: household-connect-0350
- run: https://github.com/plentysoftware/plenty-notes/actions/runs/50803924476
- time: 2026-12-21T13:10:30Z

## Errors
```
```
## End of the log
```
> Task :shell:exportReleaseConsumerProguardFiles
> Task :app:processReleaseNavigationResources
> Task :app:parseReleaseLocalResources
> Task :app:generateReleaseRFile
> Task :app:javaPreCompileRelease
> Task :shell:prepareReleaseArtProfile
> Task :shell:bundleLibCompileToJarRelease
> Task :app:mergeReleaseArtProfile
> Task :app:compileReleaseKotlin NO-SOURCE
> Task :app:compileReleaseJavaWithJavac
> Task :app:mapReleaseSourceSetPaths
> Task :shell:writeReleaseAarMetadata
> Task :app:compileReleaseNavigationResources
> Task :app:checkReleaseAarMetadata
> Task :app:createReleaseCompatibleScreenManifests
> Task :app:extractDeepLinksRelease
> Task :shell:extractDeepLinksRelease
> Task :app:mergeReleaseResources
> Task :shell:mapReleaseSourceSetPaths
> Task :shell:compileReleaseLibraryResources
> Task :shell:bundleLibRuntimeToJarRelease
> Task :app:extractProguardFiles
> Task :app:compressReleaseJavaRes NO-SOURCE
> Task :shell:compressReleaseJavaRes NO-SOURCE

> Task :shell:processReleaseManifest
/home/runner/work/plenty-notes/plenty-notes/.household/plenty-connect/app/plenty-core/crates/plenty-shell/android/src/main/AndroidManifest.xml:135:9-136:96 Warning:
	activity#com.journeyapps.barcodescanner.CaptureActivity@android:screenOrientation was tagged at AndroidManifest.xml:135 to replace other declarations but no other declaration present

> Task :app:mergeReleaseJavaResource

> Task :app:processReleaseMainManifest
/home/runner/work/plenty-notes/plenty-notes/.household/plenty-connect/app/android/app/src/main/AndroidManifest.xml:7:86-119 Warning:
	android:extractNativeLibs should not be specified in this source AndroidManifest.xml file. See https://d.android.com/guide/topics/manifest/application-element#extractNativeLibs for more information.
The AGP Upgrade Assistant can remove the attribute from the AndroidManifest.xml file and update the build file accordingly. See https://d.android.com/studio/build/agp-upgrade-assistant for more information.

> Task :app:processReleaseManifest
> Task :app:mergeReleaseStartupProfile
> Task :app:generateReleaseAssets UP-TO-DATE
> Task :shell:generateReleaseAssets UP-TO-DATE
> Task :shell:mergeReleaseAssets
> Task :app:mergeReleaseAssets
> Task :app:compressReleaseAssets
> Task :app:extractReleaseVersionControlInfo
> Task :app:processReleaseManifestForPackage
> Task :shell:createFullJarRelease
> Task :shell:extractProguardFiles
> Task :app:processReleaseResources
> Task :shell:generateReleaseLintModel
> Task :app:mergeReleaseGeneratedProguardFiles
> Task :shell:prepareLintJarForPublish
> Task :app:generateReleaseLintVitalReportModel
> Task :app:expandReleaseArtProfileWildcards
> Task :shell:checkReleaseAarMetadata
> Task :shell:extractDeepLinksForAarRelease
> Task :shell:extractReleaseAnnotations
> Task :shell:mergeReleaseConsumerProguardFiles
> Task :shell:mergeReleaseJavaResource
> Task :shell:syncReleaseLibJars
> Task :shell:bundleReleaseLocalLintAar
> Task :shell:lintVitalAnalyzeRelease
> Task :shell:writeReleaseLintModelMetadata
> Task :app:lintVitalAnalyzeRelease
> Task :shell:generateReleaseLintVitalModel
> Task :app:lintVitalReportRelease
> Task :app:lintVitalRelease
> Task :app:collectReleaseDependencies
> Task :app:sdkReleaseDependencyData
> Task :app:writeReleaseAppMetadata
> Task :app:writeReleaseSigningConfigVersions
> Task :shell:stripReleaseDebugSymbols NO-SOURCE
> Task :shell:copyReleaseJniLibsProjectAndLocalJars
> Task :shell:bundleReleaseAar
> Task :shell:mergeReleaseResources
> Task :shell:verifyReleaseResources
> Task :shell:assembleRelease
> Task :app:minifyReleaseWithR8
> Task :app:convertShrunkResourcesToBinaryRelease
> Task :app:compileReleaseArtProfile
> Task :app:optimizeReleaseResources

> Task :app:packageRelease
There are no .so files available to package in the APK for armeabi-v7a.
There are no .so files available to package in the APK for arm64-v8a.

> Task :app:createReleaseApkListingFileRedirect
> Task :app:assembleRelease
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run_4-1797857857017.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-notes/plenty-notes/.household/plenty-connect/app/android/build/reports/problems/problems-report.html

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD SUCCESSFUL in 1m 1s
83 actionable tasks: 83 executed
Consider enabling configuration cache to speed up this build: https://docs.gradle.org/9.8.2/userguide/configuration_cache_enabling.html
- screenshots allowed in org.plentysoftware.notes before its first start (su)
Screen: normal, 1080x2400, text 1x (set up by the workflow)

## Plenty Connect app first

- screenshots allowed in org.plentysoftware.connect before its first start (su)

## light

- light: tab Folders: opened Not in a folder, 0 notes
- Settings > Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect: opened a new screen
- Settings > Plenty Connect > Join Plenty Connect > Yes, use Plenty Connect: opened a new screen

## Scenarios (checked on the server)

- first install, after the Plenty Connect app: {"devices": [["s1:7IlwYYamQ_6eOtS1MzRzXJfp-atHt7sa7tERSWopQTyQXTSz5g", "dev_1u4FhhHU.", "removed", null], ["s1:va8Bwyhj2aw-NmUfCnJNhxQCa1RUHaGMH4JRWSUNUaPzEmBzKwk", "dev_qswO_k_D.", "on", null], ["s1:UByrqQl4wCV7dk4CBC7b8gPfOCm494e0mOu7XVV_JvzO1vmFj79ma5j_MfHisnUftsbLdPfx", "dev_RU7_XCvL.", "on", null]], "records": {"notes": {"dev_RU7_XCvL.": 6, "dev_qswO_k_D.": 1}}}
- screenshots allowed in org.plentysoftware.notes before its first start (su)
- uninstalled and installed again: {"devices": [["s1:7IlwYYamQ_6eOtS1MzRzXJfp-atHt7sa7tERSWopQTyQXTSz5g", "dev_1u4FhhHU.", "removed", null], ["s1:va8Bwyhj2aw-NmUfCnJNhxQCa1RUHaGMH4JRWSUNUaPzEmBzKwk", "dev_qswO_k_D.", "on", null], ["s1:UByrqQl4wCV7dk4CBC7b8gPfOCm494e0mOu7XVV_JvzO1vmFj79ma5j_MfHisnUftsbLdPfx", "dev_RU7_XCvL.", "on", null]], "records": {"notes": {"dev_RU7_XCvL.": 6, "dev_qswO_k_D.": 1}}}
3 problems
```
