// What:     `package dev.monochromatic.musicplayer.core` places the read-only folder notice's
//           wording and its situation names beside the other platform-independent text rules.
// Why:      The texts are plain values a JVM test can compare with the design, and no Android
//           type is needed to choose one.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `const val READ_ONLY_FOLDER_HELP_PAGE_PATH` is the repository path of the help page
//           written for people whose music folder the player cannot write to.
// Why:      One path constant keeps the GitHub address and the committed document in step.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_HELP_PAGE_PATH =
//   "package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md";
// ```
/** Repository path of the help page about a music folder the player cannot write to. */
const val READ_ONLY_FOLDER_HELP_PAGE_PATH: String =
    "package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md"

// What:     `const val READ_ONLY_FOLDER_REPOSITORY_URL` is the repository's web address, before
//           the tag, path or version segment.
// Why:      The design says the help link names the release the app was built as, so the address is
//           assembled from this prefix and one version.
//
// In TS you'd write (pseudocode):
// ```ts
// const READ_ONLY_FOLDER_REPOSITORY_URL = "https://github.com/Aquaticats/Monochromatic";
// ```
/** Web address of the repository that holds the help page. */
private const val READ_ONLY_FOLDER_REPOSITORY_URL: String = "https://github.com/Aquaticats/Monochromatic"

// What:     `fun readOnlyFolderHelpUrl(versionName: String): String` builds the help page's address
//           for the release the app was built as.
// Why:      The design asks the link to name the release tag (`music-player-v<version>`), as the
//           release notes do, so the page matches the app the reader has.
//
// In TS you'd write (pseudocode):
// ```ts
// function readOnlyFolderHelpUrl(versionName: string): string {
//   return `${README_REPOSITORY_URL}/blob/music-player-v${versionName}/${READ_ONLY_FOLDER_HELP_PAGE_PATH}`;
// }
// ```
/**
 * Returns the help page's address at the release tag of [versionName].
 *
 * @param versionName version the app was built as, such as `0.1.21`
 * @return the GitHub address of the help page at tag `music-player-v<versionName>`
 */
fun readOnlyFolderHelpUrl(versionName: String): String =
    "$READ_ONLY_FOLDER_REPOSITORY_URL/blob/music-player-v$versionName/$READ_ONLY_FOLDER_HELP_PAGE_PATH"

// What:     `enum class ReadOnlyFolderSituation` names the situations Android tells apart, each
//           with its own text in the design.
// Why:      The design says a different situation gets a different message, and the app says only
//           what it knows: the media library, another app that takes no files, a shared or
//           read-only card, anything else, and the three changes.
//
// In TS you'd write (pseudocode):
// ```ts
// type ReadOnlyFolderSituation =
//   | "MEDIA_LIBRARY" | "APP_TAKES_NO_FILES" | "SHARED_FOLDER" | "CARD_WRITE_PROTECTED"
//   | "ANYTHING_ELSE" | "DRIVE_BECAME_READ_ONLY" | "FOLDER_COULD_BE_WRITTEN_BEFORE" | "FULL_DRIVE";
// ```
/** The situations Android tells apart when a folder cannot be written. */
enum class ReadOnlyFolderSituation {
    /** No folder is chosen, so the tracks come from Android's media library. */
    MEDIA_LIBRARY,
    /** A chosen folder belongs to another app whose provider offers no way to add files. */
    APP_TAKES_NO_FILES,
    /** A network file system refused the write, whatever error it gave. */
    SHARED_FOLDER,
    /** A card or stick whose lock makes the device itself write-protected. */
    CARD_WRITE_PROTECTED,
    /** No sign settled another situation, so the system's own reason stands. */
    ANYTHING_ELSE,
    /** A drive turned read-only while in use, after earlier writes worked. */
    DRIVE_BECAME_READ_ONLY,
    /** A refused write in a folder that took writes from this installation before. */
    FOLDER_COULD_BE_WRITTEN_BEFORE,
    /** The system's error for no space or an exceeded quota. */
    FULL_DRIVE,
}

// What:     `data class ReadOnlyFolderNotice` is one decided notice: the bold first line, the
//           paragraph below it, whether it reports a change, and the help page's address.
// Why:      The composable draws these three values and hands the address to its callback, while
//           the situation stays available for logging without any folder or track name.
//
// In TS you'd write (pseudocode):
// ```ts
// type ReadOnlyFolderNotice = {
//   situation: ReadOnlyFolderSituation; title: string; body: string; isChange: boolean; helpPageUrl: string;
// };
// ```
/** One read-only folder notice's wording, kind and help address. */
data class ReadOnlyFolderNotice(
    /** Which situation the app recognized. */
    val situation: ReadOnlyFolderSituation,
    /** The one bold line that says what is the case. */
    val title: String,
    /** The paragraph below the bold line. */
    val body: String,
    /** Whether this is one of the three changes, which may stand out a little more. */
    val isChange: Boolean,
    /** Address of the help page, which Learn more hands to its callback. */
    val helpPageUrl: String,
)

