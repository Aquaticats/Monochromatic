// What:     `package dev.monochromatic.musicplayer.core` places the pure read-only folder notification tests beside
//           the other platform-independent tests.
// Why:      The fingerprint, the change-situation rule and the delivery decision need no Android runtime, so JVM
//           tests cover every branch without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `org.junit.Assert` supplies the equality, truth and throw assertions.
// Why:      Each case checks one guard of the fingerprint or the delivery decision.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "vitest";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `private const val DESIGN_VERSION: String = "0.1.21"` is the invented version the notice cases build
//           their help address with.
// Why:      Every situation needs a version, and a fixed invented one keeps the test free of the app's version.
//
// In TS you'd write (pseudocode):
// ```ts
// const DESIGN_VERSION = "0.1.21";
// ```
/** Invented version name the read-only notice cases use. */
private const val DESIGN_VERSION: String = "0.1.21"

// What:     `class ReadOnlyFolderNotificationTest` checks the fingerprint, the change rule and the delivery.
// Why:      These are the pure guards that keep a folder's remembered state private and make a refused post log
//           exactly one warning with its cause.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("read-only folder notification", () => { /* cases */ });
// ```
/** Checks the folder fingerprint, the three change situations and the delivery guards. */
class ReadOnlyFolderNotificationTest {
    // What:     `class Delivery` records what one delivery call passed to its lambdas.
    // Why:      Each case asserts what was posted, remembered and warned without touching Android.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // class Delivery { posted = []; remembered = []; warnings = []; causes = []; }
    // ```
    /** Records the notices, remembered situations and warnings of one delivery call. */
    private class Delivery {
        /** Notices handed to the poster, in order. */
        val posted = ArrayList<ReadOnlyFolderNotice>()

        /** Situations handed to the remember callback, in order. */
        val remembered = ArrayList<ReadOnlyFolderSituation>()

        /** Warning messages, in order. */
        val warnings = ArrayList<String>()

        /** Caught failures that came with the warnings, in order. */
        val causes = ArrayList<Throwable?>()
    }

    // What:     `fun deliver(...)` runs one delivery call with defaults that allow posting.
    // Why:      Most cases change one input only, so the defaults make each guard visible alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function deliver(a): [boolean, Delivery] { /* call deliverReadOnlyFolderNotice with defaults */ }
    // ```
    /** Runs one delivery with the given previous situation and injected steps, and returns its result and record. */
    private fun deliver(
        previous: ReadOnlyFolderSituation? = null,
        remembered: () -> ReadOnlyFolderSituation? = { previous },
        verdict: () -> NotificationPostVerdict = { NotificationPostVerdict.POST },
        noticeFor: (ReadOnlyFolderSituation) -> ReadOnlyFolderNotice = { situation ->
            ReadOnlyFolderNotice(
                situation = situation,
                title = "A title",
                body = "A body",
                isChange = isReadOnlyFolderChangeSituation(situation),
                helpPageUrl = "https://example.invalid/help",
            )
        },
        post: (ReadOnlyFolderNotice, Delivery) -> Unit = { notice, delivery -> delivery.posted.add(notice) },
        remember: (ReadOnlyFolderSituation, Delivery) -> Unit = { situation, delivery ->
            delivery.remembered.add(situation)
        },
    ): Pair<Boolean, Delivery> {
        /** Record of everything the call passed to its injected steps. */
        val delivery = Delivery()
        /** Whether the call reported a post. */
        val result: Boolean = deliverReadOnlyFolderNotice(
            situation = ReadOnlyFolderSituation.SHARED_FOLDER,
            remembered = remembered,
            verdict = verdict,
            noticeFor = noticeFor,
            post = { notice -> post(notice, delivery) },
            remember = { situation -> remember(situation, delivery) },
            warn = { message, cause ->
                delivery.warnings.add(message)
                delivery.causes.add(cause)
            },
        )
        return result to delivery
    }

