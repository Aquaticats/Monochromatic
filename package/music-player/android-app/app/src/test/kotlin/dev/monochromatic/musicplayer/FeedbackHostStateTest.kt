// What:     `package dev.monochromatic.musicplayer` places this test beside the feedback host it checks.
// Why:      Same-package tests call `FeedbackHostState` and `feedbackFolderOpenFailed` without imports.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import dev.monochromatic.musicplayer.core.FeedbackKind` and the message types the tests build.
// Why:      The tests build messages of each kind and check the queue that the host keeps.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FeedbackKind, FeedbackMessage } from "./core/FeedbackQueue";
// ```
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FeedbackMessage

// What:     JUnit assertions and the test annotation register each host check.
// Why:      Every queue state is compared with an explicit expected value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import kotlinx.coroutines.runBlocking

// What:     `private const val FOUR_SECONDS_MS: Long = 4_000L` is the default visible time the queue gives a message.
// Why:      The platform-timeout cases compare against it, so the accepted default is stated once.
//
// In TS you'd write (pseudocode):
// ```ts
// const FOUR_SECONDS_MS = 4000;
// ```
/** Default visible time in milliseconds of a message, before any platform adjustment. */
private const val FOUR_SECONDS_MS: Long = 4_000L

// What:     `private const val TEN_SECONDS_MS: Long = 10_000L` is a longer timeout the platform can recommend.
// Why:      Android's `Time to take action` setting offers 10 seconds as its first longer choice, so a host that follows
//           it must keep the pill for that whole time.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEN_SECONDS_MS = 10_000;
// ```
/** Longer visible time in milliseconds that the platform's accessibility timeout can recommend. */
private const val TEN_SECONDS_MS: Long = 10_000L

// What:     `class FeedbackHostStateTest` checks that the host shows, dismisses, and expires messages on the clock it
//           is given.
// Why:      The host is the one place where producers, the overlay, and the expiry effect meet, so its state is checked
//           here.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("FeedbackHostState", () => { ... });
// ```
/** Verifies the host's show, dismiss, order, folder message, and expiry behavior with an injected clock. */
class FeedbackHostStateTest {
    // What:     `private var nowMs: Long` is the test clock that the host reads.
    // Why:      Tests move time explicitly, so expiry is checked without real waiting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let nowMs = 0;
    // ```
    /** Clock value in milliseconds that the host reads for each show and expiry. */
    private var nowMs: Long = 0L

    // What:     `private fun errorMessage(id: String): FeedbackMessage` builds an error message with the given id.
    // Why:      Each test needs an error message, and the id decides which message a dismiss removes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const errorMessage = (id: string): FeedbackMessage => ({ id, text: "Failed", kind: "ERROR", actionLabel: null });
    // ```
    /** Returns an error message with the given id and fixed text. */
    private fun errorMessage(id: String): FeedbackMessage = FeedbackMessage(
        id = id,
        text = "Failed",
        kind = FeedbackKind.ERROR,
        actionLabel = null,
    )

    // What:     `private fun undoMessage(id: String): FeedbackMessage` builds an Undo message with the given id.
    // Why:      The order test needs an Undo message beside the error message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const undoMessage = (id: string): FeedbackMessage => ({ id, text: "Removed", kind: "UNDO", actionLabel: "Undo"
    //           });
    // ```
    /** Returns an Undo message with the given id and an Undo action label. */
    private fun undoMessage(id: String): FeedbackMessage = FeedbackMessage(
        id = id,
        text = "Removed",
        kind = FeedbackKind.UNDO,
        actionLabel = "Undo",
    )

    // What:     `fun showMakesMessageVisibleAtClock` checks that a shown message is visible and expires on its time.
    // Why:      The expiry effect reads the next expiry, so it must be the show time plus the default visible time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("show", () => { host.showFeedback(err); expect(host.queue.visible()).toHaveLength(1); });
    // ```
    /** Confirms that a shown message is visible and that its expiry is the show time plus the default duration. */
    @Test
    fun showMakesMessageVisibleAtClock() {
        nowMs = 1_000L
        val host = FeedbackHostState(clockMs = { nowMs })
        host.showFeedback(errorMessage("error-a"))
        assertEquals(listOf("error-a"), host.queue.visible().map { message -> message.id })
        assertEquals(5_000L, host.queue.nextExpiryMs())
    }

