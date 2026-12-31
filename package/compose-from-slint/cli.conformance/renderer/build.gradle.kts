// Root build file of the bench's small Android module. The versions match the music player's Android app so the
// bench renders with the Compose and Robolectric the player itself renders with.
buildscript {
    dependencies {
        classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:${libs.versions.kotlin.get()}")
    }
}

plugins {
    id("com.android.application") version "9.5.3" apply false
    alias(libs.plugins.kotlin.compose) apply false
}
