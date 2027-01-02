// What: Compose-runtime tests that write a plain state during composition while a scope reads it beside derived states.
// Why: Compose 1.13.1 loses a change for such a scope, and these cases show the loss and the scope that still composes.
package screensonce.runtime

// What: `androidx.compose.runtime.Composable` marks a function whose body Compose records in its group table.
// Why: a scope needs its own composable function so Compose records what that scope reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ComponentType } from 'react';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.runtime.State` is the read-only handle to a mutable or derived state.
// Why: the reader takes state handles so the parent can write the plain state while composing.
//
// In TS you'd write (pseudocode):
// ```ts
// type State<T> = { readonly value: T };
// ```
import androidx.compose.runtime.State
// What: `derivedStateOf` creates a state whose value another state computes and Compose recomputes lazily.
// Why: a derived state that stays equal while its source changes is what Compose 1.13.1 mistakes for the only reason.
//
// In TS you'd write (pseudocode):
// ```ts
// import { computed } from '@preact/signals-core';
// const derived = computed(() => source.value === 0);
// ```
import androidx.compose.runtime.derivedStateOf
// What: `mutableStateOf` creates a state a program reads and writes, and whose write notifies snapshot observers.
// Why: the parent writes the plain state while composing, and another plain state triggers that composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { signal } from '@preact/signals-core';
// const plain = signal(false);
// ```
import androidx.compose.runtime.mutableStateOf
// What: `getValue` and `setValue` are Kotlin property delegates that spell `state.value` as a plain variable.
// Why: the tests write `trigger.value = true` and read state values with Kotlin's `by` syntax.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent; TypeScript writes `state.value` directly
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
// What: `createComposeRule` runs a real Compose recomposer and waits for its frames under Robolectric.
// Why: the loss happens inside the real Recomposer and GapComposer, so the test drives those and no stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
// What: JUnit annotations mark the test methods and the compose rule field.
// Why: the module's tests run as JUnit 4 tests under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// import { describe, it, expect } from 'vitest';
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

// What: `PlainAndDerivedReader` is a composable scope that reads a plain state, a derived state that stays equal and a
// derived state that changes, and hands each composed answer to `onComposed`.
// Why: its reads are the scope Compose 1.13.1 loses a change for, and its parameters never change, so only its own
// invalidation can make it compose again.
//
// In TS you'd write (pseudocode):
// ```ts
// function PlainAndDerivedReader({ plain, unchanged, changes, onComposed }) {
//   onComposed(plain.value, changes.value);
//   return null;
// }
// ```
@Composable
private fun PlainAndDerivedReader(
    plain: State<Boolean>,
    unchanged: State<Int>,
    changes: State<String>,
    onComposed: (Boolean, String) -> Unit,
) {
    // What: `seenPlain` reads the plain state inside this scope so Compose records this scope as its reader.
    // Why: the composition-time write of that state is the first of the scope's two invalidation reasons.
    val seenPlain = plain.value
    // What: reading `unchanged` records this scope as a reader of the derived state whose value stays equal.
    // Why: a derived state read beside a plain state is the reason that overwrites the plain state's unconditional one.
    unchanged.value
    // What: `seenChanges` reads the derived state that changes in the same frame.
    // Why: the text a listener sees is this answer, and it stays old when the scope misses its change.
    val seenChanges = changes.value
    onComposed(seenPlain, seenChanges)
}

// What: `ComposePlainAndDerivedStateScopeTest` shows what Compose 1.13.1 loses for a scope reading plain and derived
// states together, and that a scope reading only the changed derived state composes.
// Why: the music player's way round the fault in `Drawing.kt` can go only once Compose stops losing the change.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class ComposePlainAndDerivedStateScopeTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
class ComposePlainAndDerivedStateScopeTest {
    // The compose rule that runs the real recomposer for each case.
    @get:Rule
    val rule = createComposeRule()

