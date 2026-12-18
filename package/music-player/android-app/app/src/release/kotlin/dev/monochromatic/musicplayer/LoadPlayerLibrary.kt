package dev.monochromatic.musicplayer

/** Resolve the native code solely from the installed APK's libraries. */
internal fun loadPlayerLibrary() {
    System.loadLibrary("musicplayer_native")
}