// What:     `fun readOnlyFolderNotice(situation, versionName, appName = "", systemReason = "")`
//           returns the design's words for one situation.
// Why:      Every caller gets the same exact wording from one function, and the app name and the
//           system's reason fill the two texts that name them.
//
// In TS you'd write (pseudocode):
// ```ts
// function readOnlyFolderNotice(
//   situation: ReadOnlyFolderSituation, versionName: string, appName = "", systemReason = "",
// ): ReadOnlyFolderNotice
// ```
/**
 * Builds the notice for [situation] with the design's words.
 *
 * @param situation the situation the app recognized
 * @param versionName version the app was built as, which the help page's address names
 * @param appName name of the other app for [ReadOnlyFolderSituation.APP_TAKES_NO_FILES]
 * @param systemReason the system's own message for [ReadOnlyFolderSituation.ANYTHING_ELSE]
 * @return the notice with its bold line, paragraph, change flag and help address
 * @throws IllegalArgumentException when a named input the situation needs is blank
 */
fun readOnlyFolderNotice(
    situation: ReadOnlyFolderSituation,
    versionName: String,
    appName: String = "",
    systemReason: String = "",
): ReadOnlyFolderNotice {
    // What:     `val helpUrl` is the help address every situation of this build shares.
    // Why:      The design gives one help page for the notice, at the tag of this app's version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const helpUrl = readOnlyFolderHelpUrl(versionName);
    // ```
    /** Address of the help page at this build's release tag. */
    val helpUrl: String = readOnlyFolderHelpUrl(versionName)
    // What:     `return when (situation)` picks one situation's design words. Each arm constructs
    //           a `ReadOnlyFolderNotice`; the three change situations set `isChange = true`.
    // Why:      One match keeps every situation's wording in a single place to test against the
    //           design, and the boolean marks the three that report a change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (situation) {
    //   case "MEDIA_LIBRARY": return { situation, title: "...", body: "...", isChange: false, helpPageUrl: helpUrl };
    //   ...
    // }
    // ```
    return when (situation) {
        // What:     Android's media library has no folder that is the library, so the texts say
        //           what stays on this phone and how to keep it with the music instead.
        // Why:      The design gives this situation its own words for someone playing from the
        //           phone's own library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { situation, title: "Playing from Android's media library.",
        //   body: "Track levels and your place stay in this app, on this phone. To keep them\n" +
        //     "with your music and use them on your other devices, open your music folder instead.",
        //   isChange: false, helpPageUrl: helpUrl };
        // ```
        ReadOnlyFolderSituation.MEDIA_LIBRARY -> ReadOnlyFolderNotice(
            situation = situation,
            title = "Playing from Android's media library.",
            body = "Track levels and your place stay in this app, on this phone. " +
                "To keep them with your music and use them on your other devices, open your music folder instead.",
            isChange = false,
            helpPageUrl = helpUrl,
        )
        // What:     A folder of another app that takes no new files names that app in its bold line.
        // Why:      The design says the text names that app, so the reader knows whose folder it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { situation, title: `Files from ${appName} can be played, but not added to.`,
        //   body: "Track levels and your place stay in the player, on this phone.", isChange: false,
        //   helpPageUrl: helpUrl };
        // ```
        ReadOnlyFolderSituation.APP_TAKES_NO_FILES -> {
            // What:     `require(appName.isNotBlank())` refuses a missing app name instead of
            //           showing "Files from  can be played".
            // Why:      The design's text names the app, so a blank name would be a broken sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!appName.trim()) throw new Error("APP_TAKES_NO_FILES needs the app's name");
            // ```
            require(appName.isNotBlank()) { "APP_TAKES_NO_FILES needs the other app's name." }
            ReadOnlyFolderNotice(
                situation = situation,
                title = "Files from $appName can be played, but not added to.",
                body = "Track levels and your place stay in the player, on this phone.",
                isChange = false,
                helpPageUrl = helpUrl,
            )
        }
        // What:     A shared folder refused the write, whatever error the network file system gave.
        // Why:      The design gives this situation words for the person and for whoever shares it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { situation, title: "This shared folder is read-only for you.", body: "...",
        //   isChange: false, helpPageUrl: helpUrl };
        // ```
        ReadOnlyFolderSituation.SHARED_FOLDER -> ReadOnlyFolderNotice(
            situation = situation,
            title = "This shared folder is read-only for you.",
            body = "Track levels and your place stay in this app, on this computer. " +
                "If whoever shares it lets you add files, the levels are kept with the music, " +
                "for everyone who plays from it.",
            isChange = false,
            helpPageUrl = helpUrl,
        )
        // What:     A write-protected card has the lock on its side named as the way out.
        // Why:      The design's words for a card tell the reader how to let the player write there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { situation, title: "This card is write-protected.", body: "...",
        //   isChange: false, helpPageUrl: helpUrl };
        // ```
        ReadOnlyFolderSituation.CARD_WRITE_PROTECTED -> ReadOnlyFolderNotice(
            situation = situation,
            title = "This card is write-protected.",
            body = "Track levels and your place stay in this app. " +
                "To keep them with your music, slide the lock on its side and insert it again.",
            isChange = false,
            helpPageUrl = helpUrl,
        )
        // What:     The fallback names the system's own reason as the last words of its paragraph.
        // Why:      The design says no cause is guessed where the signs do not settle one, so the
        //           system's message stands as the reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { situation, title: "The app can't add files to this folder.",
        //   body: "Track levels and your place stay in this app, on this device. " +
        //     `The system's reason: ${withPeriod(systemReason)}`,
        //   isChange: false, helpPageUrl: helpUrl };
        // ```
        ReadOnlyFolderSituation.ANYTHING_ELSE -> ReadOnlyFolderNotice(
            situation = situation,
            title = "The app can't add files to this folder.",
            body = "Track levels and your place stay in this app, on this device. " +
                "The system's reason: ${reasonEndingASentence(systemReason = systemReason)}",
            isChange = false,
            helpPageUrl = helpUrl,
        )
        // What:     A drive that just turned read-only says the music keeps playing and suggests
        //           checking the drive and its backup.
        // Why:      The design calls this a change somebody may not know of, so its text says what
        //           has happened.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { situation, title: "This drive has just become read-only.", body: "...",
        //   isChange: true, helpPageUrl: helpUrl };
        // ```
        ReadOnlyFolderSituation.DRIVE_BECAME_READ_ONLY -> ReadOnlyFolderNotice(
            situation = situation,
            title = "This drive has just become read-only.",
            body = "Your music keeps playing, and new track levels stay in this app for now. " +
                "Systems can do this when a drive reports errors, so it is worth checking the drive and your backup.",
            isChange = true,
            helpPageUrl = helpUrl,
        )
        // What:     A folder that could be written before still uses the levels that are already
        //           there while new ones stay in the app.
        // Why:      The design's text for this change tells the reader the old levels still work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { situation, title: "The app can no longer add files to this folder.", body: "...",
        //   isChange: true, helpPageUrl: helpUrl };
        // ```
        ReadOnlyFolderSituation.FOLDER_COULD_BE_WRITTEN_BEFORE -> ReadOnlyFolderNotice(
            situation = situation,
            title = "The app can no longer add files to this folder.",
            body = "It still uses the track levels that are there. " +
                "New ones, and your place, stay in this app until it can.",
            isChange = true,
            helpPageUrl = helpUrl,
        )
        // What:     A full drive says new levels and the place wait in the app until there is room.
        // Why:      The design recognizes this change by the system's storage-full error alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { situation, title: "This drive is full.",
        //   body: "New track levels and your place stay in this app until there is room.",
        //   isChange: true, helpPageUrl: helpUrl };
        // ```
        ReadOnlyFolderSituation.FULL_DRIVE -> ReadOnlyFolderNotice(
            situation = situation,
            title = "This drive is full.",
            body = "New track levels and your place stay in this app until there is room.",
            isChange = true,
            helpPageUrl = helpUrl,
        )
    }
}

