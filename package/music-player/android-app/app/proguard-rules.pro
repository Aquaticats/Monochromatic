# R8 rules for the release build (isMinifyEnabled in build.gradle.kts).
#
# The JVM looks up the engine and heading entry points by their mangled native names.
-keepclasseswithmembers,includedescriptorclasses class dev.monochromatic.musicplayer.NativeBridge {
    native <methods>;
}

# The text solver calls back synchronously into Compose for glyph measurements and the final lines.
-keepclassmembers class dev.monochromatic.musicplayer.HeadingMetrics {
    long ink(int, java.lang.String, float);
    float[] advances(int, java.lang.String);
    void place(int, java.lang.String, int, int, int, float);
}

# The cache actor asks this opener for a detached descriptor while trying Opus locks.
-keepclassmembers class dev.monochromatic.musicplayer.PeakCacheFileOpener {
    int openFd(java.lang.String);
}