    // What:     `theFingerprintIsStableDistinctAndHoldsNoPathText` checks the hash used to remember a folder.
    // Why:      The remembered state must find the same folder after a restart without holding a readable path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("fingerprint", () => { expect(fingerprint(path)).toMatch(/^[0-9a-f]{64}$/); ... });
    // ```
    /** The fingerprint is a stable lowercase SHA-256 hex digest, distinct per folder and free of path text. */
    @Test
    fun theFingerprintIsStableDistinctAndHoldsNoPathText() {
        /** One invented folder path whose readable words must not survive into the fingerprint. */
        val folder: String = "/storage/invented/Secret Album/My Music"
        /** Fingerprint of [folder]. */
        val first: String = readOnlyFolderFingerprint(folder)
        /** Fingerprint of the same folder computed again. */
        val second: String = readOnlyFolderFingerprint(folder)
        /** Fingerprint of a different invented folder. */
        val other: String = readOnlyFolderFingerprint("/storage/invented/Other Album")
        assertEquals("the fingerprint is stable", first, second)
        assertNotEquals("different folders get different fingerprints", first, other)
        assertEquals("the fingerprint is one SHA-256 hex digest", 64, first.length)
        assertTrue("the fingerprint holds only lowercase hex digits", first.all { character ->
            character in '0'..'9' || character in 'a'..'f'
        })
        assertFalse("the fingerprint holds no slash", first.contains("/"))
        assertFalse("the fingerprint holds no folder word", first.contains("Secret"))
        assertFalse("the fingerprint holds no album word", first.contains("Album"))
        assertFalse("the fingerprint holds no music word", first.contains("Music"))
    }

    // What:     `anEmptyFolderIsRefused` checks that a blank identity cannot become a remembered key.
    // Why:      Every folder has an identity; an empty string would silently merge unrelated calls into one key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("empty folder", () => { expect(() => fingerprint("")).toThrow(); });
    // ```
    /** An empty folder identity is a caller error. */
    @Test
    fun anEmptyFolderIsRefused() {
        assertThrows(IllegalArgumentException::class.java) {
            readOnlyFolderFingerprint("")
        }
    }

    // What:     `theChangeRuleMatchesTheNoticeFlagForEverySituation` compares the pure helper with the notice.
    // Why:      The notification chooses its channel from the helper while the text builder sets `isChange`, so
    //           both must agree for all eight situations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("change rule", () => { for (const s of situations) expect(isChange(s)).toBe(readOnlyFolderNotice(s, version).isChange); });
    // ```
    /** Only the three change situations report a change, matching the notice builder's flag. */
    @Test
    fun theChangeRuleMatchesTheNoticeFlagForEverySituation() {
        for (situation in ReadOnlyFolderSituation.entries) {
            /** Inputs the two named situations need to build their notice text. */
            val appName: String = if (situation == ReadOnlyFolderSituation.APP_TAKES_NO_FILES) "Notes" else ""
            /** The system reason the fallback situation needs. */
            val systemReason: String = if (situation == ReadOnlyFolderSituation.ANYTHING_ELSE) "Permission denied." else ""
            /** Notice the design builder returns for this situation. */
            val notice: ReadOnlyFolderNotice = readOnlyFolderNotice(
                situation = situation,
                versionName = DESIGN_VERSION,
                appName = appName,
                systemReason = systemReason,
            )
            assertEquals(
                "the change rule matches the notice flag for ${situation.name}",
                notice.isChange,
                isReadOnlyFolderChangeSituation(situation),
            )
        }
        /** Exactly the three change situations the design names. */
        val changes: Set<ReadOnlyFolderSituation> = setOf(
            ReadOnlyFolderSituation.DRIVE_BECAME_READ_ONLY,
            ReadOnlyFolderSituation.FOLDER_COULD_BE_WRITTEN_BEFORE,
            ReadOnlyFolderSituation.FULL_DRIVE,
        )
        assertEquals(changes, ReadOnlyFolderSituation.entries.filter(::isReadOnlyFolderChangeSituation).toSet())
    }

    // What:     `aRememberedSituationPostsNothing` checks the once-per-folder-and-situation guard.
    // Why:      D147 posts once for a folder and a situation, so a repeat report must not even ask the platform.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("repeat is quiet", () => { const [ok, d] = deliver({ previous: SHARED_FOLDER }); expect(ok).toBe(false); });
    // ```
    /** A folder whose remembered situation equals the new one posts nothing and changes nothing. */
    @Test
    fun aRememberedSituationPostsNothing() {
        /** Whether the verdict was read for the repeated situation. */
        var asked: Boolean = false
        val (result, delivery) = deliver(
            previous = ReadOnlyFolderSituation.SHARED_FOLDER,
            verdict = {
                asked = true
                NotificationPostVerdict.POST
            },
        )
        assertFalse(result)
        assertFalse("a remembered repeat does not ask the platform state", asked)
        assertTrue(delivery.posted.isEmpty())
        assertTrue(delivery.remembered.isEmpty())
        assertTrue(delivery.warnings.isEmpty())
    }

