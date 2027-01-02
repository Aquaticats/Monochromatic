// What:     `package dev.monochromatic.musicplayer` places this test beside the composables it covers.
// Why:      The test reaches the module-internal helpers without exposing them publicly.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `dev.monochromatic.musicplayer.core` bring in the rail builder.
// Why:      The lookup tests build a real rail from folder names, so they exercise the same model as the picker.
//
// In TS you'd write (pseudocode):
// ```ts
// import { railFor } from "core/FolderRail";
// ```
import dev.monochromatic.musicplayer.core.railFor

// What:     Imports from JUnit bring in the assertions and the test annotation.
// Why:      Each helper outcome is compared with an explicit expected value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

// What:     `private val SAMPLE_FOLDERS: List<String>` is the folder library the lookup tests share.
// Why:      It holds two Latin cells and one Japanese cell, so every lookup has a case in each section.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAMPLE_FOLDERS = ["Camellia", "Adele", "C418", "あいみょん", "Casiopea"];
// ```
/** Folder names covering two Latin cells and one Japanese kana cell, in library order. */
private val SAMPLE_FOLDERS: List<String> = listOf("Camellia", "Adele", "C418", "あいみょん", "Casiopea")

// What:     `class PlayerTopBarsModelTest` groups the pure-helper tests for the top bars and the folder picker.
// Why:      The text and lookup helpers can be verified on the host JVM without a Compose runtime.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("PlayerTopBars helpers", () => { ... });
// ```
/** Verifies the spoken text and the rail lookups behind the top bars and the folder picker. */
class PlayerTopBarsModelTest {
    // What:     `triggerContentDescriptionNamesFolder` checks the spoken name for an ordinary title.
    // Why:      The trigger is announced as Folder followed by the current folder name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("trigger names the folder", () => { ... });
    // ```
    /** Confirms the trigger's spoken name is Folder followed by the title. */
    @Test
    fun triggerContentDescriptionNamesFolder() {
        assertEquals("Folder: Camellia", folderTriggerContentDescription(folderTitle = "Camellia"))
    }

    // What:     `triggerContentDescriptionKeepsEmptyTitle` checks an empty title.
    // Why:      A library folder with an empty name still produces a stable spoken label without a crash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("empty title keeps the prefix", () => { ... });
    // ```
    /** Confirms an empty title produces the prefix alone rather than failing. */
    @Test
    fun triggerContentDescriptionKeepsEmptyTitle() {
        assertEquals("Folder: ", folderTriggerContentDescription(folderTitle = ""))
    }

    // What:     `cellKeysListInRailOrder` checks the flat cell order across sections.
    // Why:      The names list item indexes follow this order, so every scroll target depends on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("cells follow rail order", () => { ... });
    // ```
    /** Confirms the flat cell list runs Latin A, Latin C, then the Japanese kana cell. */
    @Test
    fun cellKeysListInRailOrder() {
        assertEquals(
            listOf("latinA", "latinC", "jpnあ"),
            cellsInOrder(railFor(SAMPLE_FOLDERS)).map { cell -> cell.key },
        )
    }

    // What:     `cellKeyForLatinFolder` checks the highlight lookup for a Latin folder.
    // Why:      The current folder's cell is the one the rail highlights.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("latin folder maps to its cell", () => { ... });
    // ```
    /** Confirms a Latin folder maps to the cell keyed by its section and letter. */
    @Test
    fun cellKeyForLatinFolder() {
        assertEquals("latinC", cellKeyForFolder(railFor(SAMPLE_FOLDERS), folder = "Camellia"))
    }

    // What:     `cellKeyForJapaneseFolder` checks the highlight lookup in a later section.
    // Why:      A folder in a later writing system must still highlight its own cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("japanese folder maps to its kana cell", () => { ... });
    // ```
    /** Confirms a Japanese folder maps to its kana row cell. */
    @Test
    fun cellKeyForJapaneseFolder() {
        assertEquals("jpnあ", cellKeyForFolder(railFor(SAMPLE_FOLDERS), folder = "あいみょん"))
    }

    // What:     `cellKeyForNullFolderIsNull` checks the lookup when no folder is current.
    // Why:      A null current folder must highlight nothing rather than match an empty name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("null folder has no cell", () => { ... });
    // ```
    /** Confirms a null current folder has no cell. */
    @Test
    fun cellKeyForNullFolderIsNull() {
        assertNull(cellKeyForFolder(railFor(SAMPLE_FOLDERS), folder = null))
    }

    // What:     `cellKeyForUnknownFolderIsNull` checks the lookup for a name absent from the library.
    // Why:      A folder that left the library must not highlight a stale cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("unknown folder has no cell", () => { ... });
    // ```
    /** Confirms a folder absent from the library has no cell. */
    @Test
    fun cellKeyForUnknownFolderIsNull() {
        assertNull(cellKeyForFolder(railFor(SAMPLE_FOLDERS), folder = "Missing"))
    }

    // What:     `emptyLibraryHasNoCells` checks the lookups on an empty library.
    // Why:      A library with no folders must produce no cells and no scroll target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("empty library has no cells", () => { ... });
    // ```
    /** Confirms an empty library produces no rail cells. */
    @Test
    fun emptyLibraryHasNoCells() {
        assertEquals(emptyList<String>(), cellsInOrder(railFor(emptyList())).map { cell -> cell.key })
    }
}
