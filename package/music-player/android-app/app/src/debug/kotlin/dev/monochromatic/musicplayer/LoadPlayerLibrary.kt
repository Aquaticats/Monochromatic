package dev.monochromatic.musicplayer

import java.io.File

/**
 * Android loads the packaged library by name. A Robolectric sandbox needs its own copy:
 * the JVM refuses to associate one native file with two different class loaders.
 * Only the host test task supplies the path, inside its private build output.
 */
internal fun loadPlayerLibrary() {
    /** Unset on Android, including debug installs. */
    val host = System.getProperty("musicplayer.test.headingLibrary")
    if (host == null) {
        System.loadLibrary("musicplayer_native")
        return
    }
    /** Absolute path of the host artifact built by Gradle. */
    val original = File(host)
    /** The class loader owns this copy until its test worker exits. */
    val copy = File.createTempFile("heading-", "-" + original.name, original.parentFile)
    copy.deleteOnExit()
    original.copyTo(copy, overwrite = true)
    System.load(copy.absolutePath)
}
