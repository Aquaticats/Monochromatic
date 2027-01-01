// Root build file of the Compose support module. The Android Gradle Plugin (AGP) 9 runs Kotlin through its built-in
// Kotlin support, so only the Compose compiler plugin is applied in :support. Kotlin Gradle plugin is raised to the
// version beside the Compose compiler plugin, as in the music player's Android app.
buildscript {
    dependencies {
        // What: `classpath(...)` adds the Kotlin Gradle plugin to the root build's plugin classpath, where it
        // outranks the version AGP 9 requires.
        // Why: the Compose compiler plugin must match the Kotlin compiler version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // build.pluginClasspath.add("org.jetbrains.kotlin:kotlin-gradle-plugin:2.5.0");
        // ```
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:${libs.versions.kotlin.get()}")
    }
}

plugins {
    id("com.android.library") version "9.5.3" apply false
    alias(libs.plugins.kotlin.compose) apply false
}
