// Pure decision for why a write into the chosen folder failed on Android, and which notice the app shows.
// The gathering of Android facts lives in its own main-package file, as on desktop.

// What:     `package dev.monochromatic.musicplayer.core` places this decision beside the notice wording it selects.
// Why:      The decision uses only plain values, so host JVM tests check every branch without an Android device.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `enum class ReadOnlyFolderWriteErrorKind` groups the failed-write causes the decision can read.
// Why:      The provider layer maps Android exceptions into these classes so the decision stays free of Android
//           types.
//
// In TS you'd write (pseudocode):
// ```ts
// type ReadOnlyFolderWriteErrorKind = "READ_ONLY_FILE_SYSTEM" | "INPUT_OUTPUT" | ...;
// ```
/** Classes of failed write the Android decision reads. */
enum class ReadOnlyFolderWriteErrorKind {
    /** The operating system answered the read-only file system error. */
    READ_ONLY_FILE_SYSTEM,
    /** The operating system answered an input/output error. */
    INPUT_OUTPUT,
    /** The full-card error code or a no-space error was reported. */
    STORAGE_FULL,
    /** A permission or security refusal. */
    PERMISSION_DENIED,
    /** The provider's folder flags do not offer creating files. */
    CREATE_UNSUPPORTED,
    /** The folder or its root was missing. */
    MISSING_FOLDER,
    /** The provider refused the write with its own message. */
    REFUSED_WRITE,
    /** Any other failure, which settles no cause by itself. */
    OTHER,
}

// What:     `data class ReadOnlyFolderWriteFailureFacts` holds the Android facts the decision reads.
// Why:      One immutable value lets tests rebuild each audited situation without a provider or storage.
//
// In TS you'd write (pseudocode):
// ```ts
// type ReadOnlyFolderWriteFailureFacts = {
//   chosenFolderRemembered: boolean; chosenFolderGrantHeld: boolean; errorKind: ReadOnlyFolderWriteErrorKind;
//   folderSupportsCreate: boolean | null; providerIsSystemStorage: boolean; providerAppName: string | null;
//   cardWriteProtected: boolean | null; networkFileSystem: boolean | null;
//   bytesAvailable: number | null; bytesNeeded: number | null; earlierWriteWorked: boolean; systemReason: string;
// };
// ```
/** Facts about a failed folder write, gathered separately from deciding its situation. */
data class ReadOnlyFolderWriteFailureFacts(
    /** Whether this app remembers a chosen folder; false means the library is Android's media library. */
    val chosenFolderRemembered: Boolean,
    /** Whether a persisted grant still backs the remembered folder. */
    val chosenFolderGrantHeld: Boolean,
    /** The failed write classified into the classes the decision reads. */
    val errorKind: ReadOnlyFolderWriteErrorKind,
    /** What the folder and its volume answered when asked after the failure. */
    val folderAnswer: FolderAnswer = FolderAnswer.THERE,
    /** Whether the folder's provider advertises creating files, or null when that could not be read. */
    val folderSupportsCreate: Boolean? = null,
    /** Whether the folder's provider is Android's own external storage provider. */
    val providerIsSystemStorage: Boolean = true,
    /** The label of the provider's application, or null when no application could be reached. */
    val providerAppName: String? = null,
    /** Whether an unambiguous write-protection fact said the card's lock is on; null when unknown. */
    val cardWriteProtected: Boolean? = null,
    /** Whether an unambiguous network-file-system fact said the folder is shared; null when unknown. */
    val networkFileSystem: Boolean? = null,
    /** Bytes left on the folder's storage, or null when it could not be measured. */
    val bytesAvailable: Long? = null,
    /** Bytes the failed file needed, or null when the caller did not know. */
    val bytesNeeded: Long? = null,
    /** Whether an earlier write into that folder worked; the caller passes this in. */
    val earlierWriteWorked: Boolean = false,
    /** The system's own reason for the notice's last text; never carries a folder or track name. */
    val systemReason: String = "",
)