    // What: `aScopeReadingPlainAndDerivedStatesLosesItsChange` sets up a scope that reads a plain state, a derived
    // state fed by that plain state whose value stays equal, and a derived state fed by another plain state that changes.
    // Why: when this passes Compose 1.13.1 lost the change; when this fails, Compose has mended it, and the way round
    // it in `Drawing.kt` can go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('a scope reading plain and derived states loses its change', () => { ... });
    // ```
    @Test
    fun aScopeReadingPlainAndDerivedStatesLosesItsChange() {
        // What: `plain` is the plain state the scope reads and the parent writes while composing.
        // Why: the plain read is the unconditional invalidation reason the derived state overwrites.
        val plain = mutableStateOf(false)
        // What: `other` is the plain state the parent reads and the test writes to trigger that composition.
        // Why: the parent's next composition is where it writes `plain` and where the derived change is pending.
        val other = mutableStateOf(false)
        // What: `unchanged` is a derived state that reads `plain` but keeps answering zero.
        // Why: its equality means Compose drops the scope as not invalid instead of composing it.
        val unchanged = derivedStateOf {
            plain.value
            0
        }
        // What: `changes` is a derived state fed by `other`, answering a word that changes with `other`.
        // Why: this is the change the listener should see drawn, which the scope misses.
        val changes = derivedStateOf { if (other.value) "shown" else "hidden" }
        // What: `compositions` counts how many times the reading scope composed.
        // Why: a missed change leaves the count at its initial composition.
        var compositions = 0
        // What: `seenPlain` and `seenChanges` hold the value the scope last drew.
        // Why: a listener sees the drawn value, so the test checks these old answers stayed on screen.
        var seenPlain = true
        var seenChanges = ""
        // What: `onComposed` records one composition of the reading scope.
        // Why: the parent passes the same function each time, so the reader's parameters never change.
        val onComposed: (Boolean, String) -> Unit = { value, text ->
            compositions += 1
            seenPlain = value
            seenChanges = text
        }
        // What: `rule.setContent` draws the parent that writes `plain` while composing and then calls the reader.
        // Why: the parent's composition-time write is the path `recordWriteOf` takes into `insertIfMissing`.
        rule.setContent {
            if (other.value) {
                plain.value = true
            }
            PlainAndDerivedReader(plain, unchanged, changes, onComposed)
        }
        rule.waitForIdle()
        // What: the first assertion records that the initial composition drew the hidden text.
        // Why: the test needs to know the scope composed once before the change.
        assertEquals("initial composition draws the hidden text", "hidden", seenChanges)
        rule.runOnIdle { other.value = true }
        rule.waitForIdle()
        println("probe: compositions=$compositions seenPlain=$seenPlain seenChanges=$seenChanges")
        // What: `compositions` stays one while Compose 1.13.1 loses the change.
        // Why: when this fails, Compose has mended it, and the way round it in `Drawing.kt` can go.
        assertEquals(
            "when this fails, Compose has mended the lost change, and the way round it in Drawing.kt can go",
            1,
            compositions,
        )
        // What: `seenChanges` stays "hidden" while the fault is there.
        // Why: when this fails, Compose has mended the lost change, and the way round it in Drawing.kt can go.
        assertEquals(
            "when this fails, Compose has mended the lost change, and the way round it in Drawing.kt can go",
            "hidden",
            seenChanges,
        )
        // What: `seenPlain` stays false while the fault is there.
        // Why: when this fails, Compose has mended the lost change, and the way round it in Drawing.kt can go.
        assertEquals(
            "when this fails, Compose has mended the lost change, and the way round it in Drawing.kt can go",
            false,
            seenPlain,
        )
    }

