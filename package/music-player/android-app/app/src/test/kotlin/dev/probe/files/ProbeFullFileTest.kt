// What:     `package dev.probe.files` puts this test beside the provider it tests.
// Why:      `ProbeFullFile` is visible only inside that package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.probe.files

// What:     `ErrnoException` is a failure carrying a Linux error number.
// Why:      the test reads the number the refused write carries.
//
// In TS you'd write (pseudocode):
// ```ts
// // Node's system errors with a `code`.
// ```
import android.system.ErrnoException

// What:     `OsConstants` holds the numbers Linux gives its errors.
// Why:      the expected number is read from it instead of typed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { constants } from "node:os";
// ```
import android.system.OsConstants

// What:     JUnit's `assertEquals` fails the test when two values differ.
// Why:      it compares the error number.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals

// What:     JUnit's `assertThrows` runs a block and fails unless it throws the named type.
// Why:      the write must fail, and the failure is what is looked at.
//
// In TS you'd write (pseudocode):
// ```ts
// import { throws } from "node:assert";
// ```
import org.junit.Assert.assertThrows

// What:     `@Test` marks a method the test runner calls.
// Why:      without it the method never runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// ```
import org.junit.Test

// What:     `@RunWith` picks who runs the class.
// Why:      plain JUnit has only empty stand-ins of Android's classes.
//
// In TS you'd write (pseudocode):
// ```ts
// // Choosing a test environment, such as jsdom.
// ```
import org.junit.runner.RunWith

// What:     Robolectric runs tests against a real copy of Android's classes on this computer.
// Why:      `ErrnoException` and `OsConstants` then behave as on a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // A test environment.
// ```
import org.robolectric.RobolectricTestRunner

/**
 * What:
 * the tests of the provider's virtual full file. `@RunWith(...::class)` names the runner by its class.
 * Why:
 * an emulator run that shows nothing about a full drive must not be a fault of the stand-in.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * describe("ProbeFullFile", () => { ... });
 * ```
 */
@RunWith(RobolectricTestRunner::class)
class ProbeFullFileTest {
    /**
     * What:
     * a write of one byte must throw with the number for no space left. `::class.java` is the type
     * passed as a value; `byteArrayOf(1)` is a one-byte array.
     * Why:
     * the player maps that number to its full-drive path.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * it("fails a write with ENOSPC", () => { ... });
     * ```
     */
    @Test
    fun aWriteFailsWithNoSpaceLeft() {
        // What:     `val` is `const`. The braces after the call are the block `assertThrows` runs.
        // Why:      the thrown failure is kept to read its number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const failure = catchError(() => new ProbeFullFile().onWrite(0, 1, new Uint8Array([1])));
        // ```
        val failure: ErrnoException = assertThrows(ErrnoException::class.java) {
            ProbeFullFile().onWrite(0L, 1, byteArrayOf(1))
        }
        assertEquals(OsConstants.ENOSPC, failure.errno)
    }

    /**
     * What:
     * the file says it holds nothing, and asking for it to be stored succeeds.
     * Why:
     * the base class fails both calls, which would end a write before its refusal.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * it("is empty and syncs", () => { ... });
     * ```
     */
    @Test
    fun theFileIsEmptyAndSyncs() {
        // Make one file and ask it both things; a throw fails the test.
        val file = ProbeFullFile()
        assertEquals(0L, file.onGetSize())
        file.onFsync()
    }
}
