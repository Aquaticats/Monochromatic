// What the owner of the music folder's library needs from the library in the folder, and what it answers.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the owner, its stand-in in tests and the present facade share these types.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `FolderWalkResult` is what one walk of the chosen folder found, with whether it was whole.
// Why:      a walk is handed to the folder's library so the file in the folder follows what is there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `FolderPlace` is the last track and position of a folder.
// Why:      The folder's answer carries one and the owner hands it to whoever asks.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderPlace } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.FolderPlace

/** One level that stands in the music folder's file. */
// What:     `data class` is a record of values, compared by those values.
// Why:      the owner hands these to the table of gains.
//
// In TS you'd write (pseudocode):
// ```ts
// type MusicFolderLevel = { path: string; gain: number; kind: number };
// ```
internal data class MusicFolderLevel(
    /** Path below the opened folder. */
    val path: String,
    /** Gain that stands for the file. */
    val gain: Float,
    /** How the level was found, as the byte the native table takes. */
    val kind: Byte,
    /** Measured true peak as a linear amplitude, or null when not handed over. */
    val peak: Float? = null,
)

/** A write into the folder that failed, with what Kotlin knows about it. */
internal data class MusicFolderWriteFailureReport(
    /** Error code of the folder operation. */
    val errorCode: Int,
    /** Exception as Kotlin saw it, or null when none was carried over. */
    val failure: Throwable?,
    /** Whether an earlier write into this folder worked. */
    val earlierWriteWorked: Boolean,
    /** Bytes the write needed, or null when not known. */
    val bytesNeeded: Long?,
)

/**
 * What the folder's file holds of one file besides its path: what a walk would say of it.
 */
internal data class FileFacts(
    /** Size in bytes. */
    val sizeBytes: Long,
    /** Modification time in milliseconds since 1970, the unit a walk gives. */
    val modifiedMs: Long,
)

/**
 * What:
 * `sealed interface` is a closed union: an answer is one of the two classes inside and nothing else.
 * Why:
 * the owner handles every kind of answer, and the compiler says when one is missed.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type MusicFolderAnswer = Opened | Written;
 * ```
 */
internal sealed interface MusicFolderAnswer {
    /** The folder's file was read: the list it holds and the levels in it. */
    data class Opened(
        /** Paths below the opened folder of every file the list holds. */
        val paths: List<String>,
        /** Levels that stand in the file. */
        val levels: List<MusicFolderLevel>,
        /** Size and time by path of every file the list holds. */
        val facts: Map<String, FileFacts> = emptyMap(),
        /** Length in seconds by path, for every track the file holds one of. */
        val seconds: Map<String, Double> = emptyMap(),
        /** Whether the library could not be opened, so that no further answer comes. */
        val failed: Boolean = false,
        /** Last track and position this device wrote there, its track named by path only. */
        val lastPlace: FolderPlace? = null,
        /** Whether this is the first run of the file's rows; a long list comes in several answers, in its order. */
        val first: Boolean = true,
        /** Whether no run of rows follows. */
        val last: Boolean = true,
    ) : MusicFolderAnswer

    /** A look or a write was answered. It carries what changed since the answer before and takes nothing else away. */
    data class Written(
        /** Levels of the tracks in [paths] that carry one. */
        val levels: List<MusicFolderLevel>,
        /** Paths below the opened folder whose level no longer counts. */
        val noLongerCounting: List<String>,
        /** Number of records written. */
        val recordsWritten: Int,
        /** The failed write, or null when none failed. */
        val failure: MusicFolderWriteFailureReport?,
        /** Whether this answers a look. */
        val looked: Boolean = false,
        /** Paths of the records this write could not put into the folder, each named once. */
        val kept: List<String> = emptyList(),
        /** Length in seconds by path, for the tracks in [paths] that have one. */
        val seconds: Map<String, Double> = emptyMap(),
        /** Paths below the opened folder of the tracks whose facts were touched; one with no level and no length
         * here says that nothing about it counts any longer. */
        val paths: List<String> = emptyList(),
        /** Whether no more runs of the same answer's rows follow this one. */
        val last: Boolean = true,
    ) : MusicFolderAnswer
}

/**
 * What:
 * `interface` names calls without saying how they are done.
 * Why:
 * the present facade and the stand-in of the tests take it on alike; none of its calls but `nextEvent` waits.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * interface MusicFolderFacade {
 *   start(): void;
 *   nextEvent(): MusicFolderAnswer | null;
 *   look(walk: FolderWalkResult): void;
 *   trackUriOf(path: string): string | null;
 *   close(): void;
 * }
 * ```
 */
internal interface MusicFolderFacade {
    /** Takes the pairs of track URI and path the app holds from an earlier walk; called before [start]. */
    fun remember(tracks: List<Pair<String, String>>) = Unit

    /** Opens the library in the folder; called on the thread that then reads the answers. */
    fun start()

    /** Waits for the next answer; null once closed or once the library ended, and then for good. */
    fun nextEvent(): MusicFolderAnswer?

    /** Hands over one walk of the folder, whole or not, and returns at once. */
    fun look(walk: FolderWalkResult)

    /** Sends the last track and position into the folder's file and returns at once. */
    fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long)

    /** Track URI of one path below the opened folder, or null when the provider cannot name it yet. */
    fun trackUriOf(path: String): String?

    /** Told the list the app holds, so that an equal one kept for naming is let go of. */
    fun appHolds(rows: PackedTracks) {}

    /** Holds one measured level for the next write, and returns at once. */
    fun recordMeasured(level: MusicFolderMeasuredLevel) {}

    /** Asks for the held levels to be written, and returns at once. */
    fun flush() {}

    /** Ends the library, from any thread and more than once; nothing is opened again afterwards. */
    fun close()
}
