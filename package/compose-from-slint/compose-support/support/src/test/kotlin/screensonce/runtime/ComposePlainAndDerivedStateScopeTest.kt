// What: Compose-runtime tests that write plain states during composition while a scope reads them beside derived states.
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
// What: `androidx.compose.runtime.Stable` tells Compose a class holds state whose changes notify it, so compositions
// compare it by equality instead of treating it as unstable.
// Why: the reading scope's one parameter is a stable holder, so its group is skipped when only its parent composes.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent; React uses Object.is on prop identity
// ```
import androidx.compose.runtime.Stable
// What: `androidx.compose.runtime.State` is the read-only handle to a mutable or derived state.
// Why: the holder carries state handles so the reader's one parameter never changes between compositions.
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
// What: `createComposeRule` runs a real Compose recomposer and waits for its frames under Robolectric.
// Why: the loss happens inside the real Recomposer and GapComposer, so the test drives those and no stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
// What: JUnit annotations mark the test methods, assertions and the compose rule field.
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

// What: `PlainAndDerivedAnswers` is a stable holder of the states one reading scope reads and the answers that scope
// composed.
// Why: a single stable parameter keeps the reader's group skipped when its parent recomposes, so a second count can
// only come from the reader's own invalidation.
//
// In TS you'd write (pseudocode):
// ```ts
// class PlainAndDerivedAnswers {
//   compositions = 0;
//   seenPlain = true;
//   seenChanges = '';
// }
// ```
@Stable
private class PlainAndDerivedAnswers(
    // The plain state the scope reads and the parent writes while composing.
    val plain: State<Boolean>,
    // The derived state fed by the plain state whose value stays zero.
    val unchanged: State<Int>,
    // The derived state that changes in the same frame.
    val changes: State<String>,
) {
    // How many times the reading scope composed.
    var compositions = 0

    // The plain state's value the scope last drew.
    var seenPlain = true

    // The changed derived state's text the scope last drew.
    var seenChanges = ""

    // What: `record` stores one composition of the reading scope.
    // Why: the tests compare these answers with what a listener should have seen drawn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record(plainValue: boolean, changesText: string): void { this.compositions += 1; }
    // ```
    fun record(plainValue: Boolean, changesText: String) {
        compositions += 1
        seenPlain = plainValue
        seenChanges = changesText
    }
}

// What: `DerivedOnlyAnswers` is a stable holder of the one derived state a split scope reads and its last answer.
// Why: the split scope's parameter never changes, so its count shows only its own invalidation.
//
// In TS you'd write (pseudocode):
// ```ts
// class DerivedOnlyAnswers { compositions = 0; seenChanges = ''; }
// ```
@Stable
private class DerivedOnlyAnswers(
    // The derived state that changes in the same frame.
    val changes: State<String>,
) {
    // How many times the split scope composed.
    var compositions = 0

    // The changed derived state's text the split scope last drew.
    var seenChanges = ""

    // What: `record` stores one composition of the split scope.
    // Why: the test checks that the split scope drew the changed text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record(changesText: string): void { this.compositions += 1; }
    // ```
    fun record(changesText: String) {
        compositions += 1
        seenChanges = changesText
    }
}

// What: `PlainAndDerivedReader` is a composable scope that reads a plain state, a derived state that stays equal and a
// derived state that changes.
// Why: its reads are the scope Compose 1.13.1 loses a change for.
//
// In TS you'd write (pseudocode):
// ```ts
// function PlainAndDerivedReader({ answers }) {
//   answers.record(answers.plain.value, answers.changes.value);
//   return null;
// }
// ```
@Composable
private fun PlainAndDerivedReader(answers: PlainAndDerivedAnswers) {
    // What: `seenPlain` reads the plain state inside this scope so Compose records this scope as its reader.
    // Why: the composition-time write of that state is the first of the scope's two invalidation reasons.
    val seenPlain = answers.plain.value
    // What: reading `unchanged` records this scope as a reader of the derived state whose value stays equal.
    // Why: a derived state read beside a plain state is the reason that overwrites the plain state's unconditional one.
    answers.unchanged.value
    // What: `seenChanges` reads the derived state that changes in the same frame.
    // Why: the text a listener sees is this answer, and it stays old when the scope misses its change.
    val seenChanges = answers.changes.value
    answers.record(seenPlain, seenChanges)
}

