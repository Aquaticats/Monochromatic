// A small latch-ordered reproduction of the Compose runtime null scope in addPendingInvalidationsLocked.

// What:     `package ...wiring` places this reproduction beside the Robolectric Compose wiring tests.
// Why:      The test mounts a Compose composition under the same rule and Robolectric configuration.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `Box` lays out the two reading composables beside each other.
// Why:      Each reader must be its own restartable scope that observes the same state objects.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from "@compose/foundation-layout";
// ```
import androidx.compose.foundation.layout.Box

// What:     `Text` draws the values each reader observes.
// Why:      A drawing composable keeps each reader a real restartable composable scope.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text } from "@compose/material3";
// ```
import androidx.compose.material3.Text

// What:     `Recomposer` is the scheduler whose `currentState` reports the pending-work transition.
// Why:      The test subscribes to that state change to run inside Recomposer.invalidate's drain window.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Recomposer } from "@compose/runtime";
// ```
import androidx.compose.runtime.Recomposer

// What:     `SideEffect` runs after the first composition applies its remembered objects.
// Why:      The effect starts the collector before applyChanges drains pending modifications.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from "@compose/runtime";
// ```
import androidx.compose.runtime.SideEffect

// What:     `mutableStateOf` makes the observed Compose states.
// Why:      The outer state is read by two scopes and the trigger state is written on another thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import { signal } from "@compose/runtime";
// ```
import androidx.compose.runtime.mutableStateOf

// What:     `Snapshot` advances the global snapshot so the background write reaches Compose observers.
// Why:      A state write from another thread is advertised by sendApplyNotifications.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Snapshot } from "@compose/runtime";
// ```
import androidx.compose.runtime.snapshots.Snapshot

// What:     `createComposeRule` is the v2 Compose test rule with StandardTestDispatcher.
// Why:      The v2 rule queues the Recomposer resumption instead of running it inside the drain.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from "@compose/ui-test-junit4/v2";
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule

// What:     `CountDownLatch`, `TimeUnit`, and `AtomicBoolean` order the writer and collector threads.
// Why:      The test orders the background write with the drain using latches, not host load.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CountDownLatch, AtomicBoolean } from "java.util.concurrent";
// ```
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean

// What:     `CoroutineScope`, `Dispatchers`, `launch`, and `collect` run the state collector.
// Why:      An unconfined collector runs inline on the thread that changes Recomposer.currentState.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CoroutineScope, Dispatchers, launch } from "kotlinx-coroutines";
// ```
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.collect
import kotlinx.coroutines.launch

