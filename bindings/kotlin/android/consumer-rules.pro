# JNA finds classes and fields by reflection, and so does the code UniFFI
# generates on top of it.
-dontwarn java.awt.*
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { public *; }
-keep class io.github.getkenning.engine.** { *; }
