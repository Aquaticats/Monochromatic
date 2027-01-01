// Pure cases of the folder path rules that let the media index list a chosen folder: the volume and folder parts of a
// tree document id, containment compared as path parts, the document id and display path a row becomes, the parent
// folder name of its cache metadata, and the whole-second time both sources key a track by.

// What:     `package ...core` places these cases beside the pure rules they test.
// Why:      The rules have no Android types, so JVM tests reach them directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `class FolderIndexPathTest` groups the pure folder path cases.
// Why:      Each case pins one rule the media index listing and the folder walk must agree on.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("folder index path", () => { /* cases */ });
// ```
class FolderIndexPathTest {
    /** A tree id of the primary volume is split at its colon into the volume and its folder parts. */
    @Test
    fun aPrimaryTreeIdNamesItsVolumeAndFolderParts() {
        assertEquals(TreeDocumentPath("primary", listOf("Music", "Albums")), treeDocumentPathOf("primary:Music/Albums"))
        assertEquals(TreeDocumentPath("primary", emptyList()), treeDocumentPathOf("primary:"))
        assertEquals(TreeDocumentPath("primary", listOf("Music")), treeDocumentPathOf("primary:Music/"))
    }

    /** An SD card tree id keeps the card's own volume id, which names its media store volume too. */
    @Test
    fun aCardTreeIdKeepsTheCardsVolumeName() {
        assertEquals(TreeDocumentPath("1A2B-3C4D", listOf("Music")), treeDocumentPathOf("1A2B-3C4D:Music"))
        assertEquals("1A2B-3C4D", mediaStoreVolumeOf("1A2B-3C4D"))
    }

    /** The primary document volume of the storage provider is the media store's external primary volume. */
    @Test
    fun thePrimaryVolumeIsTheExternalPrimaryMediaVolume() {
        assertEquals("external_primary", mediaStoreVolumeOf("primary"))
    }

    /** Containment is compared as path parts, so a sibling whose name starts with the folder's name is outside. */
    @Test
    fun containmentIsComparedAsPathParts() {
        assertTrue(isUnderFolder(rowFolderParts = listOf("Music", "Albums"), treeFolderParts = listOf("Music", "Albums")))
        assertTrue(isUnderFolder(rowFolderParts = listOf("Music", "Albums", "Disc 2"), treeFolderParts = listOf("Music", "Albums")))
        assertTrue(isUnderFolder(rowFolderParts = listOf("Music"), treeFolderParts = emptyList()))
        assertTrue(isUnderFolder(rowFolderParts = emptyList(), treeFolderParts = emptyList()))
        assertFalse(isUnderFolder(rowFolderParts = listOf("Music", "Albums2"), treeFolderParts = listOf("Music", "Albums")))
        assertFalse(isUnderFolder(rowFolderParts = listOf("Music", "Album"), treeFolderParts = listOf("Music", "Albums")))
        assertFalse(isUnderFolder(rowFolderParts = listOf("Music"), treeFolderParts = listOf("Music", "Albums")))
        assertFalse(isUnderFolder(rowFolderParts = listOf("Download"), treeFolderParts = listOf("Music")))
    }

    /** A containing folder's parts are the leading parts of a row's folder, whatever characters the names hold. */
    @Test
    fun oddNamesCompareByTheirExactParts() {
        /** Folder parts of the chosen tree folder, holding percent signs, quotes and a line break. */
        val tree = listOf("Music", "Rock 'n' 100%", "line\nbreak", "日本語")
        assertTrue(isUnderFolder(listOf("Music", "Rock 'n' 100%", "line\nbreak", "日本語", "Album"), tree))
        assertFalse(isUnderFolder(listOf("Music", "Rock 'n' 100%", "line\nbreak", "日本語2", "Album"), tree))
        assertFalse(isUnderFolder(listOf("Music", "Rock 'n' 100", "line\nbreak", "日本語", "Album"), tree))
    }

    /** A row's document id and display path are built from the tree's volume and folder parts and the row's own. */
    @Test
    fun aRowBecomesItsDocumentIdAndTreeRelativeDisplayPath() {
        assertEquals(
            "primary:Music/Albums/Album Song.flac",
            documentIdOf("primary", listOf("Music", "Albums"), "Album Song.flac"),
        )
        assertEquals(
            "1A2B-3C4D:100% 'q' \"d\".flac",
            documentIdOf("1A2B-3C4D", emptyList(), "100% 'q' \"d\".flac"),
        )
        assertEquals("Album Song.flac", relativeDisplayPathOf(listOf("Music", "Albums"), listOf("Music", "Albums"), "Album Song.flac"))
        assertEquals(
            "Disc 2/Deep.opus",
            relativeDisplayPathOf(listOf("Music", "Albums"), listOf("Music", "Albums", "Disc 2"), "Deep.opus"),
        )
        assertEquals("Music/Song.flac", relativeDisplayPathOf(emptyList(), listOf("Music"), "Song.flac"))
    }

    /** The parent folder name is the row's own folder's last part, or the tree root's name for a direct child. */
    @Test
    fun theParentFolderNameFallsBackToTheTreeRootName() {
        assertEquals(
            "Albums",
            parentFolderNameOf(
                treeFolderParts = listOf("Music", "Albums"),
                rowFolderParts = listOf("Music", "Albums"),
                rootFolderName = "Albums",
            ),
        )
        assertEquals(
            "Disc 2",
            parentFolderNameOf(
                treeFolderParts = listOf("Music", "Albums"),
                rowFolderParts = listOf("Music", "Albums", "Disc 2"),
                rootFolderName = "Albums",
            ),
        )
    }

    /** Milliseconds are cut to whole seconds for the shared key, because the media index reports whole seconds. */
    @Test
    fun millisecondsAreCutToWholeSeconds() {
        assertEquals(1_700_000_000_000L, wholeSecondMillis(1_700_000_000_123L))
        assertEquals(1_700_000_000_000L, wholeSecondMillis(1_700_000_000_000L))
        assertEquals(1_700_000_000_000_000_000L, wholeSecondNanos(1_700_000_000_123L))
        assertEquals(1_700_000_000_000_000_000L, wholeSecondNanos(1_700_000_000_000L))
    }
}