// What: `DerivedOnlyReader` is a composable scope that reads only the derived state that changes.
// Why: a scope with only a derived state for its invalidation reason still composes when that state changes.
//
// In TS you'd write (pseudocode):
// ```ts
// function DerivedOnlyReader({ answers }) {
//   answers.record(answers.changes.value);
//   return null;
// }
// ```
@Composable
private fun DerivedOnlyReader(answers: DerivedOnlyAnswers) {
    // What: `seenChanges` reads the derived state inside this scope so Compose records this scope as its reader.
    // Why: the scope's change comes from this one read.
    val seenChanges = answers.changes.value
    answers.record(seenChanges)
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
    // state fed by that plain state whose value stays equal, and a derived state fed by another plain state that
    // changes.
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
        // What: `other` is the plain state the parent writes during the same composition and the changing derived state
        // reads.
        // Why: writing it first records the changing derived state as the scope's invalidation reason before the plain
        // write replaces that reason.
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
        // What: `trigger` is the plain state the parent reads and the test writes to make the parent compose.
        // Why: the scope does not read it, so the scope is not already invalidated when the parent's composition writes.
        val trigger = mutableStateOf(false)
        // What: `answers` holds the states and the answers the reading scope composed.
        // Why: its one stable parameter never changes, so a second composition can only come from invalidation.
        val answers = PlainAndDerivedAnswers(plain, unchanged, changes)
        // What: `rule.setContent` draws the parent that writes `other` then `plain` while composing, and calls the
        // reader.
        // Why: the parent's composition-time writes are the path `recordWriteOf` takes into `insertIfMissing`.
        rule.setContent {
            if (trigger.value) {
                other.value = true
                plain.value = true
            }
            PlainAndDerivedReader(answers)
        }
        rule.waitForIdle()
        // What: this assertion records that the initial composition drew the hidden text.
        // Why: the test needs to know the scope composed once before the change.
        assertEquals("initial composition draws the hidden text", "hidden", answers.seenChanges)
        rule.runOnIdle { trigger.value = true }
        rule.waitForIdle()
        println("probe two writes: after first wait compositions=${answers.compositions} seenPlain=${answers.seenPlain} seenChanges=${answers.seenChanges}")
        rule.waitForIdle()
        println("probe two writes: after second wait compositions=${answers.compositions} seenPlain=${answers.seenPlain} seenChanges=${answers.seenChanges}")
        // What: `compositions` stays one while Compose 1.13.1 loses the change.
        // Why: when this fails, Compose has mended it, and the way round it in `Drawing.kt` can go.
        assertEquals(
            "when this fails, Compose has mended the lost change, and the way round it in Drawing.kt can go",
            1,
            answers.compositions,
        )
        // What: `seenChanges` stays "hidden" while the fault is there.
        // Why: when this fails, Compose has mended the lost change, and the way round it in Drawing.kt can go.
        assertEquals(
            "when this fails, Compose has mended the lost change, and the way round it in Drawing.kt can go",
            "hidden",
            answers.seenChanges,
        )
        // What: `seenPlain` stays false while the fault is there.
        // Why: when this fails, Compose has mended the lost change, and the way round it in Drawing.kt can go.
        assertEquals(
            "when this fails, Compose has mended the lost change, and the way round it in Drawing.kt can go",
            false,
            answers.seenPlain,
        )
    }

    @Test
    fun probeDerivedOnlyUnchangedStaysSkipped() {
        val plain = mutableStateOf(false)
        val unchanged = derivedStateOf {
            plain.value
            "hidden"
        }
        val trigger = mutableStateOf(false)
        val answers = DerivedOnlyAnswers(unchanged)
        rule.setContent {
            if (trigger.value) {
                plain.value = true
            }
            DerivedOnlyReader(answers)
        }
        rule.waitForIdle()
        rule.runOnIdle { trigger.value = true }
        rule.waitForIdle()
        println("probe derived-only-unchanged: compositions=${answers.compositions} seen=${answers.seenChanges}")
        assertEquals("probe derived-only-unchanged", 1, answers.compositions)
    }

    @Test
    fun probeSiblingWriter() {
        val plain = mutableStateOf(false)
        val other = mutableStateOf(false)
        val unchanged = derivedStateOf {
            plain.value
            0
        }
        val changes = derivedStateOf { if (other.value) "shown" else "hidden" }
        val trigger = mutableStateOf(false)
        val answers = PlainAndDerivedAnswers(plain, unchanged, changes)
        rule.setContent {
            ProbeWriter(trigger, other, plain)
            PlainAndDerivedReader(answers)
        }
        rule.waitForIdle()
        rule.runOnIdle { trigger.value = true }
        rule.waitForIdle()
        println("probe sibling writer: compositions=${answers.compositions} seenPlain=${answers.seenPlain} seenChanges=${answers.seenChanges}")
        assertEquals("probe sibling writer", 1, answers.compositions)
    }

    @Test
    fun probePlainWriteWithConstantChanges() {
        val plain = mutableStateOf(false)
        val unchanged = derivedStateOf {
            plain.value
            0
        }
        val changes = derivedStateOf { "hidden" }
        val trigger = mutableStateOf(false)
        val answers = PlainAndDerivedAnswers(plain, unchanged, changes)
        rule.setContent {
            if (trigger.value) {
                plain.value = true
            }
            PlainAndDerivedReader(answers)
        }
        rule.waitForIdle()
        rule.runOnIdle { trigger.value = true }
        rule.waitForIdle()
        println("probe constant: after first wait compositions=${answers.compositions} seenPlain=${answers.seenPlain} seenChanges=${answers.seenChanges}")
        rule.waitForIdle()
        println("probe constant: after second wait compositions=${answers.compositions} seenPlain=${answers.seenPlain} seenChanges=${answers.seenChanges}")
        assertEquals("probe constant", 1, answers.compositions)
    }

    @Composable
