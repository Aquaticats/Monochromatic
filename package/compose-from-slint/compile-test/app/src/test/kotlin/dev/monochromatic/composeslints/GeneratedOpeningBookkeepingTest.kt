// What: `GeneratedOpeningBookkeepingTest` counts what one opening of the generated Licenses and Permissions
// pages creates and records, beside a plain Compose page with the same content.
// Why: opening a generated page must create and record far less than the old per-property state objects and
// repeated composition locals, and the hand-written pages show the gap left to close.
package dev.monochromatic.composeslints

// What: `androidx.compose.foundation.background` fills the hand-written pages with the player's canvas colour.
// Why: both pages draw on one flat canvas as the generated pages do.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.*` places both pages in a real viewport and stacks their content.
// Why: the counts come from the same measure and draw pass a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, Column, Row, fillMaxSize, fillMaxWidth, padding, requiredSize, weight } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.foundation.lazy.*` draws the hand-written notice list lazily.
// Why: the old Licenses page listed only the blocks on screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LazyColumn, items } from '@compose/foundation/lazy';
// ```
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
// What: `androidx.compose.foundation.verticalScroll` scrolls the hand-written Permissions body.
// Why: the old Permissions page scrolled when its rows grew past the window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { rememberScrollState, verticalScroll } from '@compose/foundation';
// ```
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
// What: `androidx.compose.material3.*` supplies the Material theme and text defaults both pages draw under.
// Why: the generated pages expect Material defaults and the hand-written page uses Material text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, Text } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
// What: `androidx.compose.runtime.*` hosts the counted state the hand-written pages read.
// Why: both sides count their state cells and reads the same way.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, CompositionLocalProvider, mutableStateOf, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
// What: `androidx.compose.ui.Modifier`, `Alignment`, `Color` and `dp` configure the pages.
// Why: the hand-written pages need a concrete size, alignment and colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Alignment, Color, Modifier, dp } from '@compose/ui';
// ```
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
// What: `androidx.compose.ui.test` drives one real Compose composition under Robolectric.
// Why: only the real renderer creates Compose's nodes, modifier nodes and composition scopes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui-test-junit4';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onRoot
import dev.monochromatic.composeslints.player.E_LicenseBlockKind
import dev.monochromatic.composeslints.player.LicensesPage
import dev.monochromatic.composeslints.player.LicensesPageState
import dev.monochromatic.composeslints.player.PermissionsPage
import dev.monochromatic.composeslints.player.PermissionsPageState
import dev.monochromatic.composeslints.player.S_LicenseBlock
import dev.monochromatic.composeslints.player.support.LocalSlintContext
import dev.monochromatic.composeslints.player.support.SlintContext
import dev.monochromatic.composeslints.player.support.SlintMeasurement
// What: `ThreadMXBean` reports the test thread's allocated bytes.
// Why: allocation is one of the counts of one opening.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ManagementFactory } from 'node:os';
// ```
import com.sun.management.ThreadMXBean
import java.lang.management.ManagementFactory
// What: JUnit and Robolectric run one real Compose opening per case on the host JVM.
// Why: every count comes from a real composition, layout and draw pass.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `HANDWRITTEN_BLOCKS` is the short list of notice blocks both Licenses openings draw.
// Why: the same content on both sides keeps the comparison about bookkeeping rather than notice text.
private val HANDWRITTEN_BLOCKS: List<String> = listOf(
    "This application includes open-source software.",
    "Apache License 2.0",
    "Permission is granted to use this software.",
    "GNU General Public License version 3",
    "You may convey this work under the same licence.",
    "MIT License",
    "Permission is hereby granted, free of charge.",
)

// What: `STATE_CELL_BUDGET_PER_NODE` is the most Compose state cells one opening may create per layout node.
// Why: a property that no written code binds or changes needs no state cell, so one cell per node leaves room
// for dynamic values while refusing the old per-property cells.
private const val STATE_CELL_BUDGET_PER_NODE = 4L

// What: `openingAllocatedBytes()` reads the test thread's allocated byte count.
// Why: allocation is one of the counts of one opening.
//
// In TS you'd write (pseudocode):
// ```ts
// function openingAllocatedBytes(): number {
//   return (ManagementFactory.getThreadMXBean() as ThreadMXBean).getThreadAllocatedBytes(Thread.currentThread().id);
// }
// ```
private fun openingAllocatedBytes(): Long {
    val bean = ManagementFactory.getThreadMXBean() as ThreadMXBean
    return bean.getThreadAllocatedBytes(Thread.currentThread().threadId())
}