    // What:     `fun dismissRemovesOnlyNamedMessage` checks that dismiss removes only the message with its id.
    // Why:      The user dismisses one message from the overlay, and the other message must stay visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("dismiss", () => { host.dismiss("undo-a"); expect(ids).toEqual(["error-a"]); });
    // ```
    /** Confirms that dismissing one id leaves the other visible message in place. */
    @Test
    fun dismissRemovesOnlyNamedMessage() {
        nowMs = 0L
        val host = FeedbackHostState(clockMs = { nowMs })
        host.showFeedback(undoMessage("undo-a"))
        host.showFeedback(errorMessage("error-a"))
        host.dismiss("undo-a")
        assertEquals(listOf("error-a"), host.queue.visible().map { message -> message.id })
    }

    // What:     `fun visibleOrdersUndoAboveError` checks the display order of the two kinds.
    // Why:      The design puts Undo above Error whatever the order of the shows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("order", () => expect(visibleIds).toEqual(["undo-a", "error-a"]));
    // ```
    /** Confirms that Undo is drawn above Error even when Error was shown first. */
    @Test
    fun visibleOrdersUndoAboveError() {
        nowMs = 0L
        val host = FeedbackHostState(clockMs = { nowMs })
        host.showFeedback(errorMessage("error-a"))
        host.showFeedback(undoMessage("undo-a"))
        assertEquals(listOf("undo-a", "error-a"), host.queue.visible().map { message -> message.id })
    }

    // What:     `fun expireDropsMessagesPastTheirTime` checks that expiry removes a message once its time has passed.
    // Why:      A message must leave the overlay on its own, and the expiry loop returns at once when the time has
    //           passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("expire", async () => { await host.expireAt(5000); expect(host.queue.visible()).toEqual([]); });
    // ```
    /** Confirms that a message is removed once the clock has moved past its expiry. */
    @Test
    fun expireDropsMessagesPastTheirTime() {
        nowMs = 1_000L
        val host = FeedbackHostState(clockMs = { nowMs })
        host.showFeedback(errorMessage("error-a"))
        nowMs = 6_000L
        runBlocking {
            host.expireAt(expiryMs = 5_000L)
        }
        assertTrue(host.queue.visible().isEmpty())
        assertNull(host.queue.nextExpiryMs())
    }

    /** Confirms expireAt waits and rechecks the clock until the clock reaches the expiry. */
    @Test
    fun expireAtWaitsUntilTheClockReachesTheExpiry() {
        /** Clock reads: show time, then values before and at the expiry that advance on each read. */
        var reads: Int = 0
        val expiryMs: Long = FOUR_SECONDS_MS
        /** Whether the message is still visible when asked. */
        var visible: () -> Boolean = { false }
        /** Whether expireAt read a clock value before the expiry, which only its wait loop does. */
        var checkedBeforeExpiry: Boolean = false
        /** Whether expireAt has started reading its clock, after showFeedback took the first read. */
        var expiryStarted: Boolean = false
        val host = FeedbackHostState(clockMs = {
            reads += 1
            /** Clock value this read answers: show time, then values before and at the expiry. */
            val read: Long = when (reads) {
                1 -> 0L
                2 -> expiryMs - 6L
                3 -> expiryMs - 3L
                else -> expiryMs
            }
            if (expiryStarted && read < expiryMs) {
                assertTrue("the message stays visible until the clock reaches expiry", visible())
                checkedBeforeExpiry = true
            }
            read
        })
        visible = { host.queue.visible().isNotEmpty() }
        host.showFeedback(errorMessage("error-a"))
        assertEquals(expiryMs, host.queue.nextExpiryMs())
        expiryStarted = true
        runBlocking {
            host.expireAt(expiryMs = expiryMs)
        }
        assertTrue("expireAt checked the clock before the deadline", checkedBeforeExpiry)
        assertTrue("the expiry clock was rechecked after the first delay", reads >= 4)
        assertTrue(host.queue.visible().isEmpty())
        assertNull(host.queue.nextExpiryMs())
    }

    /** Returns a notice message with the given id and no action. */
    private fun noticeMessage(id: String): FeedbackMessage = FeedbackMessage(
        id = id,
        text = "Notice $id",
        kind = FeedbackKind.NOTICE,
        actionLabel = null,
    )

    // What:     `fun folderOpenFailedIsErrorWithoutAction` checks the folder error message.
    // Why:      The folder error is a plain error with no button, and its text must be present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("folder error", () => expect(feedbackFolderOpenFailed().kind).toBe("ERROR"));
    // ```
    /** Confirms that the folder error is an error message with no action and non-blank text. */
    @Test
    fun folderOpenFailedIsErrorWithoutAction() {
        val message: FeedbackMessage = feedbackFolderOpenFailed()
        assertEquals(FeedbackKind.ERROR, message.kind)
        assertNull(message.actionLabel)
        assertTrue(message.text.isNotBlank())
    }

