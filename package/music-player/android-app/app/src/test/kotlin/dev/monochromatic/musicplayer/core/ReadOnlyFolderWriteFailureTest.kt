// Host tests of the pure Android decision for a failed folder write.

// What:     `package dev.monochromatic.musicplayer.core` places these tests beside the decision they exercise.
// Why:      Every audited situation is rebuilt as plain facts without an Android device or provider.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `org.junit.Assert` supplies equality and type assertions.
// Why:      Each case checks the exact answer and the text input it carries.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `SAMPLE_SYSTEM_REASON` is a name-free system reason the cases give the fallback.
// Why:      The fallback text must carry the system's reason through unchanged.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAMPLE_SYSTEM_REASON = "Permission denied";
// ```
/** Name-free reason used as the fallback case input. */
private const val SAMPLE_SYSTEM_REASON: String = "Permission denied"

// What:     `MINIMAL_FACTS` creates chosen-folder facts with every optional sign unknown.
// Why:      Each test sets only the sign that row of the audit recorded.
//
// In TS you'd write (pseudocode):
// ```ts
// function facts(overrides = {}) { return { chosenFolderRemembered: true, chosenFolderGrantHeld: true, ...overrides }; }
// ```
/** Builds chosen-folder facts with unknown optional signs and the sampled system reason. */
private fun facts(
    errorKind: ReadOnlyFolderWriteErrorKind = ReadOnlyFolderWriteErrorKind.OTHER,
    chosenFolderRemembered: Boolean = true,
    chosenFolderGrantHeld: Boolean = true,
    earlierWriteWorked: Boolean = false,
    systemReason: String = SAMPLE_SYSTEM_REASON,
): ReadOnlyFolderWriteFailureFacts = ReadOnlyFolderWriteFailureFacts(
    chosenFolderRemembered = chosenFolderRemembered,
    chosenFolderGrantHeld = chosenFolderGrantHeld,
    errorKind = errorKind,
    earlierWriteWorked = earlierWriteWorked,
    systemReason = systemReason,
)

// What:     `class ReadOnlyFolderWriteFailureTest` pins every branch of the pure decision.
// Why:      The decision must show only what the Android audit observed and never guess a cause.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("read-only folder write failure", () => { /* cases */ });
// ```
/** Checks each situation's fact and fallback rule. */
class ReadOnlyFolderWriteFailureTest {
    /** No chosen folder is Android's media library, whatever failed write came with it. */
    @Test
    fun noChosenFolderIsTheMediaLibrary() {
        /** Answer for a library with no remembered folder. */
        val answer: ReadOnlyFolderWriteFailure = decideReadOnlyFolderWriteFailure(
            facts(
                errorKind = ReadOnlyFolderWriteErrorKind.MISSING_FOLDER,
                chosenFolderRemembered = false,
                chosenFolderGrantHeld = false,
            ),
        )
        assertTrue(answer is ReadOnlyFolderWriteFailure.Situation)
        /** Decided situation of the media library answer. */
        val situation: ReadOnlyFolderSituation =
            (answer as ReadOnlyFolderWriteFailure.Situation).situation
        assertEquals(ReadOnlyFolderSituation.MEDIA_LIBRARY, situation)
    }

    /** A remembered folder without its grant is gone, never the media library. */
    @Test
    fun chosenFolderWithoutItsGrantIsGone() {
        assertEquals(
            ReadOnlyFolderWriteFailure.ChosenFolderGone,
            decideReadOnlyFolderWriteFailure(facts(chosenFolderGrantHeld = false)),
        )
    }

    /** A remembered folder whose root vanished is gone even when the grant is still listed. */
    @Test
    fun missingFolderRootWithGrantIsGone() {
        assertEquals(
            ReadOnlyFolderWriteFailure.ChosenFolderGone,
            decideReadOnlyFolderWriteFailure(facts(errorKind = ReadOnlyFolderWriteErrorKind.MISSING_FOLDER)),
        )
    }

