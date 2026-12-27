// The rules for songs another app hands over (decision D171): which addresses are trusted, what counts as a song
// and which folder holds all of them.
// What:     `package` names the folder of code this file belongs to.
// Why:      The test sits beside the rules it tests.
//
// In TS you'd write (pseudocode):
// ```ts
// // A module's identity is its file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `assertEquals` fails a test when two values differ.
// Why:      The expected answers are compared with it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertEquals

// What:     `assertFalse` fails when a value is true.
// Why:      Refused addresses and names are checked with it.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(x).toBe(false);
// ```
import org.junit.Assert.assertFalse

// What:     `assertNull` fails when a value is not null.
// Why:      "No common folder" is null.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(x).toBeNull();
// ```
import org.junit.Assert.assertNull

// What:     `assertTrue` fails when a value is false.
// Why:      Accepted addresses and names are checked with it.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(x).toBe(true);
// ```
import org.junit.Assert.assertTrue

// What:     `@Test` marks a function as one test.
// Why:      The runner finds tests by it.
//
// In TS you'd write (pseudocode):
// ```ts
// it("...", () => {});
// ```
import org.junit.Test

/**
 * What:     A class of tests; JUnit makes a new instance for each.
 * Why:      Groups the rules of one file.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * describe("outside song rules", () => {});
 * ```
 */
class OutsideSongRulesTest {
    /**
     * What:     The authorities this app declares, as the trust rule is given them.
     * Why:      A made-up one stands for them.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const OWN = new Set(["dev.example.own"]);
     * ```
     */
    private val own: Set<String> = setOf("dev.example.own")

    /**
     * What:     Only content addresses of other apps are asked about.
     * Why:      A file address or this app's own provider could name private files; `10@media` is another user's.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * it("refuses file addresses and own providers", () => {});
     * ```
     */
    @Test
    fun onlyContentAddressesOfOtherAppsAreTrusted() {
        assertTrue(mayBeAskedAbout("content", "com.android.externalstorage.documents", own))
        assertFalse(mayBeAskedAbout("file", "", own))
        assertFalse(mayBeAskedAbout("file", "anything", own))
        assertFalse(mayBeAskedAbout(null, "media", own))
        assertFalse(mayBeAskedAbout("content", null, own))
        assertFalse(mayBeAskedAbout("content", "dev.example.own", own))
        assertFalse(mayBeAskedAbout("content", "10@media", own))
    }

    /**
     * What:     Audio types are songs; an unknown type is a song only by its name. The types and names are those the emulator trial saw.
     * Why:      Video, text and unknown files must not be played.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * it("accepts songs only", () => {});
     * ```
     */
    @Test
    fun aSongIsToldByItsTypeAndAnUnknownTypeByItsName() {
        assertTrue(isHandedSong("audio/flac", "one.flac"))
        assertTrue(isHandedSong("audio/x-wav", null))
        assertTrue(isHandedSong("application/ogg", "a.ogg"))
        assertTrue(isHandedSong("application/octet-stream", "t.wave"))
        assertTrue(isHandedSong("video/webm", "film.webm"))
        assertTrue(isHandedSong("video/x-matroska", "film.mkv"))
        assertTrue(isHandedSong(null, "one.flac"))
        assertFalse(isHandedSong("application/octet-stream", "noext"))
        assertFalse(isHandedSong("application/octet-stream", "song.octet"))
        assertFalse(isHandedSong("video/mp4", "t.mp4"))
        assertFalse(isHandedSong("text/plain", "one.flac"))
        assertFalse(isHandedSong(null, null))
    }

    /**
     * What:     One song gives its own folder, several give the deepest shared one. The ids are of the form the emulator trial saw.
     * Why:      D171 opens the most common parent.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * it("finds the common folder", () => {});
     * ```
     */
    @Test
    fun theDeepestFolderThatHoldsAllSongs() {
        val one: List<String> = listOf("primary:Music", "primary:Music/probe", "primary:Music/probe/one.flac")
        val two: List<String> = listOf("primary:Music", "primary:Music/probe", "primary:Music/probe/two.flac")
        val deeper: List<String> =
            listOf("primary:Music", "primary:Music/probe", "primary:Music/probe/sub", "primary:Music/probe/sub/x")
        val elsewhere: List<String> = listOf("primary:Music", "primary:Music/ext", "primary:Music/ext/t.flac")
        assertEquals("primary:Music/probe", deepestCommonFolder(listOf(one)))
        assertEquals("primary:Music/probe", deepestCommonFolder(listOf(one, two)))
        assertEquals("primary:Music/probe", deepestCommonFolder(listOf(deeper, one)))
        assertEquals("primary:Music", deepestCommonFolder(listOf(one, elsewhere)))
        assertNull(deepestCommonFolder(listOf(one, listOf("other", "other/y"))))
        assertNull(deepestCommonFolder(emptyList()))
    }
}