// What:     `sealed interface ReadOnlyFolderWriteFailure` is the answer for one failed folder write.
// Why:      A chosen folder that is gone is none of the notice situations, so its answer has its own variant.
//
// In TS you'd write (pseudocode):
// ```ts
// type ReadOnlyFolderWriteFailure =
//   | { kind: "situation"; situation: ReadOnlyFolderSituation; appName: string; systemReason: string }
//   | { kind: "chosenFolderGone" }
//   | { kind: "folderNotThere" };
// ```
/** Answer to why a write into a folder failed. */
sealed interface ReadOnlyFolderWriteFailure {
    /** One notice situation with the two optional text inputs it may need. */
    data class Situation(
        /** Which notice situation the facts settle. */
        val situation: ReadOnlyFolderSituation,
        /** Name of the other app for [ReadOnlyFolderSituation.APP_TAKES_NO_FILES], else empty. */
        val appName: String = "",
        /** System's reason for [ReadOnlyFolderSituation.ANYTHING_ELSE], else empty. */
        val systemReason: String = "",
    ) : ReadOnlyFolderWriteFailure

    /** A chosen folder was remembered, but it is gone or its grant was taken away. */
    data object ChosenFolderGone : ReadOnlyFolderWriteFailure

    /** The folder or its drive is away or unread, so the failure says nothing about whether it can be written. */
    data object FolderNotThere : ReadOnlyFolderWriteFailure
}

// What:     `fun decideReadOnlyFolderWriteFailure(facts)` selects the situation or chosen-folder-gone answer.
// Why:      Only the facts listed in the design select a situation; everything else keeps the last text.
//
// In TS you'd write (pseudocode):
// ```ts
// function decideReadOnlyFolderWriteFailure(facts: ReadOnlyFolderWriteFailureFacts): ReadOnlyFolderWriteFailure {
//   /* ordered checks below */
// }
// ```
/**
 * Decides the answer for one failed folder write from [facts] alone.
 *
 * @param facts gathered Android facts about the failed write
 * @return the chosen situation with its text input, [ReadOnlyFolderWriteFailure.ChosenFolderGone] or
 *   [ReadOnlyFolderWriteFailure.FolderNotThere]
 */