    // What:     `fun aLongerRecommendedTimeoutLengthensThePillOnly` checks the platform's timeout reaches the pill.
    // Why:      D8 as amended on 2026-12-04 makes the Undo and notice pill follow the system accessibility timeout, and
    //           D83 keeps the two-line error message on its own fixed time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a longer recommended timeout lengthens the pill", () => { ... });
    // ```
    /** Confirms a longer platform timeout lengthens an Undo message and leaves an error on its default time. */
    @Test
    fun aLongerRecommendedTimeoutLengthensThePillOnly() {
        nowMs = 0L
        val host = FeedbackHostState(
            clockMs = { nowMs },
            recommendedTimeoutMs = { _, _ -> TEN_SECONDS_MS },
        )
        host.showFeedback(undoMessage("undo-a"))
        assertEquals(TEN_SECONDS_MS, host.queue.nextExpiryMs())
        host.dismiss("undo-a")
        host.showFeedback(errorMessage("error-a"))
        assertEquals(FOUR_SECONDS_MS, host.queue.nextExpiryMs())
    }

    // What:     `fun theRecommendedTimeoutIsAskedWithWhetherThePillOffersAnAction` checks what the host asks.
    // Why:      Material 3's snackbar host asks with the content a message carries: text and an icon always, and the
    //           control only when the message has an action, so a host that asked for a control on a notice would read a
    //           longer timeout than the platform means.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the platform is asked with the pill's own content", () => { ... });
    // ```
    /** Confirms the platform is asked once per pill with the default time and whether it offers an action. */
    @Test
    fun theRecommendedTimeoutIsAskedWithWhetherThePillOffersAnAction() {
        /** Each original time and action flag the host asked the platform with, in order. */
        val asked: MutableList<Pair<Long, Boolean>> = mutableListOf()
        val host = FeedbackHostState(
            clockMs = { nowMs },
            recommendedTimeoutMs = { originalMs, hasAction ->
                asked += originalMs to hasAction
                originalMs
            },
        )
        host.showFeedback(undoMessage("undo-a"))
        host.showFeedback(noticeMessage("notice-a"))
        host.showFeedback(errorMessage("error-a"))
        assertEquals(listOf(FOUR_SECONDS_MS to true, FOUR_SECONDS_MS to false), asked)
    }

    // What:     `fun anIndefiniteRecommendedTimeoutKeepsThePill` checks the platform's "indefinite" answer.
    // Why:      `getRecommendedTimeoutMillis` answers `Int.MAX_VALUE` when the user asked for no timeout, which the
    //           Compose wrapper hands on as `Long.MAX_VALUE`; the pill must then stay until it is dismissed rather than
    //           overflow its expiry. The clock starts one millisecond below the largest value here, because a plain sum
    //           of that show time and `Long.MAX_VALUE` wraps to a negative clock value, so the case fails when the
    //           expiry stops saturating.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("an indefinite timeout keeps the pill", () => { ... });
    // ```
    /** Confirms an indefinite platform timeout keeps the pill visible with a saturated expiry until dismissed. */
    @Test
    fun anIndefiniteRecommendedTimeoutKeepsThePill() {
        nowMs = Long.MAX_VALUE - 1L
        val host = FeedbackHostState(
            clockMs = { nowMs },
            recommendedTimeoutMs = { _, _ -> Long.MAX_VALUE },
        )
        host.showFeedback(noticeMessage("notice-a"))
        assertEquals(Long.MAX_VALUE, host.queue.nextExpiryMs())
        assertEquals(listOf("notice-a"), host.queue.expire(nowMs = Long.MAX_VALUE).visible().map { it.id })
        host.dismiss("notice-a")
        assertNull(host.queue.nextExpiryMs())
    }

    // What:     `fun aHeldPillKeepsItsPlaceAndStartsOverOnRelease` checks the host's pause of D8's amendment.
    // Why:      The overlay reports the pill in use by id, and the host is where that report meets the queue's clock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a held pill keeps its place and starts over on release", () => { ... });
    // ```
    /** Confirms a held pill asks for no expiry, survives its time, and gets the whole time again on release. */
    @Test
    fun aHeldPillKeepsItsPlaceAndStartsOverOnRelease() {
        nowMs = 0L
        val host = FeedbackHostState(clockMs = { nowMs })
        host.showFeedback(undoMessage("undo-a"))
        host.hold("undo-a")
        assertNull(host.queue.nextExpiryMs())
        nowMs = TEN_SECONDS_MS
        assertEquals(listOf("undo-a"), host.queue.expire(nowMs).visible().map { it.id })
        host.release("undo-a")
        assertEquals(TEN_SECONDS_MS + FOUR_SECONDS_MS, host.queue.nextExpiryMs())
    }
}