    /** Another app whose folder lacks create support is named from its provider's application. */
    @Test
    fun anotherAppWithoutCreateSupportIsNamed() {
        /** Answer for a non-system provider with create support missing and a resolved label. */
        val answer: ReadOnlyFolderWriteFailure = decideReadOnlyFolderWriteFailure(
            facts(errorKind = ReadOnlyFolderWriteErrorKind.CREATE_UNSUPPORTED).copy(
                folderSupportsCreate = false,
                providerIsSystemStorage = false,
                providerAppName = "  Notes  ",
            ),
        )
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(
                situation = ReadOnlyFolderSituation.APP_TAKES_NO_FILES,
                appName = "Notes",
            ),
            answer,
        )
    }

    /** Without a provider application name the last text stands instead of a blank app sentence. */
    @Test
    fun anotherAppWithoutANameFallsBackToTheLastText() {
        /** Answer when the non-system provider has no application label. */
        val answer: ReadOnlyFolderWriteFailure = decideReadOnlyFolderWriteFailure(
            facts(errorKind = ReadOnlyFolderWriteErrorKind.CREATE_UNSUPPORTED).copy(
                folderSupportsCreate = false,
                providerIsSystemStorage = false,
                providerAppName = "   ",
            ),
        )
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(
                situation = ReadOnlyFolderSituation.ANYTHING_ELSE,
                systemReason = SAMPLE_SYSTEM_REASON,
            ),
            answer,
        )
    }

    /** Android's own storage provider is never called another app even without create support. */
    @Test
    fun systemStorageProviderWithoutCreateSupportIsNotAnotherApp() {
        /** Answer for the system provider whose flags lack create support. */
        val answer: ReadOnlyFolderWriteFailure = decideReadOnlyFolderWriteFailure(
            facts(errorKind = ReadOnlyFolderWriteErrorKind.CREATE_UNSUPPORTED).copy(
                folderSupportsCreate = false,
                providerIsSystemStorage = true,
                providerAppName = "External Storage",
            ),
        )
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(
                situation = ReadOnlyFolderSituation.ANYTHING_ELSE,
                systemReason = SAMPLE_SYSTEM_REASON,
            ),
            answer,
        )
    }

    /** Full drive rests on less room than the file needs, not on the error alone. */
    @Test
    fun fullDriveNeedsLessRoomThanTheFileNeeds() {
        /** Facts where 12 bytes remain for a 20-byte file. */
        val full: ReadOnlyFolderWriteFailureFacts = facts(errorKind = ReadOnlyFolderWriteErrorKind.STORAGE_FULL).copy(
            bytesAvailable = 12L,
            bytesNeeded = 20L,
        )
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.FULL_DRIVE),
            decideReadOnlyFolderWriteFailure(full),
        )
        /** The same full-card error with plenty of room left. */
        val roomy: ReadOnlyFolderWriteFailureFacts = full.copy(bytesAvailable = 200L)
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(
                situation = ReadOnlyFolderSituation.ANYTHING_ELSE,
                systemReason = SAMPLE_SYSTEM_REASON,
            ),
            decideReadOnlyFolderWriteFailure(roomy),
        )
        /** The same full-card error when room could not be measured. */
        val unknownRoom: ReadOnlyFolderWriteFailureFacts = full.copy(bytesAvailable = null)
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(
                situation = ReadOnlyFolderSituation.ANYTHING_ELSE,
                systemReason = SAMPLE_SYSTEM_REASON,
            ),
            decideReadOnlyFolderWriteFailure(unknownRoom),
        )
    }

    /** A read-only or input/output error after an earlier write worked is a drive that turned read-only. */
    @Test
    fun aDriveTurnedReadOnlyNeedsAnEarlierWrite() {
        for (kind in listOf(
            ReadOnlyFolderWriteErrorKind.READ_ONLY_FILE_SYSTEM,
            ReadOnlyFolderWriteErrorKind.INPUT_OUTPUT,
        )) {
            assertEquals(
                ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.DRIVE_BECAME_READ_ONLY),
                decideReadOnlyFolderWriteFailure(facts(errorKind = kind, earlierWriteWorked = true)),
            )
            assertEquals(
                ReadOnlyFolderWriteFailure.Situation(
                    situation = ReadOnlyFolderSituation.ANYTHING_ELSE,
                    systemReason = SAMPLE_SYSTEM_REASON,
                ),
                decideReadOnlyFolderWriteFailure(facts(errorKind = kind, earlierWriteWorked = false)),
            )
        }
    }

    /** Any other refused write after an earlier one worked is a folder that could be written before. */
    @Test
    fun aRefusedWriteAfterAnEarlierWriteIsAFolderThatCouldBeWrittenBefore() {
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.FOLDER_COULD_BE_WRITTEN_BEFORE),
            decideReadOnlyFolderWriteFailure(
                facts(errorKind = ReadOnlyFolderWriteErrorKind.REFUSED_WRITE, earlierWriteWorked = true),
            ),
        )
    }

    /** An unambiguous card write-protection fact selects the card text, and unknown stays the last text. */
    @Test
    fun cardWriteProtectionNeedsAnUnambiguousFact() {
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.CARD_WRITE_PROTECTED),
            decideReadOnlyFolderWriteFailure(facts().copy(cardWriteProtected = true)),
        )
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(
                situation = ReadOnlyFolderSituation.ANYTHING_ELSE,
                systemReason = SAMPLE_SYSTEM_REASON,
            ),
            decideReadOnlyFolderWriteFailure(facts().copy(cardWriteProtected = null)),
        )
    }

    /** An unambiguous network-file-system fact selects the shared folder text, and unknown stays the last text. */
    @Test
    fun sharedFolderNeedsAnUnambiguousFact() {
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(ReadOnlyFolderSituation.SHARED_FOLDER),
            decideReadOnlyFolderWriteFailure(facts().copy(networkFileSystem = true)),
        )
        assertEquals(
            ReadOnlyFolderWriteFailure.Situation(
                situation = ReadOnlyFolderSituation.ANYTHING_ELSE,
                systemReason = SAMPLE_SYSTEM_REASON,
            ),
            decideReadOnlyFolderWriteFailure(facts().copy(networkFileSystem = false)),
        )
    }
}