private fun ProbeWriter(
    trigger: androidx.compose.runtime.MutableState<Boolean>,
    other: androidx.compose.runtime.MutableState<Boolean>,
    plain: androidx.compose.runtime.MutableState<Boolean>,
) {
    if (trigger.value) {
        other.value = true
        plain.value = true
    }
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
        // What: `plain` is the plain state the parent writes while composing.
        // Why: the write must still reach the composition, though the split scope does not read `plain` itself.
        val plain = mutableStateOf(false)
        // What: `other` is the plain state the parent writes during the same composition and the changing derived state
        // reads.
        // Why: the split scope's one read is the derived state fed by it, which invalidates the scope.
        val other = mutableStateOf(false)
        // What: `changes` is the derived state the split scope reads.
        // Why: its one reason is not overwritten by a plain read, so the scope composes again.
        val changes = derivedStateOf { if (other.value) "shown" else "hidden" }
        // What: `trigger` is the plain state the parent reads and the test writes to make the parent compose.
        // Why: the split scope does not read it, so its own change is what composes it.
        val trigger = mutableStateOf(false)
        // What: `answers` holds the derived state and the answers the split scope composed.
        // Why: its one stable parameter never changes, so a second composition can only come from invalidation.
        val answers = DerivedOnlyAnswers(changes)
        // What: `rule.setContent` draws the parent writing `other` and `plain` while composing, beside a scope reading
        // only `changes`.
        // Why: the split scope must compose again when only the changed derived state invalidates it.
        rule.setContent {
            if (trigger.value) {
                other.value = true
                plain.value = true
            }
            DerivedOnlyReader(answers)
        }
        rule.waitForIdle()
        rule.runOnIdle { trigger.value = true }
        rule.waitForIdle()
        // What: `compositions` reaches two because the changed derived state invalidates the split scope.
        // Why: this is the way round that `Drawing.kt` uses.
        assertEquals("the split scope composes once for the change", 2, answers.compositions)
        // What: `seenChanges` is the changed text.
        // Why: this is the text a listener reads after the change.
        assertEquals("the split scope draws the changed text", "shown", answers.seenChanges)
    }
}
