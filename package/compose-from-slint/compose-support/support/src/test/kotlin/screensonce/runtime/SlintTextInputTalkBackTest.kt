// What: checks what TalkBack receives for a SlintTextInput: one editable field with its label once.
// Why: the field is a real Android EditText node only through Compose's semantics, and a field whose
// label is said twice or that reads as a plain text fails a screen-reader user.
package screensonce.runtime

// What: `android.view.View` and `android.view.accessibility.AccessibilityNodeInfo` are Android's accessibility API.
// Why: the test walks the same accessibility tree TalkBack reads, not just Compose's semantics tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { View } from 'android/view';
// import type { AccessibilityNodeInfo } from 'android/accessibility';
// ```
import android.view.View
import android.view.accessibility.AccessibilityNodeInfo
// What: `android.view.accessibility.AccessibilityNodeProvider` exposes the virtual nodes Compose creates.
// Why: TalkBack walks virtual child ids through this provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { AccessibilityNodeProvider } from 'android/accessibility';
// ```
import android.view.accessibility.AccessibilityNodeProvider
// What: `androidx.compose.foundation.layout.Box` and `requiredSize` hold the field at a known size.
// Why: the field must be drawn in a real Compose activity to build Android's accessibility tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` supplies the app's Material defaults.
// Why: the field reads Material 3 colors.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.Modifier` attaches size and test tags.
// Why: the test finds the field and the root view.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.platform.ViewRootForTest` exposes the host view under the Compose test rule.
// Why: Android's accessibility node provider is read from that view.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ViewRootForTest } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.ViewRootForTest
// What: `androidx.compose.ui.platform.testTag` names the field for the test.
// Why: the test focuses and types into the field by tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test` creates the Compose rule, finds the root and types text.
// Why: the accessibility tree is built by the real renderer after real input.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag, onRoot, performTextInput } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
// What: `androidx.compose.ui.unit.dp` sizes the field.
// Why: logical pixels match mdpi dp in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: JUnit annotations run the test under Robolectric with native graphics.
// Why: the test walks Android's accessibility nodes from the drawn Compose view.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `TalkBackFieldNode` holds one accessibility node and its virtual id.
// Why: a test reads the node's text, description and editable flag.
//
// In TS you'd write (pseudocode):
// ```ts
// type TalkBackFieldNode = { id: number; info: AccessibilityNodeInfo };
// ```
private data class TalkBackFieldNode(
    val id: Int,
    val info: AccessibilityNodeInfo,
)

// What: `talkBackFieldNodes(view)` walks every accessibility node Android gives TalkBack.
// Why: checking Compose semantics alone would not show the EditText class and spoken name TalkBack gets.
//
// In TS you'd write (pseudocode):
// ```ts
// function talkBackFieldNodes(view: View): TalkBackFieldNode[] { ... }
// ```
private fun talkBackFieldNodes(view: View): List<TalkBackFieldNode> {
    val provider: AccessibilityNodeProvider = view.accessibilityNodeProvider ?: error("no accessibility node provider")
    val found: MutableList<TalkBackFieldNode> = mutableListOf()
    val seen: MutableSet<Int> = mutableSetOf()
    val pending: ArrayDeque<Int> = ArrayDeque(listOf(-1))
    while (pending.isNotEmpty()) {
        val id: Int = pending.removeLast()
        if (!seen.add(id)) continue
        val info: AccessibilityNodeInfo = provider.createAccessibilityNodeInfo(id) ?: continue
        found += TalkBackFieldNode(id, info)
        for (index in 0 until info.childCount) {
            val packed: Long = info.javaClass
                .getMethod("getChildId", Integer.TYPE)
                .invoke(info, index) as Long
            pending.addLast((packed ushr (Long.SIZE_BITS - Int.SIZE_BITS)).toInt())
        }
    }
    return found
}

// What:  counts how many times the label appears in TalkBack's text and descriptions.
// Why: a field whose label is read twice burdens a screen-reader user.
//
// In TS you'd write (pseudocode):
// What: `labelOccurrences(nodes, label)` counts how many times the label appears in TalkBack's text and descriptions.
// Why: a field whose label is read twice burdens a screen-reader user.
//
// In TS you'd write (pseudocode):
// ```ts
// function labelOccurrences(nodes, label) { return nodes.flatMap(n => [n.info.text, n.info.contentDescription]).filter(Boolean).reduce((n, t) => n + t.split(label).length - 1, 0); }
// ```
private fun labelOccurrences(
    nodes: List<TalkBackFieldNode>,
    label: String,
): Int = nodes.sumOf { node ->
    listOfNotNull(
        node.info.text?.toString(),
        node.info.contentDescription?.toString(),
    ).sumOf { text -> text.split(label).size - 1 }
}

