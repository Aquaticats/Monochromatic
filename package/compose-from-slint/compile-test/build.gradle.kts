// Root build file of the small Android island that compiles the generator's Kotlin and draws OpenPill under
// Robolectric. AGP 9 runs Kotlin through its built-in support, so the Compose compiler plugin is layered on in :app.
buildscript {
    dependencies {
        // What:     `classpath(...)` adds the Kotlin Gradle plugin to the root build's plugin classpath.
        // Why:      The Compose compiler plugin in :app must match the Kotlin compiler version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // build.pluginClasspath.add("org.jetbrains.kotlin:kotlin-gradle-plugin:2.5.0");
        // ```
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:${libs.versions.kotlin.get()}")
    }
}

plugins {
    id("com.android.application") version "9.5.3" apply false
    alias(libs.plugins.kotlin.compose) apply false
}
