// What a notification about something that came about by itself says (decision D148).

// What:     `package dev.monochromatic.musicplayer.core` places the words beside the other pure logic.
// Why:      The words and the kinds use no Android type, so the host JVM reads them as they are.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `enum class SystemNoticeKind` is a closed set of named values, like a TypeScript string union.
// Why:      Each kind has its own notification, so a later one never replaces another kind's.
//
// In TS you'd write (pseudocode):
// ```ts
// type SystemNoticeKind = "MEASURING_AGAIN" | "SOUND_OUTPUT_LOST" | "SELECTED_TRACK_REMOVED" | "LAST_TRACK";
// ```
/** The things the player tells the system about besides measuring, unreadable files and folders. */
enum class SystemNoticeKind {
    /** A keystore does not answer, so tracks are measured again; lasts until they are measured. */
    MEASURING_AGAIN,

    /** The sound output went away while nobody touched the app; lasts until it opens again. */
    SOUND_OUTPUT_LOST,

    /** The selected track's file is no longer in the folder. */
    SELECTED_TRACK_REMOVED,

    /** The track that was selected when the app was left could not be opened again. */
    LAST_TRACK_NOT_REOPENED,
}

// What:     `data class SystemNotice(...)` is a plain record compared field by field.
// Why:      The code that posts takes one value, whichever kind it is.
//
// In TS you'd write (pseudocode):
// ```ts
// type SystemNotice = { kind: SystemNoticeKind; title: string; text: string | null };
// ```
/** One notification's words. */
data class SystemNotice(
    /** Which notification this is. */
    val kind: SystemNoticeKind,
    /** Bold first line. */
    val title: String,
    /** Line under the title, or null when the title says it all. */
    val text: String?,
)

/** Returns the notice of tracks being measured again because no keystore answers. */
fun measuringAgainNotice(): SystemNotice = SystemNotice(
    kind = SystemNoticeKind.MEASURING_AGAIN,
    title = "Measuring again",
    text = "Your keystore isn't answering, so earlier results can't be read yet",
)

/** Returns the notice of a sound output lost while nobody touched the app. */
fun soundOutputLostNotice(): SystemNotice = SystemNotice(
    kind = SystemNoticeKind.SOUND_OUTPUT_LOST,
    title = NO_SOUND_OUTPUT_TEXT,
    text = "The sound output could not be opened. Press Play to try again.",
)

/**
 * Returns the notice of the selected file being gone.
 *
 * @param fileName bare name of the file
 * @param wasPlaying whether the track was sounding, which the text then says has stopped
 * @return the notice
 */
fun selectedTrackRemovedNotice(fileName: String, wasPlaying: Boolean): SystemNotice = SystemNotice(
    kind = SystemNoticeKind.SELECTED_TRACK_REMOVED,
    title = "Track removed",
    text = if (wasPlaying) {
        "$fileName was removed from the folder, so playback stopped."
    } else {
        "$fileName was removed from the folder."
    },
)

/** Returns the notice of the last track that could not be opened again. */
fun lastTrackNotReopenedNotice(): SystemNotice = SystemNotice(
    kind = SystemNoticeKind.LAST_TRACK_NOT_REOPENED,
    title = KEYSTORE_NOTICE_LAST_TRACK_TEXT,
    text = null,
)

/** Words for a missing sound output, in the line under the track title and on its notification. */
const val NO_SOUND_OUTPUT_TEXT: String = "No sound output"
