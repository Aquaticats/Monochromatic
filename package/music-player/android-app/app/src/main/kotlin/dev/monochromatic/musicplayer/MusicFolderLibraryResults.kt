// JNI-visible answer shapes of the Android music-folder library worker.

// What:     `package dev.monochromatic.musicplayer` places these classes beside MusicFolderCache.
// Why:      Rust builds them across JNI by class name and public fields.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

/**
 * Answer of opening the device's own cache files.
 *
 * @property errorCode result code, zero on success
 * @property paths launch list paths below the opened folder
 * @property gains gains aligned with [paths], NaN when unknown
 * @property kinds rank bytes aligned with [paths]
 * @property damagedStart whether the own facts file had a damaged start
 * @property newerFormat whether the own facts file had a newer format
 */
class MusicFolderOpenResult {
    /** Result code of opening. */
    @JvmField var errorCode: Int = 0
    /** Launch list paths below the opened folder. */
    @JvmField var paths: Array<String> = emptyArray()
    /** Gains aligned with [paths], NaN when unknown. */
    @JvmField var gains: FloatArray = floatArrayOf()
    /** Rank bytes aligned with [paths]. */
    @JvmField var kinds: ByteArray = byteArrayOf()
    /** Whether the own facts file had a damaged start. */
    @JvmField var damagedStart: Boolean = false
    /** Whether the own facts file had a newer format. */
    @JvmField var newerFormat: Boolean = false
}

/**
 * Answer of one look, takeover and flush on the worker.
 *
 * @property errorCode result code, zero on success
 * @property paths live paths carrying levels after the look
 * @property gains gains aligned with [paths]
 * @property kinds rank bytes aligned with [paths]
 * @property written count of records the single flush wrote
 */
class MusicFolderLookResult {
    /** Result code of the flush when it failed. */
    @JvmField var errorCode: Int = 0
    /** Live paths carrying levels after the look. */
    @JvmField var paths: Array<String> = emptyArray()
    /** Gains aligned with [paths]. */
    @JvmField var gains: FloatArray = floatArrayOf()
    /** Rank bytes aligned with [paths]. */
    @JvmField var kinds: ByteArray = byteArrayOf()
    /** Count of records the single flush wrote. */
    @JvmField var written: Int = 0
}
