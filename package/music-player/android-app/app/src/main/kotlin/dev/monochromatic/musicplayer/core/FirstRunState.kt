// What:     `package dev.monochromatic.musicplayer.core` places the first-run copy beside the
//           other platform-independent core logic.
// Why:      The states and their copy can be tested on the host JVM without a Compose runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `const val ALLOW_ACCESS_LABEL: String` names the filled action that asks for music access.
// Why:      The copy and the pane both refer to this label, so one constant keeps them in step.
//
// In TS you'd write (pseudocode):
// ```ts
// const ALLOW_ACCESS_LABEL = "Allow access";
// ```
/** Label of the action that asks Android for access to music on this device. */
const val ALLOW_ACCESS_LABEL: String = "Allow access"

// What:     `const val OPEN_FOLDER_LABEL: String` names the action that chooses another folder.
// Why:      Two states offer this action, and the pane maps the label to one callback.
//
// In TS you'd write (pseudocode):
// ```ts
// const OPEN_FOLDER_LABEL = "Open a folder";
// ```
/** Label of the action that opens the folder picker. */
const val OPEN_FOLDER_LABEL: String = "Open a folder"

// What:     `enum class FirstRunState` declares the first-run screens.
// Why:      Each screen explains why the open source shows no track, and the set is closed.
//
// In TS you'd write (pseudocode):
// ```ts
// type FirstRunState = "NOT_ASKED" | "DECLINED" | "SYSTEM_NO_AUDIO" | "LIBRARY_UNAVAILABLE" | "FOLDER_NO_AUDIO" |
//   "FOLDER_UNAVAILABLE";
// ```
/** Names the messages shown where the tracks would be when the open library cannot be read or holds no audio. */
enum class FirstRunState {
    // What:     `NOT_ASKED` is the entry for a person who has not been asked for access yet.
    // Why:      The app never opens the permission prompt by itself (D151), so before the first press nothing was
    //           refused and the screen must not say so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // NOT_ASKED = "NOT_ASKED",
    // ```
    /** Access to music on this device was never asked for, and no folder is held. */
    NOT_ASKED,

    // What:     `DECLINED` is the entry for refused access.
    // Why:      Access refused to the device library, which stays open as the library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // DECLINED = "DECLINED",
    // ```
    /** The device music library is open, but Android has not granted access to music on this device. */
    DECLINED,

    // What:     `SYSTEM_NO_AUDIO` is the second entry of the enum.
    // Why:      The device library was read completely and holds no audio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // SYSTEM_NO_AUDIO = "SYSTEM_NO_AUDIO",
    // ```
    /** The device music library was read completely and holds no audio. */
    SYSTEM_NO_AUDIO,

    // What:     `LIBRARY_UNAVAILABLE` is the fourth entry of the enum.
    // Why:      A failed device-library query says nothing about whether the device has music.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // LIBRARY_UNAVAILABLE = "LIBRARY_UNAVAILABLE",
    // ```
    /** The device music library could not be read, so its contents are unknown rather than empty. */
    LIBRARY_UNAVAILABLE,

    // What:     `FOLDER_NO_AUDIO` is the third entry of the enum.
    // Why:      The chosen folder was read completely and holds no supported audio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // FOLDER_NO_AUDIO = "FOLDER_NO_AUDIO",
    // ```
    /** The chosen folder was read completely and holds no supported audio file. */
    FOLDER_NO_AUDIO,

    // What:     `FOLDER_UNAVAILABLE` is the entry for a chosen folder whose read failed.
    // Why:      A drive that is gone, a folder that does not answer and access taken away leave no track, and none
    //           of them says the folder holds no audio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // FOLDER_UNAVAILABLE = "FOLDER_UNAVAILABLE",
    // ```
    /** The chosen folder could not be read, so its contents are unknown rather than empty. */
    FOLDER_UNAVAILABLE,

    // What:     `FOLDER_ACCESS_TAKEN` is the entry for a chosen folder whose grant is gone.
    // Why:      The person did this in Android's settings (D148), and only opening the folder again undoes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // FOLDER_ACCESS_TAKEN = "FOLDER_ACCESS_TAKEN",
    // ```
    /** The app may no longer read the chosen folder, so nothing is known about its contents. */
    FOLDER_ACCESS_TAKEN,
}

// What:     `data class FirstRunCopy(...)` is the immutable copy for one first-run state.
// Why:      The pane draws exactly these strings and actions, and tests compare them directly.
//
// In TS you'd write (pseudocode):
// ```ts
// type FirstRunCopy = { title: string; body: string; primaryAction: string; secondaryAction: string | null };
// ```
/** Display copy and action labels for one first-run state. */
data class FirstRunCopy(
    // What:     `val title: String` is the headline of the state.
    // Why:      The headline names the source the state is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // title: string;
    // ```
    /** Headline that names the source the state is about. */
    val title: String,
    // What:     `val body: String` is the explanation under the headline.
    // Why:      The body says what is open and what the actions do, without claiming more than was checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // body: string;
    // ```
    /** Explanation of the open source and what the actions do. */
    val body: String,
    // What:     `val primaryAction: String` is the label of the filled button.
    // Why:      Every state has one action that leads on; the header already holds Settings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // primaryAction: string;
    // ```
    /** Label of the filled action. */
    val primaryAction: String,
    // What:     `val secondaryAction: String?` is the label of the outlined button beside it, or null when none.
    // Why:      Only the two states without access have a second way on: a folder, which needs no permission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // secondaryAction: string | null;
    // ```
    /** Label of the outlined action, or null when the state has one action. */
    val secondaryAction: String?,
)

