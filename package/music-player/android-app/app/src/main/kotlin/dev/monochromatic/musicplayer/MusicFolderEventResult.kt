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
 * Answer of one opening or look event from the music-folder worker.
 *
 * What:
 * `class MusicFolderEventResult` carries either the opened answer or the looked answer through public fields.
 * Why:
 * one event object lets Kotlin poll every worker answer without blocking a caller thread.
 *
 * @property kind event kind: `1` opened, `2` looked
 * @property errorCode result code, zero on success
 * @property paths launch list paths for opened, live paths with levels for looked
 * @property gains gains aligned with [paths], NaN when unknown
 * @property kinds rank bytes aligned with [paths]
 * @property changedPaths paths below the opened folder whose old level must leave the table
 * @property keptPaths paths below the opened folder of records a failed flush kept
 * @property written count of records the single flush wrote
 * @property kept count of records a failed flush kept in memory
 * @property damagedStart whether the own facts file had a damaged start
 * @property newerFormat whether the own facts file had a newer format
 */
class MusicFolderEventResult {
    /** Event kind: `1` opened, `2` looked. */
    @JvmField var kind: Int = 0
    /** Result code of opening or of the flush. */
    @JvmField var errorCode: Int = 0
    /** Paths below the opened folder. */
    @JvmField var paths: Array<String> = emptyArray()
    /** Gains aligned with [paths], NaN when unknown. */
    @JvmField var gains: FloatArray = floatArrayOf()
    /** Rank bytes aligned with [paths]. */
    @JvmField var kinds: ByteArray = byteArrayOf()
    /** Paths whose old level must leave the gain table. */
    @JvmField var changedPaths: Array<String> = emptyArray()
    /** Paths of records a failed flush kept in memory. */
    @JvmField var keptPaths: Array<String> = emptyArray()
    /** Count of records the single flush wrote. */
    @JvmField var written: Int = 0
    /** Count of records a failed flush kept in memory. */
    @JvmField var kept: Int = 0
    /** Whether the own facts file had a damaged start. */
    @JvmField var damagedStart: Boolean = false
    /** Whether the own facts file had a newer format. */
    @JvmField var newerFormat: Boolean = false
}