    // What: `parentRecompositionAloneDoesNotComposeTheReader` is a control for the counting in the other cases.
    // Why: if a parent recomposition alone composed the reader, its count could not show a lost change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('parent recomposition alone does not compose the reader', () => { ... });
    // ```
    @Test
    fun parentRecompositionAloneDoesNotComposeTheReader() {
        val other = mutableStateOf(false)
        val plain = mutableStateOf(false)
        val unchanged = derivedStateOf {
            plain.value
            0
        }
        val changes = derivedStateOf { if (other.value) "shown" else "hidden" }
        var compositions = 0
        var seenPlain = true
        var seenChanges = ""
        val onComposed: (Boolean, String) -> Unit = { value, text ->
            compositions += 1
            seenPlain = value
            seenChanges = text
        }
        rule.setContent {
            if (other.value) {
                plain.value = true
            }
            PlainAndDerivedReader(plain, unchanged, changes, onComposed)
        }
        rule.waitForIdle()
        rule.runOnIdle { other.value = true }
        rule.waitForIdle()
        println("probe control: compositions=$compositions seenPlain=$seenPlain seenChanges=$seenChanges")
        assertEquals("control", 1, compositions)
    }

    // What: `aScopeReadingOnlyTheChangedDerivedStateComposes` reads only the derived state that changes.
    // Why: such a scope has one invalidation reason and composes again, as the music player's split scope does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // it('a scope reading only the changed derived state composes', () => { ... });
    // ```
    @Test
    fun aScopeReadingOnlyTheChangedDerivedStateComposes() {
        // What: `other` is the plain state the parent reads and the test writes to trigger composition.
        // Why: the parent recomposes on its change and writes `plain` while composing.
        val other = mutableStateOf(false)
        // What: `plain` is the plain state the parent writes while composing.
        // Why: the write must still reach the composition, though the split scope does not read `plain` itself.
        val plain = mutableStateOf(false)
        // What: `changes` is the derived state the split scope reads.
        // Why: its one reason is not overwritten by a plain read, so the scope composes again.
        val changes = derivedStateOf { if (other.value) "shown" else "hidden" }
        // What: `compositions` counts how many times the split scope composed.
        // Why: the scope must compose a second time to draw the changed text.
        var compositions = 0
        // What: `seenChanges` holds the last text the split scope drew.
        // Why: this is what a listener sees.
        var seenChanges = ""
        // What: `onComposed` records one composition of the split scope.
        // Why: the split scope's only parameter never changes, so a second call means Compose composed it.
        val onComposed: (String) -> Unit = { text ->
            compositions += 1
            seenChanges = text
        }
        // What: `rule.setContent` draws the parent writing `plain` while composing, beside a scope reading only `changes`.
        // Why: the split scope must compose again when only the changed derived state invalidates it.
        rule.setContent {
            if (other.value) {
                plain.value = true
            }
            PlainAndDerivedTextReader(changes, onComposed)
        }
        rule.waitForIdle()
        rule.runOnIdle { other.value = true }
        rule.waitForIdle()
        // What: `compositions` reaches two because the changed derived state invalidates the split scope.
        // Why: this is the way round that `Drawing.kt` uses.
        assertEquals("the split scope composes once for the change", 2, compositions)
        // What: `seenChanges` is the changed text.
        // Why: this is the text a listener reads after the change.
        assertEquals("the split scope draws the changed text", "shown", seenChanges)
    }
}

// What: `PlainAndDerivedTextReader` is a composable scope that reads only one derived state and hands its answer on.
// Why: a scope with only a derived state for its invalidation reason still composes when that state changes.
//
// In TS you'd write (pseudocode):
// ```ts
// function PlainAndDerivedTextReader({ changes, onComposed }) {
//   onComposed(changes.value);
//   return null;
// }
// ```
@Composable
private fun PlainAndDerivedTextReader(
    changes: State<String>,
    onComposed: (String) -> Unit,
) {
    // What: `seenChanges` reads the derived state inside this scope so Compose records this scope as its reader.
    // Why: the scope's change comes from this one read.
    val seenChanges = changes.value
    onComposed(seenChanges)
}