// What:     `JUnit` assertions and annotations register the case and its checks.
// Why:      The case is a normal JUnit test in the module's test suite.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test, expect } from "vitest";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * Reproduces the null scope of Compose 1.13.1 CompositionImpl.addPendingInvalidationsLocked with latches.
 *
 * A background writer writes a Compose state that two reader scopes observe. Latches make an unconfined
 * collector run inside Recomposer.invalidate while the first composition's applyChanges drain still iterates
 * the outer observed scope set. The collector advances the global snapshot there. Under the v1 rule the
 * Recomposer runs on UnconfinedTestDispatcher, so its loop resumes inline inside the drain and nested
 * invalidation removal clears a slot the outer iteration still reads. Under the v2 rule the resumption
 * is queued, so the drain finishes before the loop runs.
 */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class ComposeNestedDrainReproTest {
    /** Compose test rule that hosts the content in an empty activity under UnconfinedTestDispatcher. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** First state changed in the first effect and read by both reader scopes. */
    private val outer = mutableStateOf(0)

    /** Second state changed in the second effect, so the first drain receives two pending sets. */
    private val outer2 = mutableStateOf(0)

    /** Trigger state written from the background thread and read by both reader scopes. */
    private val trigger = mutableStateOf(0)

    /** Released by the collector once the outer drain's invalidation has raised Recomposer.PendingWork. */
    private val writerGo = CountDownLatch(1)

    /** Counted down by the background writer after it writes [trigger]. */
    private val written = CountDownLatch(1)

    /** Whether the first outer state write has been made. */
    private val outerWritten = AtomicBoolean(false)

    /** Whether the second outer state write has been made. */
    private val outer2Written = AtomicBoolean(false)

    /** Whether the collector is armed for a Recomposer state transition. */
    private val armed = AtomicBoolean(false)

    /** Whether the collector has already consumed its one pending-work transition. */
    private val triggered = AtomicBoolean(false)

    /** Scope holding the unconfined collector that observes the test Recomposer. */
    private val collectorScope = CoroutineScope(Dispatchers.Unconfined + SupervisorJob())

    /** Test Recomposer read from the compose test rule's environment. */
    private lateinit var recomposer: Recomposer

    /** Two reader scopes observe both states; a background writer and the collector are latch-ordered. */
    @Test(timeout = 30_000L)
    fun aBackgroundWriteDuringTheFirstApplyChangesDrainDoesNotReadANullScope() {
        /** Writer thread that writes [trigger] after the collector releases it. */
        val writer = Thread({
            try {
                if (writerGo.await(10, TimeUnit.SECONDS)) {
                    // What:     Write the observed state from this background thread.
                    // Why:      The crash needs a snapshot change applied during the outer drain.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // trigger.value = 1;
                    // ```
                    trigger.value = 1
                    written.countDown()
                }
            } catch (interrupted: InterruptedException) {
                Thread.currentThread().interrupt()
            }
        }, "repro-writer")
        writer.isDaemon = true
        writer.start()
        try {
            // What:     Read the test Recomposer from the compose test rule's environment.
            // Why:      The environment holds the Recomposer whose currentState reports pending work.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // recomposer = testRule.recomposer;
            // ```
            recomposer = recomposerOfRule(composeTestRule)
            composeTestRule.setContent {
                // What:     Change the outer state and advertise it after the composition read it.
                // Why:      Its pending change becomes the value the first applyChanges drain processes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // useEffect(() => { outer.value = 1; Snapshot.sendApplyNotifications(); }, []);
                // ```
                SideEffect {
                    if (outerWritten.compareAndSet(false, true)) {
                        outer.value = 1
                        Snapshot.sendApplyNotifications()
                    }
                }
                // What:     Change a second state and advertise it before the drain runs.
                // Why:      A second pending set makes drainPendingModificationsLocked walk its array form.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // useEffect(() => { outer2.value = 1; Snapshot.sendApplyNotifications(); }, []);
                // ```
                SideEffect {
                    if (outer2Written.compareAndSet(false, true)) {
                        outer2.value = 1
                        Snapshot.sendApplyNotifications()
                    }
                }
                // What:     Start the collector after the first composition applies its effects.
                // Why:      The collector must observe the pending-work transition raised by the outer drain.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // useEffect(() => { armCollector(); }, []);
                // ```
                SideEffect {
                    if (armed.compareAndSet(false, true)) {
                        collectorScope.launch {
                            recomposer.currentState.collect { state ->
                                if (
                                    state == Recomposer.State.PendingWork &&
                                        triggered.compareAndSet(false, true)
                                ) {
                                    // What:     Release the background writer and wait for its state write.
                                    // Why:      The latches order the write before this thread advances the snapshot.
                                    //
                                    // In TS you'd write (pseudocode):
                                    // ```ts
                                    // writerGo.countDown();
                                    // await written;
                                    // ```
                                    writerGo.countDown()
                                    assertTrue("the writer ran", written.await(10, TimeUnit.SECONDS))
                                    // What:     Advance the global snapshot from inside Recomposer.invalidate.
                                    // Why:      Its apply observer resumes the Recomposer loop inline on the v1 dispatcher.
                                    //
                                    // In TS you'd write (pseudocode):
                                    // ```ts
                                    // Snapshot.sendApplyNotifications();
                                    // ```
                                    Snapshot.sendApplyNotifications()
                                }
                            }
                        }
                    }
                }
                Box {
                    FirstReader()
                    SecondReader()
                }
            }
            composeTestRule.waitForIdle()
            assertEquals(1, trigger.value)
        } finally {
            collectorScope.cancel()
            writer.join(5_000L)
        }
    }

    /** Returns the Recomposer that [rule] runs its compositions on. */
    private fun recomposerOfRule(rule: Any): Recomposer {
        // What:     Read the rule's private environment field.
        // Why:      The test environment owns the Recomposer used by the composition.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = (rule as any).environment;
        // ```
        val environmentField = rule.javaClass.getDeclaredField("environment")
        environmentField.isAccessible = true
        /** Test environment held by the rule. */
        val environment = environmentField.get(rule)
        // What:     Find the private recomposer field in the environment class or a superclass.
        // Why:      Its currentState drives the latch-ordered collector.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let type = environment.constructor;
        // while (type) { const field = type.field("recomposer"); if (field) return field.get(environment); type = type.superclass; }
        // ```
        var type: Class<*>? = environment.javaClass
        while (type != null) {
            try {
                /** Recomposition scheduler field declared on this class. */
                val recomposerField = type.getDeclaredField("recomposer")
                recomposerField.isAccessible = true
                return recomposerField.get(environment) as Recomposer
            } catch (missing: NoSuchFieldException) {
                type = type.superclass
            }
        }
        error("no recomposer field on the compose test environment")
    }

    /** First restartable reader scope reading both observed states. */
    @androidx.compose.runtime.Composable
    private fun FirstReader() {
        // What:     Read the outer state into this scope's observation set.
        // Why:      Two scopes must observe the value the first drain iterates as a scope set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outerValue = outer.value;
        // ```
        val outerValue = outer.value
        /** Second outer value read into this scope's observation set. */
        val outer2Value = outer2.value
        // What:     Read the trigger state into this scope's observation set.
        // Why:      The nested drain removes this scope from the same observation set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const triggerValue = trigger.value;
        // ```
        val triggerValue = trigger.value
        Text("first $outerValue $outer2Value $triggerValue")
    }

    /** Second restartable reader scope reading both observed states. */
    @androidx.compose.runtime.Composable
    private fun SecondReader() {
        // What:     Read the outer state into this scope's observation set.
        // Why:      The second scope makes the value use a mutable scope set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outerValue = outer.value;
        // ```
        val outerValue = outer.value
        /** Second outer value read into this scope's observation set. */
        val outer2Value = outer2.value
        // What:     Read the trigger state into this scope's observation set.
        // Why:      The nested drain removes this scope from the same observation set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const triggerValue = trigger.value;
        // ```
        val triggerValue = trigger.value
        Text("second $outerValue $outer2Value $triggerValue")
    }
}
