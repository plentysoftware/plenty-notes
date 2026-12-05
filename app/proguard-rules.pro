# Markwon uses commonmark; keep its node classes (used by reflection in some extensions)
-keep class org.commonmark.** { *; }
-dontwarn org.commonmark.**

# Markwon's image plugin can use GIF, SVG and network loaders; Plenty Notes uses none of them (pictures come from
# the note's own folder), so they aren't in the app
-dontwarn pl.droidsonroids.gif.**
-dontwarn com.caverock.androidsvg.**
-dontwarn okhttp3.**
-dontwarn io.noties.markwon.image.gif.**
-dontwarn io.noties.markwon.image.svg.**
-dontwarn io.noties.markwon.image.network.**
