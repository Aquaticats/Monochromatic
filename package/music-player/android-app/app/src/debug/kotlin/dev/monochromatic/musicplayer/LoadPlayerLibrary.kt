package dev.monochromatic.musicplayer

import java.io.File

/**
 * Loads the player library exactly once for this class loader.
 *
 * Android loads the packaged library by name. A Robolectric sandbox needs its own copy:
 * the JVM refuses to associate one native file with two different class loaders.
 * Loading a fresh copy at every call makes the JVM choose among the copies by path order,
 * so a later native method can link into a copy whose generated scaffolding was never initialized.
 * Only the host test task supplies the path, inside its private build output.
 */
private object LoadedPlayerLibrary {
    init {
        /** Unset on Android, including debug installs. */
        val host = System.getProperty("musicplayer.test.headingLibrary")
        if (host == null) {
            System.loadLibrary("musicplayer_native")
        } else {
            /** Absolute path of the host artifact built by Gradle. */
            val original = File(host)
            /** The class loader owns this copy until its test worker exits. */
            val copy = File.createTempFile("heading-", "-" + original.name, original.parentFile)
            copy.deleteOnExit()
            original.copyTo(copy, overwrite = true)
            System.load(copy.absolutePath)
        }
    }

    /** Touching this function runs the object's initializer once per class loader. */
    fun ensureLoaded() = Unit
}

/** Ensures the player library is loaded in this class loader, without loading another copy. */
internal fun loadPlayerLibrary() {
    LoadedPlayerLibrary.ensureLoaded()
}
