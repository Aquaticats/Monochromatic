// What:     `package dev.probe.files` puts this test beside the provider it tests.
// Why:      `ProbeSupport` is visible only inside that package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.probe.files

// What:     JUnit's `assertThrows` runs a block and fails unless it throws the named type.
// Why:      the writing open must fail, and the failure is what is looked at.
//
// In TS you'd write (pseudocode):
// ```ts
// import { throws } from "node:assert";
// ```
import org.junit.Assert.assertThrows

// What:     JUnit's `assertTrue` fails the test when its value is false.
// Why:      it checks the words of the refusal.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ok } from "node:assert";
// ```
import org.junit.Assert.assertTrue

// What:     `@Test` marks a method the test runner calls.
// Why:      without it the method never runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// ```
import org.junit.Test

// What:     `FileNotFoundException` is the failure a provider answers an open with.
// Why:      the test names the type it expects.
//
// In TS you'd write (pseudocode):
// ```ts
// class FileNotFoundError extends Error {}
// ```
import java.io.FileNotFoundException

/**
 * What:
 * the tests of the provider's `full` mode.
 * Why:
 * an emulator run that shows nothing about a full drive must not be a fault of the stand-in.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * describe("full mode", () => { ... });
 * ```
 */
class ProbeFullModeTest {
    /**
     * What:
     * a writing open in mode `full` must fail with the words for no space left.
     * `::class.java` is the type passed as a value; `!!` states that the message is not null.
     * Why:
     * the player recognizes a full drive by those words.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * it("refuses a writing open with ENOSPC", () => { ... });
     * ```
     */
    @Test
    fun aWritingOpenIsRefusedForNoSpace() {
        // What:     `val` is `const`. The braces after the call are the block `assertThrows` runs.
        // Why:      the thrown failure is kept to read its message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const failure = catchError(() => refuseWriteWhenFull("full", true));
        // ```
        val failure: FileNotFoundException = assertThrows(FileNotFoundException::class.java) {
            ProbeSupport.refuseWriteWhenFull("full", true)
        }
        assertTrue(failure.message!!.contains("ENOSPC"))
    }

    /**
     * What:
     * reading stays possible on a full drive, and so does writing in another mode.
     * Why:
     * the mode must take away writing only.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * it("lets reads and other modes through", () => { ... });
     * ```
     */
    @Test
    fun readingAndOtherModesAreNotRefused() {
        // A throw from either call fails the test.
        ProbeSupport.refuseWriteWhenFull("full", false)
        ProbeSupport.refuseWriteWhenFull("allow", true)
    }
}