fun decideReadOnlyFolderWriteFailure(
    facts: ReadOnlyFolderWriteFailureFacts,
): ReadOnlyFolderWriteFailure {
    // What:     No remembered folder means the library is Android's media library, not a folder write failure.
    // Why:      The design gives the media library its own text and never calls it a chosen folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!facts.chosenFolderRemembered) return { situation: "MEDIA_LIBRARY" };
    // ```
    if (!facts.chosenFolderRemembered) {
        return ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.MEDIA_LIBRARY)
    }
    // What:     `!=` compares two cases of the `enum`; `&&` is TS's `&&`.
    // Why:      A folder whose drive is out, that gives no answer or that may not be read has not refused a write.
    //           Only a folder that is there and refuses brings a message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.chosenFolderGrantHeld && facts.folderAnswer !== "THERE") return { kind: "folderNotThere" };
    // ```
    if (facts.chosenFolderGrantHeld && facts.folderAnswer != FolderAnswer.THERE) {
        return ReadOnlyFolderWriteFailure.FolderNotThere
    }
    // What:     A remembered folder without its grant, or a missing root, is chosen-folder-gone.
    // Why:      Android's grant list alone cannot tell a gone folder from the media library, so no media text is shown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!facts.chosenFolderGrantHeld || facts.errorKind === "MISSING_FOLDER") return { kind: "chosenFolderGone" };
    // ```
    if (!facts.chosenFolderGrantHeld || facts.errorKind == ReadOnlyFolderWriteErrorKind.MISSING_FOLDER) {
        return ReadOnlyFolderWriteFailure.ChosenFolderGone
    }
    // What:     A non-system provider whose folder does not offer creating files is called another app.
    // Why:      The audit saw the missing DIR_SUPPORTS_CREATE flag and the provider's application label tell this
    //           apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!facts.providerIsSystemStorage && facts.folderSupportsCreate === false && facts.providerAppName?.trim()) {
    //   return { situation: "APP_TAKES_NO_FILES", appName: facts.providerAppName.trim() };
    // }
    // ```
    if (!facts.providerIsSystemStorage
        && (facts.folderSupportsCreate == false || facts.errorKind == ReadOnlyFolderWriteErrorKind.CREATE_UNSUPPORTED)
    ) {
        // What:     `appName` is the provider's application label, trimmed, or blank when it is missing or blank.
        // Why:      The text names that app, and a missing name falls back to the last text instead of a blank
        //           sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const appName = facts.providerAppName?.trim() ?? "";
        // ```
        /** Provider application label, trimmed, or empty when the facts carry none. */
        val appName: String = facts.providerAppName?.trim().orEmpty()
        if (appName.isNotEmpty()) {
            return ReadOnlyFolderWriteFailure.Situation(
                situation = ReadOnlyFolderSituation.APP_TAKES_NO_FILES,
                appName = appName,
            )
        }
    }
    // What:     An unambiguous card write-protection fact selects the card text.
    // Why:      The audit could not produce it, so only a fact that cannot mean anything else may select it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.cardWriteProtected === true) return { situation: "CARD_WRITE_PROTECTED" };
    // ```
    if (facts.cardWriteProtected == true) {
        return ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.CARD_WRITE_PROTECTED)
    }
    // What:     An unambiguous network-file-system fact selects the shared folder text.
    // Why:      The audit could not tell a remote provider from a local one, so only such a fact may select it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.networkFileSystem === true) return { situation: "SHARED_FOLDER" };
    // ```
    if (facts.networkFileSystem == true) {
        return ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.SHARED_FOLDER)
    }
    // What:     A drive with less room left than the failed file needed is full.
    // Why:      The audit found the error alone does not say it, so only the room comparison can select it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.bytesAvailable !== null && facts.bytesNeeded !== null && facts.bytesNeeded > 0
    //     && facts.bytesAvailable < facts.bytesNeeded) return { situation: "FULL_DRIVE" };
    // ```
    if (facts.bytesAvailable != null
        && facts.bytesNeeded != null
        && facts.bytesNeeded > 0
        && facts.bytesAvailable < facts.bytesNeeded
    ) {
        return ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.FULL_DRIVE)
    }
    // What:     `!` is "not". Another app's provider names no volume whose room could be measured.
    // Why:      there its own "no space left" is all that can be known, and it is the true reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!facts.providerIsSystemStorage && facts.errorKind === "STORAGE_FULL") return { situation: "FULL_DRIVE" };
    // ```
    if (!facts.providerIsSystemStorage && facts.errorKind == ReadOnlyFolderWriteErrorKind.STORAGE_FULL) {
        return ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.FULL_DRIVE)
    }
    // What:     A read-only or input/output error after an earlier write worked means the drive turned read-only.
    // Why:      The design requires that passed-in earlier-write fact before saying a drive changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.earlierWriteWorked && (facts.errorKind === "READ_ONLY_FILE_SYSTEM"
    //     || facts.errorKind === "INPUT_OUTPUT")) return { situation: "DRIVE_BECAME_READ_ONLY" };
    // ```
    if (facts.earlierWriteWorked
        && (facts.errorKind == ReadOnlyFolderWriteErrorKind.READ_ONLY_FILE_SYSTEM
            || facts.errorKind == ReadOnlyFolderWriteErrorKind.INPUT_OUTPUT)
    ) {
        return ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.DRIVE_BECAME_READ_ONLY)
    }
    // What:     Any other refused write after an earlier write worked means the folder could be written before.
    // Why:      The caller's earlier-write flag is the installation's cache file being there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.earlierWriteWorked) return { situation: "FOLDER_COULD_BE_WRITTEN_BEFORE" };
    // ```
    if (facts.earlierWriteWorked) {
        return ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.FOLDER_COULD_BE_WRITTEN_BEFORE)
    }
    // What:     The last text stands with the gathered, name-free system reason.
    // Why:      No sign settled another situation, and the design says no cause is guessed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { situation: "ANYTHING_ELSE", systemReason: facts.systemReason };
    // ```
    return ReadOnlyFolderWriteFailure.Situation(
        situation = ReadOnlyFolderSituation.ANYTHING_ELSE,
        systemReason = facts.systemReason,
    )
}