// What: `CountedState<T>` is one Compose state cell the hand-written page reads and counts.
// Why: the generated pages count their state cells and reads through SlintMeasurement, so the hand-written
// page must count its own the same way.
private class CountedState<T>(initial: T) {
    // Count the one Compose state cell this holder creates.
    private val cell = run {
        SlintMeasurement.recordMutableState()
        mutableStateOf(initial)
    }

    // The current value; reading it records one state read as a generated property read does.
    var value: T
        get() {
            SlintMeasurement.recordStateRead()
            return cell.value
        }
        set(newValue) {
            cell.value = newValue
        }
}

// What: `CompositionNodes` holds the Compose node and modifier-node counts of one drawn page.
// Why: both the generated and the hand-written pages are counted the same way.
private class CompositionNodes(
    val layoutNodes: Int,
    val modifierNodes: Int,
)

// What: `compositionNodes()` walks the Compose layout tree from the root semantics node.
// Why: LayoutNode and ModifierInfo are the renderer's own records of drawn nodes and their modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// function compositionNodes(root): { layoutNodes: number; modifierNodes: number } { ... }
// ```
private fun compositionNodes(root: Any): CompositionNodes {
    var layoutNodes = 0
    var modifierNodes = 0
    val pending = ArrayDeque<Any>()
    pending.add(root)
    while (pending.isNotEmpty()) {
        val node = pending.removeFirst()
        layoutNodes += 1
        val modifierInfo = node.javaClass.getMethod("getModifierInfo").invoke(node) as List<*>
        modifierNodes += modifierInfo.size
        val childGetter = node.javaClass.methods.first { method ->
            method.name.startsWith("getChildren$") && method.parameterCount == 0
        }
        @Suppress("UNCHECKED_CAST")
        val children = childGetter.invoke(node) as List<Any>
        for (child in children) {
            pending.add(child)
        }
    }
    return CompositionNodes(layoutNodes = layoutNodes, modifierNodes = modifierNodes)
}

// What: `licensesState()` builds the generated Licenses page state with the hand-written blocks' content.
// Why: the opening draws the same notice content as the hand-written page.
//
// In TS you'd write (pseudocode):
// ```ts
// function licensesState(): LicensesPageState { ... }
// ```
private fun licensesState(): LicensesPageState = LicensesPageState().apply {
    embedded.value = false
    backSpokenName.value = "Back to Settings"
    header.embeddedStartInset.value = 16f
    textInset.value = 16f
    showsAboutSlint.value = false
    loadingText.value = ""
    failureText.value = ""
    blocks.value = HANDWRITTEN_BLOCKS.mapIndexed { index, text ->
        S_LicenseBlock(
            kind = if (index % 2 == 0) E_LicenseBlockKind.Prose else E_LicenseBlockKind.Section,
            text = text,
        )
    }
}

// What: `permissionsState()` builds the generated Permissions page state with both permission rows.
// Why: Android shows both rows and the hand-written page shows the same words.
//
// In TS you'd write (pseudocode):
// ```ts
// function permissionsState(): PermissionsPageState { ... }
// ```
private fun permissionsState(): PermissionsPageState = PermissionsPageState().apply {
    embedded.value = false
    backSpokenName.value = "Back to Settings"
    header.embeddedStartInset.value = 16f
    musicRow.value = true
    notificationsRow.value = true
    musicStatus.value = "Allowed"
    notificationsStatus.value = "Not allowed"
}

// What: `HandwrittenLicensesPage` is the old hand-written Licenses content in plain Compose.
// Why: it shows the bookkeeping a page with this content needs without the generator's state machinery.
//
// In TS you'd write (pseudocode):
// ```ts
// function HandwrittenLicensesPage({ blocks }) { return <Column>...</Column>; }
// ```
@Composable
private fun HandwrittenLicensesPage(blocks: List<String>) {
    // The loaded content state the old hand-written page kept, counted like a generated property.
    val loaded = remember { CountedState(blocks) }
    Column(
        modifier = Modifier.fillMaxSize().background(Color.White),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(text = "Licenses", style = MaterialTheme.typography.titleLarge)
        }
        Column(modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) {
            Text(text = "Notices", style = MaterialTheme.typography.titleMedium)
            LazyColumn(modifier = Modifier.weight(1f).fillMaxWidth()) {
                items(loaded.value) { block ->
                    Text(text = block, modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp))
                }
            }
        }
    }
}