// What: `childIds(node)` lists the virtual child ids Android keeps for one accessibility node.
// Why: TalkBack reads the label attached under the editable node, not on a sibling.
//
// In TS you'd write (pseudocode):
// ```ts
// function childIds(node) { return Array.from({length: node.info.childCount}, (_, i) => (node.info.getChildId(i) >>> 32)); }
// ```
private fun childIds(node: TalkBackFieldNode): List<Int> =
    (0 until node.info.childCount).map { index ->
        val packed: Long = node.info.javaClass
            .getMethod("getChildId", Integer.TYPE)
            .invoke(node.info, index) as Long
        (packed ushr (Long.SIZE_BITS - Int.SIZE_BITS)).toInt()
    }

// What: `descendantsOf(nodes, id)` walks the accessibility subtree under one node id.
// Why: the label node is a child of the EditText node in Compose's Android accessibility tree.
//
// In TS you'd write (pseudocode):
// ```ts
// function descendantsOf(nodes, id) { const byId = new Map(nodes.map(n => [n.id, n])); const out = []; const stack = [...childIds(byId.get(id))]; while (stack.length) { const next = byId.get(stack.pop()); if (!next) continue; out.push(next); stack.push(...childIds(next)); } return out; }
// ```
private fun descendantsOf(
    nodes: List<TalkBackFieldNode>,
    id: Int,
): List<TalkBackFieldNode> {
    val byId = nodes.associateBy { it.id }
    val found = mutableListOf<TalkBackFieldNode>()
    val pending = ArrayDeque<Int>()
    byId[id]?.let { pending.addAll(childIds(it)) }
    while (pending.isNotEmpty()) {
        val next = byId[pending.removeLast()] ?: continue
        found += next
        pending.addAll(childIds(next))
    }
    return found
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintTextInputTalkBackTest {
    @get:Rule
    val rule = createComposeRule()

    @Test
    fun talkBackGetsOneEditableFieldWithItsLabelOnce() {
        val state = SlintTextInputState("").apply {
            fontSize = 16f
            singleLine = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Template"
        }
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(320.dp, 60.dp)) {
                    SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                }
            }
        }
        rule.waitForIdle()
        var root = rule.onRoot().fetchSemanticsNode()
        var view = (root.root as ViewRootForTest).view
        var nodes = talkBackFieldNodes(view)
        var fields = nodes.filter { it.info.className?.toString() == "android.widget.EditText" }
        assertEquals("an empty field is one editable box", 1, fields.size)
        val emptyField = fields.single().info
        assertTrue("the empty field is editable", emptyField.isEditable)
        assertTrue("the empty field is enabled", emptyField.isEnabled)
        assertEquals("the empty field has no text", "", emptyField.text?.toString().orEmpty())
        assertEquals(
            "TalkBack is given the field's label once when empty",
            1,
            labelOccurrences(nodes, "Template"),
        )
        assertTrue(
            "the field's label hangs under its editable node",
            descendantsOf(nodes, fields.single().id).any { it.info.contentDescription?.toString() == "Template" },
        )
        rule.onNodeWithTag("field").performClick()
        rule.waitForIdle()
        rule.onNodeWithTag("field").performTextInput("aé花")
        rule.waitForIdle()
        root = rule.onRoot().fetchSemanticsNode()
        view = (root.root as ViewRootForTest).view
        nodes = talkBackFieldNodes(view)
        fields = nodes.filter { it.info.className?.toString() == "android.widget.EditText" }
        val filledField = fields.single().info
        assertEquals("the field carries its text", "aé花", filledField.text?.toString())
        assertEquals(
            "TalkBack is given the field's label once beside its text",
            1,
            labelOccurrences(nodes, "Template"),
        )
        assertTrue(
            "the field's label stays under its editable node",
            descendantsOf(nodes, fields.single().id).any { it.info.contentDescription?.toString() == "Template" },
        )
    }

    @Test
    fun anAccessibleRoleNoneFieldLeavesItsWrapperToSpeak() {
        val state = SlintTextInputState("query").apply {
            fontSize = 16f
            singleLine = true
            accessibleRole = AccessibleRole.None
            accessibleLabel = "Outer search"
        }
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(320.dp, 60.dp)) {
                    SlintTextInput(state, Modifier.fillMaxSize().testTag("field"))
                }
            }
        }
        rule.waitForIdle()
        val root = rule.onRoot().fetchSemanticsNode()
        val view = (root.root as ViewRootForTest).view
        val nodes = talkBackFieldNodes(view)
        val editable = nodes.filter { it.info.className?.toString() == "android.widget.EditText" && it.info.isEditable }
        assertEquals("role none removes the inner editable node", 0, editable.size)
    }
}