// What:     `private fun nonBlankFolderName(folderName: String?): String` returns a usable folder name.
// Why:      A missing or blank name would print an empty headline, so the function throws instead.
//
// In TS you'd write (pseudocode):
// ```ts
// function nonBlankFolderName(folderName: string | null): string {
//   if (folderName === null || folderName.trim() === "") throw new Error("Folder name is required");
//   return folderName;
// }
// ```
/**
 * Returns the folder name when it is present and not blank.
 *
 * @param folderName name supplied by the caller
 * @return the same name, unchanged
 * @throws IllegalArgumentException when the name is null or blank
 */
private fun nonBlankFolderName(folderName: String?): String {
    if (folderName == null || folderName.isBlank()) {
        throw IllegalArgumentException("The folder no-audio state needs a non-blank folder name.")
    }
    return folderName
}

// What:     `fun firstRunCopy(state: FirstRunState, folderName: String?): FirstRunCopy` returns the copy.
// Why:      One pure function owns every string, so the pane and the tests read the same source.
//
// In TS you'd write (pseudocode):
// ```ts
// function firstRunCopy(state: FirstRunState, folderName: string | null): FirstRunCopy { ... }
// ```
/**
 * Returns the copy for one first-run state.
 *
 * @param state first-run screen to describe
 * @param folderName name of the chosen folder, required for the folder no-audio state
 * @return headline, body and action labels for the state
 * @throws IllegalArgumentException when the folder no-audio state has no non-blank folder name
 */
fun firstRunCopy(state: FirstRunState, folderName: String?): FirstRunCopy = when (state) {
    // What:     The not-asked branch offers the same actions as the declined one, without speaking of a refusal.
    // Why:      The person learns that the device's library needs a permission and a folder needs none, and picks
    //           one (D151). The words are PROPOSED: the owner has not decided them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // case "NOT_ASKED": return { title: "Choose your music", body, primaryAction: "Allow access", ... };
    // ```
    FirstRunState.NOT_ASKED -> FirstRunCopy(
        title = "Choose your music",
        body = "This device's music library needs your permission; a folder needs none.",
        primaryAction = ALLOW_ACCESS_LABEL,
        secondaryAction = OPEN_FOLDER_LABEL,
    )
    // What:     The declined branch returns the approved copy with Allow access as the filled action.
    // Why:      D101 approves this order (without its Settings button and true-peak explanation, which the header
    //           and the measuring notification have taken over), and D100 keeps the library open even when unreadable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // case "DECLINED": return { title, body, primaryAction: "Allow access", ... };
    // ```
    FirstRunState.DECLINED -> FirstRunCopy(
        title = "The device music library can't be read",
        body = "It is open as your library, but access to music on this device was not granted. " +
            "Allow access, or open a folder instead.",
        primaryAction = ALLOW_ACCESS_LABEL,
        secondaryAction = OPEN_FOLDER_LABEL,
    )
    // What:     The system no-audio branch returns the device library copy with Open a folder filled.
    // Why:      The filled action already opens a folder, so no second folder button is drawn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // case "SYSTEM_NO_AUDIO": return { title, body, primaryAction: "Open a folder", ... };
    // ```
    FirstRunState.SYSTEM_NO_AUDIO -> FirstRunCopy(
        title = "No audio found in the device music library",
        body = "The device music library was checked completely. " +
            "You can open a folder that is not listed there.",
        primaryAction = OPEN_FOLDER_LABEL,
        secondaryAction = null,
    )
    FirstRunState.LIBRARY_UNAVAILABLE -> FirstRunCopy(
        title = "The device music library couldn't be read",
        body = "The device did not return its music library. The app tries again when it comes back to the front, " +
            "or you can open a folder instead.",
        primaryAction = OPEN_FOLDER_LABEL,
        secondaryAction = null,
    )
    // What:     The folder no-audio branch names the chosen folder in the headline.
    // Why:      The headline must name the folder that was checked, so the folder name is required here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // case "FOLDER_NO_AUDIO": return { title: `No audio found in ${folderName}`, ... };
    // ```
    // What:     The unreadable-folder branch names the folder and claims nothing about what it holds.
    // Why:      The folder walk reports only that it was not whole, not why, so the app cannot tell a drive that is
    //           gone from one that does not answer or a grant that was taken away; the approved sentences for those
    //           ("is not there right now", "is not answering yet") would each claim one. The words are PROPOSED.
    //           The last clause is what the player does: coming back to the front rescans the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // case "FOLDER_UNAVAILABLE": return { title: `The folder “${name}” couldn't be read`, ... };
    // ```
    FirstRunState.FOLDER_UNAVAILABLE -> FirstRunCopy(
        title = "The folder “${nonBlankFolderName(folderName = folderName)}” couldn't be read",
        body = "The app tries again when it comes back to the front, or you can open a folder.",
        primaryAction = OPEN_FOLDER_LABEL,
        secondaryAction = null,
    )
    // Proposed words.
    FirstRunState.FOLDER_ACCESS_TAKEN -> FirstRunCopy(
        title = "The app may no longer read the folder “${nonBlankFolderName(folderName = folderName)}”",
        body = "Access to it was taken away. Open the folder again to go on where you were.",
        primaryAction = OPEN_FOLDER_LABEL,
        secondaryAction = null,
    )

    FirstRunState.FOLDER_NO_AUDIO -> {
        /** Non-blank folder name inserted into the headline. */
        val name: String = nonBlankFolderName(folderName = folderName)
        FirstRunCopy(
            title = "No audio found in $name",
            body = "The chosen folder was checked completely and contains no supported audio files. " +
                "Opening a different folder changes the music source.",
            primaryAction = OPEN_FOLDER_LABEL,
            secondaryAction = null,
        )
    }
}
