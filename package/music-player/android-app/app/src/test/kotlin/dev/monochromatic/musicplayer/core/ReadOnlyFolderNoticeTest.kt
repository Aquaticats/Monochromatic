// What:     `package dev.monochromatic.musicplayer.core` places the read-only folder notice's wording
//           tests beside the other text tests of the app.
// Why:      The texts are compared with the design's words without an Android device or Compose.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `org.junit.Assert` supplies the equality and throw assertions.
// Why:      Each case compares one situation's words, flag and address with the design.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `private const val DESIGN_VERSION: String = "0.1.21"` is the invented build version the
//           cases pass, so the address they compare names a known tag.
// Why:      The help page address names the release tag, and a fixed version keeps the expected
//           string exact.
//
// In TS you'd write (pseudocode):
// ```ts
// const DESIGN_VERSION = "0.1.21";
// ```
/** Invented version name the wording cases pass to the notice builder. */
private const val DESIGN_VERSION: String = "0.1.21"

// What:     `private const val EXPECTED_HELP_URL` is the design's help page address at the tag of
//           [DESIGN_VERSION].
// Why:      The design says the link names the release the app was built as, so the exact address is
//           checked once here.
//
// In TS you'd write (pseudocode):
// ```ts
// const EXPECTED_HELP_URL =
//   "https://github.com/Aquaticats/Monochromatic/blob/music-player-v0.1.21/package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md";
// ```
/** Help page address the design's release-tag rule produces for the invented version. */
private const val EXPECTED_HELP_URL: String =
    "https://github.com/Aquaticats/Monochromatic/blob/music-player-v0.1.21/" +
        "package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md"

// What:     `class ReadOnlyFolderNoticeTest` compares every Android notice with the design's words.
// Why:      The design fixes each situation's exact text, which change notices stand out, and the
//           help link's release tag.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("read-only folder notice", () => { /* cases */ });
// ```
/** Checks the design's wording, change flags and help address for every situation. */
class ReadOnlyFolderNoticeTest {
    // What:     `theHelpAddressNamesTheReleaseTag` checks the URL form of the help page's address.
    // Why:      The design asks the link to name the release the app was built as, so the tag comes
    //           from the version name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the help address names the release tag", () => {
    //   expect(readOnlyFolderHelpUrl("0.1.21")).toBe(EXPECTED_HELP_URL);
    // });
    // ```
    /** The help address points at the design's page under the release tag of the version. */
    @Test
    fun theHelpAddressNamesTheReleaseTag() {
        assertEquals(EXPECTED_HELP_URL, readOnlyFolderHelpUrl(versionName = DESIGN_VERSION))
        assertEquals(
            "package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md",
            READ_ONLY_FOLDER_HELP_PAGE_PATH,
        )
    }

