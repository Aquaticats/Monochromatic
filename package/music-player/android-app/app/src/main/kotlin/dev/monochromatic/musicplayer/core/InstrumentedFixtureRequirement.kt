// Requirement for device tests that need prepared synthetic audio fixtures.

// What:     `package ...core` places the requirement beside the pure-logic core it serves.
// Why:      The device tests and host JVM tests share one loud failure message and one repair instruction.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `object InstrumentedFixtureRequirement` groups the requirement for device audio fixtures.
// Why:      One checked place names the preparation task when audio or a fixture is absent.
//
// In TS you'd write (pseudocode):
// ```ts
// export const InstrumentedFixtureRequirement = { require };
// ```
/**
 * Loud precondition for instrumentation cases that cover decoding and playback.
 *
 * Device cases must fail red when their indexed audio or pushed fixtures are absent,
 * instead of an assumption skip hiding missing coverage.
 */
object InstrumentedFixtureRequirement {
    // What:     `const val PREPARE_COMMAND` is the task that hosts the fixture preparation route.
    // Why:      Every failure names one copy-pasteable command that prepares the audio and permission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const PREPARE_COMMAND = 'pants --no-pantsd export-codegen //package/music-player/android-app:test.instrumented';
    // ```
    /** Task that prepares and verifies the disposable device audio fixtures. */
    const val PREPARE_COMMAND: String = "pants --no-pantsd export-codegen //package/music-player/android-app:test.instrumented"

    // What:     `fun require(condition, failure)` throws an AssertionError when the condition is false.
    // Why:      A missing fixture or permission must end the device case red and tell the reader how to prepare it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function require(condition: boolean, failure: string): void {
    //   if (!condition) throw new Error(`${failure}; run ${PREPARE_COMMAND}`);
    // }
    // ```
    /**
     * Fails the case loudly when a required audio fixture or permission is missing.
     *
     * @param condition whether the required fixture or permission is present
     * @param failure what is missing, named in plain words
     * @throws AssertionError with the missing requirement and the fixture-preparation command
     */
    fun require(condition: Boolean, failure: String) {
        // What:     `if (!condition) throw AssertionError(...)` reports the missing requirement as a test failure.
        // Why:      JUnit marks this red instead of skipping the case,
        //           so missing decoder or playback coverage is visible.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!condition) throw new Error(`${failure}; run ${PREPARE_COMMAND}`);
        // ```
        if (!condition) {
            throw AssertionError(
                "$failure. Device decoder and playback tests need the indexed synthetic audio fixtures and " +
                    "READ_MEDIA_AUDIO; prepare them by running `$PREPARE_COMMAND` on a connected device.",
            )
        }
    }
}