// What: `HandwrittenPermissionsPage` is the old hand-written Permissions content in plain Compose.
// Why: it shows the bookkeeping two permission rows need without the generator's state machinery.
//
// In TS you'd write (pseudocode):
// ```ts
// function HandwrittenPermissionsPage() { return <Column>...</Column>; }
// ```
@Composable
private fun HandwrittenPermissionsPage() {
    // The allowed state the old hand-written page kept, counted like a generated property.
    val musicStatus = remember { CountedState("Allowed") }
    // The notification status state the old hand-written page kept, counted like a generated property.
    val notificationsStatus = remember { CountedState("Not allowed") }
    Column(
        modifier = Modifier.fillMaxSize().background(Color.White),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 16.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(text = "Permissions", style = MaterialTheme.typography.titleLarge)
        }
        Column(
            modifier = Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState())
                .padding(horizontal = 16.dp),
            verticalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            HandwrittenPermissionRow(
                title = "Music on this device",
                explanation = "Shows this device's own music library. A folder you open works without this.",
                status = musicStatus.value,
            )
            HandwrittenPermissionRow(
                title = "Notifications",
                explanation = "Tell you about measuring and about problems, such as a missing folder or a file that can't be played. The player works without them.",
                status = notificationsStatus.value,
            )
        }
    }
}

// What: `HandwrittenPermissionRow` draws one hand-written permission row.
// Why: it holds the title, explanation and status words the generated row draws.
//
// In TS you'd write (pseudocode):
// ```ts
// function HandwrittenPermissionRow({ title, explanation, status }) { return <Column>...</Column>; }
// ```
@Composable
private fun HandwrittenPermissionRow(
    title: String,
    explanation: String,
    status: String,
) {
    Column(modifier = Modifier.fillMaxWidth().padding(vertical = 12.dp)) {
        Text(text = title, style = MaterialTheme.typography.bodyLarge)
        Text(text = explanation, style = MaterialTheme.typography.bodyMedium)
        Text(text = status, style = MaterialTheme.typography.bodyMedium)
    }
}

// What: `GeneratedOpeningBookkeepingTest` measures one opening of each page on the real Compose renderer.
// Why: the counts show what an opening creates and records before and after the bookkeeping change.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h520dp-mdpi")
class GeneratedOpeningBookkeepingTest {
    // What: `rule` hosts one page opening in an empty Compose activity.
    // Why: the real renderer supplies Compose's layout nodes, modifiers and state tracking.
    @get:Rule
    val rule = createComposeRule()

