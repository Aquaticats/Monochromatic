package dev.monochromatic.musicplayer

/** Resolves the native code solely from the installed APK's libraries, once per class loader. */
private object LoadedPlayerLibrary {
    init {
        System.loadLibrary("musicplayer_native")
    }

    /** Touching this function runs the object's initializer once per class loader. */
    fun ensureLoaded() = Unit
}

/** Ensures the player library is loaded in this class loader, without loading another copy. */
internal fun loadPlayerLibrary() {
    LoadedPlayerLibrary.ensureLoaded()
}