// What:     `private fun reasonEndingASentence(systemReason: String): String` returns the system's
//           message with one closing period.
// Why:      The design's example ends the reason with one period, so a system message that
//           already ends in one or with a question mark never gets a second.
//
// In TS you'd write (pseudocode):
// ```ts
// function reasonEndingASentence(systemReason: string): string {
//   const reason = systemReason.trim();
//   if (reason === "") throw new Error("The reason must not be blank.");
//   return /[.!?]$/.test(reason) ? reason : `${reason}.`;
// }
// ```
/**
 * Returns [systemReason] trimmed, with a trailing period unless it already ends a sentence.
 *
 * @param systemReason the system's own message for a failed write
 * @return the reason as the design's last sentence
 * @throws IllegalArgumentException when [systemReason] is blank
 */
private fun reasonEndingASentence(systemReason: String): String {
    // What:     `val reason` trims the system's message so no stray whitespace sits before the period.
    // Why:      The message is the paragraph's last sentence, and its spacing belongs to the design text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = systemReason.trim();
    // ```
    /** Trimmed system message that the notice shows as its reason. */
    val reason: String = systemReason.trim()
    // What:     `require(reason.isNotEmpty())` refuses a blank reason instead of showing an empty
    //           sentence after the colon.
    // Why:      The caller that recognized no cause still has a real system message to show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!reason) throw new Error("The system reason must not be blank.");
    // ```
    require(reason.isNotEmpty()) { "The system's reason must not be blank." }
    // What:     `if (reason.endsWith('.')) return reason` keeps a reason that already ends a sentence
    //           as it came. A question mark or exclamation mark also ends a sentence.
    // Why:      The design shows one period at the end, never two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (reason.endsWith(".") || reason.endsWith("!") || reason.endsWith("?")) return reason;
    // return `${reason}.`;
    // ```
    if (reason.endsWith(".") || reason.endsWith("!") || reason.endsWith("?")) {
        return reason
    }
    return "$reason."
}