    // What:     `aChangedSituationPostsAndRemembersTheNewOne` checks that a changed situation is posted again.
    // Why:      D147 posts again when the situation of that folder changed, and the new one becomes the memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("changed situation", () => { const [ok, d] = deliver({ previous: MEDIA_LIBRARY }); expect(d.remembered).toEqual([SHARED_FOLDER]); });
    // ```
    /** An old remembered situation lets the new one post and stores the new one. */
    @Test
    fun aChangedSituationPostsAndRemembersTheNewOne() {
        val (result, delivery) = deliver(previous = ReadOnlyFolderSituation.MEDIA_LIBRARY)
        assertTrue(result)
        assertEquals(1, delivery.posted.size)
        assertEquals(
            ReadOnlyFolderSituation.SHARED_FOLDER,
            delivery.posted.single().situation,
        )
        assertEquals(listOf(ReadOnlyFolderSituation.SHARED_FOLDER), delivery.remembered)
        assertTrue(delivery.warnings.isEmpty())
    }

    // What:     `everyRefusedVerdictPostsNothingAndLogsOneWarningWithItsReason` checks the no-fallback refusal.
    // Why:      A refused post must log one line naming the reason, remember nothing and never name the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("refused verdict", () => { for (const v of refusals) { const [ok, d] = deliver({ verdict: () => v }); expect(d.warnings.length).toBe(1); } });
    // ```
    /** Each non-post verdict logs one warning with its reason, posts nothing and remembers nothing. */
    @Test
    fun everyRefusedVerdictPostsNothingAndLogsOneWarningWithItsReason() {
        for (refusal in NotificationPostVerdict.entries.filter { verdict -> verdict != NotificationPostVerdict.POST }) {
            val (result, delivery) = deliver(verdict = { refusal })
            assertFalse("${refusal.name} reports no post", result)
            assertTrue(delivery.posted.isEmpty())
            assertTrue(delivery.remembered.isEmpty())
            assertEquals(1, delivery.warnings.size)
            assertTrue(delivery.warnings.single().contains(refusal.name))
            assertFalse(delivery.warnings.single().contains("Secret"))
            assertEquals(listOf<Throwable?>(null), delivery.causes)
        }
    }

    // What:     `aPostThatFailsLogsItsCauseAndRemembersNothing` checks the failure path of the platform post.
    // Why:      D147 has no in-window fallback, so a thrown post reaches one warning with its cause and no memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("post throws", () => { const f = new Error("died"); const [ok, d] = deliver({ post: () => { throw f; } }); expect(d.causes).toEqual([f]); });
    // ```
    /** A poster that throws is logged with its cause, posts nothing and remembers nothing. */
    @Test
    fun aPostThatFailsLogsItsCauseAndRemembersNothing() {
        /** Failure the poster throws. */
        val failure = IllegalStateException("system service died")
        val (result, delivery) = deliver(post = { _, _ -> throw failure })
        assertFalse(result)
        assertTrue(delivery.posted.isEmpty())
        assertTrue(delivery.remembered.isEmpty())
        assertEquals(1, delivery.warnings.size)
        assertEquals(listOf<Throwable?>(failure), delivery.causes)
    }

    // What:     `eachReadingStepThatThrowsIsLoggedWithItsCauseAndNeverEscapes` checks all caught errors.
    // Why:      Reading the memory, the verdict or the notice text may throw; none may escape the caller or be
    //           swallowed without its cause.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("each step throws", () => { /* remembered, verdict, noticeFor and remember failures */ });
    // ```
    /** Every injected step that throws becomes one warning with its cause and no escaped exception. */
    @Test
    fun eachReadingStepThatThrowsIsLoggedWithItsCauseAndNeverEscapes() {
        /** Failure used for each throwing step. */
        val failure = SecurityException("no access")
        /** Each call changes one step to throw [failure]. */
        val cases: List<Pair<String, () -> Pair<Boolean, Delivery>>> = listOf(
            "remembered" to { deliver(remembered = { throw failure }) },
            "verdict" to { deliver(verdict = { throw failure }) },
            "noticeFor" to { deliver(noticeFor = { throw failure }) },
            "remember" to { deliver(remember = { _, _ -> throw failure }) },
        )
        for ((name, run) in cases) {
            /** Outcome of the one throwing step. */
            val (result, delivery) = run()
            assertFalse("$name failure reports no post", result)
            assertEquals("$name failure logs one warning", 1, delivery.warnings.size)
            assertEquals("$name failure carries its cause", listOf<Throwable?>(failure), delivery.causes)
            if (name != "remember") {
                assertTrue("$name failure posts nothing", delivery.posted.isEmpty())
            } else {
                assertEquals("a remember failure follows a post", 1, delivery.posted.size)
            }
        }
    }
}