    // What:     `theMediaLibraryNoticeCarriesTheDesignsWords` compares the Android media library text.
    // Why:      The design's first words name the situation as a fact and the paragraph names the way
    //           to keep levels with the music.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("media library words", () => {
    //   const n = readOnlyFolderNotice("MEDIA_LIBRARY", "0.1.21");
    //   expect(n.title).toBe("Playing from Android's media library.");
    //   expect(n.body).toBe("Track levels and your place stay in this app, on this phone. To keep them with your music and use them on your other devices, open your music folder instead.");
    //   expect(n.isChange).toBe(false);
    // });
    // ```
    /** The media library notice uses the design's exact title and paragraph and is no change. */
    @Test
    fun theMediaLibraryNoticeCarriesTheDesignsWords() {
        /** Notice the builder returns for Android's media library. */
        val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
            situation = ReadOnlyFolderSituation.MEDIA_LIBRARY,
            versionName = DESIGN_VERSION,
        )
        assertEquals("Playing from Android's media library.", notice.title)
        assertEquals(
            "Track levels and your place stay in this app, on this phone. " +
                "To keep them with your music and use them on your other devices, open your music folder instead.",
            notice.body,
        )
        assertFalse("the media library notice is not a change", notice.isChange)
        assertEquals(EXPECTED_HELP_URL, notice.helpPageUrl)
    }

    // What:     `theOtherAppsNoticeNamesThatApp` checks the other app's name in its bold line.
    // Why:      The design says the text names the app that takes no new files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("other app words", () => {
    //   const n = readOnlyFolderNotice("APP_TAKES_NO_FILES", "0.1.21", { appName: "Notes" });
    //   expect(n.title).toBe("Files from Notes can be played, but not added to.");
    //   expect(n.body).toBe("Track levels and your place stay in the player, on this phone.");
    // });
    // ```
    /** The other app's name fills the bold line, and a blank name is refused. */
    @Test
    fun theOtherAppsNoticeNamesThatApp() {
        /** Two invented names the sentence is checked with, the second using non-Latin letters. */
        val names: List<String> = listOf("Notes", "Ünïcode 音楽")
        for (appName in names) {
            /** Notice naming one invented app. */
            val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
                situation = ReadOnlyFolderSituation.APP_TAKES_NO_FILES,
                versionName = DESIGN_VERSION,
                appName = appName,
            )
            assertEquals("Files from $appName can be played, but not added to.", notice.title)
            assertEquals("Track levels and your place stay in the player, on this phone.", notice.body)
            assertFalse("the other app notice is not a change", notice.isChange)
        }
        assertThrows(IllegalArgumentException::class.java) {
            readOnlyFolderNotice(
                situation = ReadOnlyFolderSituation.APP_TAKES_NO_FILES,
                versionName = DESIGN_VERSION,
                appName = "   ",
            )
        }
    }

    // What:     `theSharedAndCardNoticesCarryTheDesignsWords` checks the two storage texts.
    // Why:      The design gives a shared folder and a write-protected card their own words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("shared and card words", () => {
    //   expect(readOnlyFolderNotice("SHARED_FOLDER", "0.1.21").title).toBe("This shared folder is read-only for you.");
    //   expect(readOnlyFolderNotice("CARD_WRITE_PROTECTED", "0.1.21").title).toBe("This card is write-protected.");
    // });
    // ```
    /** Both storage notices use the design's exact title and paragraph and are no change. */
    @Test
    fun theSharedAndCardNoticesCarryTheDesignsWords() {
        /** Notice for a shared folder that refused the write. */
        val shared: ReadOnlyFolderNotice = readOnlyFolderNotice(
            situation = ReadOnlyFolderSituation.SHARED_FOLDER,
            versionName = DESIGN_VERSION,
        )
        assertEquals("This shared folder is read-only for you.", shared.title)
        assertEquals(
            "Track levels and your place stay in this app, on this computer. " +
                "If whoever shares it lets you add files, the levels are kept with the music, " +
                "for everyone who plays from it.",
            shared.body,
        )
        assertFalse("the shared folder notice is not a change", shared.isChange)
        /** Notice for a card whose write-protection lock is on. */
        val card: ReadOnlyFolderNotice = readOnlyFolderNotice(
            situation = ReadOnlyFolderSituation.CARD_WRITE_PROTECTED,
            versionName = DESIGN_VERSION,
        )
        assertEquals("This card is write-protected.", card.title)
        assertEquals(
            "Track levels and your place stay in this app. " +
                "To keep them with your music, slide the lock on its side and insert it again.",
            card.body,
        )
        assertFalse("the card notice is not a change", card.isChange)
    }

    // What:     `anythingElseShowsTheSystemsReasonAsItsLastSentence` checks the fallback text.
    // Why:      The design says the fallback ends with the system's own message and one period.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("anything else words", () => {
    //   const n = readOnlyFolderNotice("ANYTHING_ELSE", "0.1.21", { systemReason: "Permission denied." });
    //   expect(n.title).toBe("The app can't add files to this folder.");
    //   expect(n.body).toBe("Track levels and your place stay in this app, on this device. The system's reason: Permission denied.");
    // });
    // ```
    /** The fallback text ends in the system's reason with one closing period. */
    @Test
    fun anythingElseShowsTheSystemsReasonAsItsLastSentence() {
        /** Reasons the cases feed, each already or not already ending a sentence. */
        val cases: List<Pair<String, String>> = listOf(
            "Permission denied." to "Permission denied.",
            "Permission denied" to "Permission denied.",
            "  Read-only file system  " to "Read-only file system.",
            "Quota exceeded?" to "Quota exceeded?",
        )
        for ((given, expected) in cases) {
            /** Notice that carries one reason in its fallback paragraph. */
            val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
                situation = ReadOnlyFolderSituation.ANYTHING_ELSE,
                versionName = DESIGN_VERSION,
                systemReason = given,
            )
            assertEquals("The app can't add files to this folder.", notice.title)
            assertEquals(
                "Track levels and your place stay in this app, on this device. " +
                    "The system's reason: $expected",
                notice.body,
            )
            assertFalse("the fallback notice is not a change", notice.isChange)
        }
        assertThrows(IllegalArgumentException::class.java) {
            readOnlyFolderNotice(
                situation = ReadOnlyFolderSituation.ANYTHING_ELSE,
                versionName = DESIGN_VERSION,
                systemReason = "  ",
            )
        }
    }

    // What:     `theThreeChangesCarryTheDesignsWordsAndChangeFlag` checks the three change texts.
    // Why:      The design says these say what has happened and may stand out a little more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("change words", () => {
    //   for (const s of ["DRIVE_BECAME_READ_ONLY", "FOLDER_COULD_BE_WRITTEN_BEFORE", "FULL_DRIVE"]) {
    //     expect(readOnlyFolderNotice(s, "0.1.21").isChange).toBe(true);
    //   }
    // });
    // ```
    /** Each change situation carries its design words and is marked as a change. */
    @Test
    fun theThreeChangesCarryTheDesignsWordsAndChangeFlag() {
        /** Expected title and paragraph of each change situation. */
        val expected: List<Triple<ReadOnlyFolderSituation, String, String>> = listOf(
            Triple(
                ReadOnlyFolderSituation.DRIVE_BECAME_READ_ONLY,
                "This drive has just become read-only.",
                "Your music keeps playing, and new track levels stay in this app for now. " +
                    "Systems can do this when a drive reports errors, so it is worth checking the drive and your backup.",
            ),
            Triple(
                ReadOnlyFolderSituation.FOLDER_COULD_BE_WRITTEN_BEFORE,
                "The app can no longer add files to this folder.",
                "It still uses the track levels that are there. " +
                    "New ones, and your place, stay in this app until it can.",
            ),
            Triple(
                ReadOnlyFolderSituation.FULL_DRIVE,
                "This drive is full.",
                "New track levels and your place stay in this app until there is room.",
            ),
        )
        for ((situation, title, body) in expected) {
            /** Notice for one change situation. */
            val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
                situation = situation,
                versionName = DESIGN_VERSION,
            )
            assertEquals(title, notice.title)
            assertEquals(body, notice.body)
            assertTrue("${situation.name} is a change", notice.isChange)
        }
        /** Every situation that is not one of the three changes. */
        val nonChanges: List<ReadOnlyFolderSituation> = listOf(
            ReadOnlyFolderSituation.MEDIA_LIBRARY,
            ReadOnlyFolderSituation.SHARED_FOLDER,
            ReadOnlyFolderSituation.CARD_WRITE_PROTECTED,
        )
        for (situation in nonChanges) {
            /** Notice for one situation that is no change. */
            val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
                situation = situation,
                versionName = DESIGN_VERSION,
            )
            assertFalse("${situation.name} is not a change", notice.isChange)
        }
    }

    // What:     `noNoticeTextJudgesTheFolder` checks the design's ban on judging words and warning
    //           language across every situation's title and body.
    // Why:      The design says no word calls the folder a problem, and none says "should",
    //           "recommended" or "unfortunately".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no judging words", () => {
    //   for (const n of allNotices) for (const word of FORBIDDEN) expect((n.title + n.body).toLowerCase()).not.toContain(word);
    // });
    // ```
    /** No notice's text contains a judging or warning word the design forbids. */
    @Test
    fun noNoticeTextJudgesTheFolder() {
        /** Words the design forbids, all in lower case. */
        val forbidden: List<String> = listOf("problem", "should", "recommended", "unfortunately")
        /** Every situation with the inputs each text needs. */
        val notices: List<ReadOnlyFolderNotice> = listOf(
            readOnlyFolderNotice(ReadOnlyFolderSituation.MEDIA_LIBRARY, DESIGN_VERSION),
            readOnlyFolderNotice(ReadOnlyFolderSituation.APP_TAKES_NO_FILES, DESIGN_VERSION, appName = "Notes"),
            readOnlyFolderNotice(ReadOnlyFolderSituation.SHARED_FOLDER, DESIGN_VERSION),
            readOnlyFolderNotice(ReadOnlyFolderSituation.CARD_WRITE_PROTECTED, DESIGN_VERSION),
            readOnlyFolderNotice(ReadOnlyFolderSituation.ANYTHING_ELSE, DESIGN_VERSION, systemReason = "Permission denied."),
            readOnlyFolderNotice(ReadOnlyFolderSituation.DRIVE_BECAME_READ_ONLY, DESIGN_VERSION),
            readOnlyFolderNotice(ReadOnlyFolderSituation.FOLDER_COULD_BE_WRITTEN_BEFORE, DESIGN_VERSION),
            readOnlyFolderNotice(ReadOnlyFolderSituation.FULL_DRIVE, DESIGN_VERSION),
        )
        for (notice in notices) {
            /** Title and paragraph of one notice, lower-cased once. */
            val text: String = "${notice.title} ${notice.body}".lowercase()
            for (word in forbidden) {
                assertFalse("${notice.situation.name} contains '$word'", text.contains(word))
            }
        }
    }
}