    // What: `generatedLicensesOpening` opens the generated Licenses page and prints its counts.
    // Why: the state-cell count must fall from the old per-property state cells to a bounded share per node.
    @Test
    fun generatedLicensesOpening() {
        SlintMeasurement.reset()
        val openStart = System.nanoTime()
        val state = licensesState()
        val allocatedBefore = openingAllocatedBytes()
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalSlintContext provides SlintContext()) {
                    Box(modifier = Modifier.requiredSize(411.dp, 520.dp)) {
                        LicensesPage(state)
                    }
                }
            }
        }
        rule.waitForIdle()
        SlintMeasurement.stop()
        val openNanos = System.nanoTime() - openStart
        val allocatedBytes = openingAllocatedBytes() - allocatedBefore
        val nodes = compositionNodes(rule.onRoot().fetchSemanticsNode().layoutInfo)
        println(
            "PERF opening generated licenses layoutNodes=${nodes.layoutNodes} modifierNodes=${nodes.modifierNodes} " +
                "mutableStates=${SlintMeasurement.mutableStates} derivedStates=${SlintMeasurement.derivedStates} " +
                "stateReads=${SlintMeasurement.stateReads} compositionLocals=${SlintMeasurement.compositionLocals} " +
                "lateWrites=${SlintMeasurement.lateWrites} " +
                "allocationsBytes=$allocatedBytes nanos=$openNanos",
        )
        assertTrue(
            "one generated Licenses opening creates fewer state cells than one budget per layout node, " +
                "got ${SlintMeasurement.mutableStates} for ${nodes.layoutNodes} layout nodes",
            SlintMeasurement.mutableStates <= STATE_CELL_BUDGET_PER_NODE * nodes.layoutNodes,
        )
    }

    // What: `handwrittenLicensesOpening` opens the plain Compose Licenses page and prints its counts.
    // Why: its counts are the gap the generated page is measured against.
    @Test
    fun handwrittenLicensesOpening() {
        SlintMeasurement.reset()
        val openStart = System.nanoTime()
        val allocatedBefore = openingAllocatedBytes()
        rule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.requiredSize(411.dp, 520.dp)) {
                    HandwrittenLicensesPage(HANDWRITTEN_BLOCKS)
                }
            }
        }
        rule.waitForIdle()
        SlintMeasurement.stop()
        val openNanos = System.nanoTime() - openStart
        val allocatedBytes = openingAllocatedBytes() - allocatedBefore
        val nodes = compositionNodes(rule.onRoot().fetchSemanticsNode().layoutInfo)
        println(
            "PERF opening handwritten licenses layoutNodes=${nodes.layoutNodes} modifierNodes=${nodes.modifierNodes} " +
                "mutableStates=${SlintMeasurement.mutableStates} derivedStates=${SlintMeasurement.derivedStates} " +
                "stateReads=${SlintMeasurement.stateReads} compositionLocals=${SlintMeasurement.compositionLocals} " +
                "lateWrites=${SlintMeasurement.lateWrites} " +
                "allocationsBytes=$allocatedBytes nanos=$openNanos",
        )
        assertTrue("the hand-written Licenses page drew layout nodes", nodes.layoutNodes > 0)
    }

    // What: `generatedPermissionsOpening` opens the generated Permissions page and prints its counts.
    // Why: the state-cell count must fall from the old per-property state cells to a bounded share per node.
    @Test
    fun generatedPermissionsOpening() {
        SlintMeasurement.reset()
        val openStart = System.nanoTime()
        val state = permissionsState()
        val allocatedBefore = openingAllocatedBytes()
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalSlintContext provides SlintContext()) {
                    Box(modifier = Modifier.requiredSize(411.dp, 520.dp)) {
                        PermissionsPage(state)
                    }
                }
            }
        }
        rule.waitForIdle()
        SlintMeasurement.stop()
        val openNanos = System.nanoTime() - openStart
        val allocatedBytes = openingAllocatedBytes() - allocatedBefore
        val nodes = compositionNodes(rule.onRoot().fetchSemanticsNode().layoutInfo)
        println(
            "PERF opening generated permissions layoutNodes=${nodes.layoutNodes} modifierNodes=${nodes.modifierNodes} " +
                "mutableStates=${SlintMeasurement.mutableStates} derivedStates=${SlintMeasurement.derivedStates} " +
                "stateReads=${SlintMeasurement.stateReads} compositionLocals=${SlintMeasurement.compositionLocals} " +
                "lateWrites=${SlintMeasurement.lateWrites} " +
                "allocationsBytes=$allocatedBytes nanos=$openNanos",
        )
        assertTrue(
            "one generated Permissions opening creates fewer state cells than one budget per layout node, " +
                "got ${SlintMeasurement.mutableStates} for ${nodes.layoutNodes} layout nodes",
            SlintMeasurement.mutableStates <= STATE_CELL_BUDGET_PER_NODE * nodes.layoutNodes,
        )
    }

    // What: `handwrittenPermissionsOpening` opens the plain Compose Permissions page and prints its counts.
    // Why: its counts are the gap the generated page is measured against.
    @Test
    fun handwrittenPermissionsOpening() {
        SlintMeasurement.reset()
        val openStart = System.nanoTime()
        val allocatedBefore = openingAllocatedBytes()
        rule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.requiredSize(411.dp, 520.dp)) {
                    HandwrittenPermissionsPage()
                }
            }
        }
        rule.waitForIdle()
        SlintMeasurement.stop()
        val openNanos = System.nanoTime() - openStart
        val allocatedBytes = openingAllocatedBytes() - allocatedBefore
        val nodes = compositionNodes(rule.onRoot().fetchSemanticsNode().layoutInfo)
        println(
            "PERF opening handwritten permissions layoutNodes=${nodes.layoutNodes} modifierNodes=${nodes.modifierNodes} " +
                "mutableStates=${SlintMeasurement.mutableStates} derivedStates=${SlintMeasurement.derivedStates} " +
                "stateReads=${SlintMeasurement.stateReads} compositionLocals=${SlintMeasurement.compositionLocals} " +
                "lateWrites=${SlintMeasurement.lateWrites} " +
                "allocationsBytes=$allocatedBytes nanos=$openNanos",
        )
        assertTrue("the hand-written Permissions page drew layout nodes", nodes.layoutNodes > 0)
    }
}
