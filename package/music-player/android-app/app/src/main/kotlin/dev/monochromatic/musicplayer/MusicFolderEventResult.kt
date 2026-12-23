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
 * Answer of the opening, or of a look or a write.
 *
 * What:
 * `class MusicFolderEventResult` is filled by Rust field by field.
 * Why:
 * one object shape carries every answer; [kind] says which.
 *
 * Kind 1, opened: [paths] is the list a launch shows, with [durations], [gains] and [kinds] aligned;
 * [lastPath] is this device's last listening state, or null for none.
 *
 * Kind 2, a look or a write: [paths] are every path with a level now, with [gains] and [kinds] aligned;
 * [changedPaths] lost their level; [written] records reached the folder; [keptPaths] still wait.
 *
 * In both, a nonzero [errorCode] says that opening or writing failed.
 */
class MusicFolderEventResult {
    /** `1` opened, `2` a look or a write. */
    @JvmField var kind: Int = 0
    /** Zero, or the `MUSIC_FOLDER_ERROR_*` code of the failure. */
    @JvmField var errorCode: Int = 0
    /** The Linux error number, when Rust met the error on an open file; else zero. */
    @JvmField var errno: Int = 0
    /** The exception Kotlin caught, or one made from [errno]; null when the failure had neither. */
    @JvmField var failure: Throwable? = null
    /** Whether this installation had written this folder before. */
    @JvmField var earlierWriteWorked: Boolean = false
    /** Bytes the failed write needed; zero when nothing was being written. */
    @JvmField var bytesNeeded: Long = 0L
    /** Paths below the opened folder. */
    @JvmField var paths: Array<String> = emptyArray()
    /** Opened only: length in seconds aligned with [paths], NaN when unknown. */
    @JvmField var durations: DoubleArray = doubleArrayOf()
    /** Gains aligned with [paths], NaN when the track has no level. */
    @JvmField var gains: FloatArray = floatArrayOf()
    /** Level kinds aligned with [paths]: 0 estimate, 1 short track whole, 2 exact whole. */
    @JvmField var kinds: ByteArray = byteArrayOf()
    /** Measured true peaks aligned with [paths], NaN when the track has no level. */
    @JvmField var peaks: FloatArray = floatArrayOf()
    /** Reports only: whether this answers a look. */
    @JvmField var looked: Boolean = false
    /** Reports only: paths a length is known of. */
    @JvmField var lengthPaths: Array<String> = emptyArray()
    /** Reports only: lengths in seconds aligned with [lengthPaths]. */
    @JvmField var lengths: DoubleArray = doubleArrayOf()
    /** Paths whose old level no longer counts. */
    @JvmField var changedPaths: Array<String> = emptyArray()
    /** Paths of records still waiting to be written. */
    @JvmField var keptPaths: Array<String> = emptyArray()
    /** Count of records written. */
    @JvmField var written: Int = 0
    /** Count of records still waiting, the length of [keptPaths]. */
    @JvmField var kept: Int = 0
    /** Whether the own facts file had a damaged start. */
    @JvmField var damagedStart: Boolean = false
    /** Whether the own facts file had a newer format. */
    @JvmField var newerFormat: Boolean = false
    /** Opened only: path of the track last played here, or null. */
    @JvmField var lastPath: String? = null
    /** Position in [lastPath], in seconds. */
    @JvmField var lastPositionSeconds: Double = 0.0
    /** When [lastPath] was written, in nanoseconds since 1970. */
    @JvmField var lastWrittenAtNanos: Long = 0L
}
