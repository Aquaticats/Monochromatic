// What: draws the handwritten and generated Permissions pages beside each other and compares what a screen reader
// is given: each node's spoken texts, role, states and actions.
// Why: a generated screen replaces the handwritten one only when a listener meets the same page in both.
package dev.monochromatic.musicplayer.wiring

// What: `Box` and `Row` place the two pages side by side at the same size.
// Why: both pages are drawn at one window size so every element exists in both trees.
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `CompositionLocalProvider` supplies the reading direction and text scale to both pages.
// Why: the comparison covers the ordinary page and the denied permissions the page shows in the same tree.
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
// What: `Modifier`, `testTag` and `boundsInRoot` find and place the two page boxes.
// Why: the test reads each subtree's semantics and clicks the entries at their drawn places.
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
// What: `SemanticsProperties`, `SemanticsActions` and `SemanticsNode` read the accessibility tree Compose gives TalkBack.
// Why: the comparison is on what a screen reader receives, not on state objects behind the screens.
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
// What: Compose test finders, gestures and the Robolectric rule draw and drive the two pages.
// Why: a real click checks that both pages' row action calls the same kind of press.
import androidx.compose.ui.test.click
import androidx.compose.ui.test.junit4.ComposeContentTestRule
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performTouchInput
// What: `Density`, `dp` and `LayoutDirection` size the pages and supply the device answers.
// Why: the pictures and semantics are compared at one density and at the folded cover width.
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
// What: the handwritten page, its permissions and the app theme draw the page on the left.
// Why: the handwritten page is the reference the generated one must match.
import dev.monochromatic.musicplayer.PermissionsAllowed
import dev.monochromatic.musicplayer.permissionsPage
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.core.PERMISSIONS_BACK_DESCRIPTION
import dev.monochromatic.musicplayer.core.PermissionKind
// What: the generated page, its state and the host draw the page on the right.
// Why: the generated page must give a screen reader the same page as the handwritten one.
import dev.monochromatic.musicplayer.generated.PermissionsPage
import dev.monochromatic.musicplayer.generated.PermissionsPageState
import dev.monochromatic.musicplayer.generatedScreenHost
// What: JUnit asserts and Robolectric hosts the native Compose renderer.
// Why: the test draws real pages and reads their accessibility trees.
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `PAGE_WIDTH_DP` and `PAGE_HEIGHT_DP` are the folded cover window size the two pages share.
// Why: the same window size lets both pages show the same rows and wrapping.
private val PAGE_WIDTH = 411.dp
private val PAGE_HEIGHT = 891.dp

// What: `SpokenNode` is what a screen reader gets from one semantics node.
// Why: equality of these records compares texts, roles, states and actions without depending on node ids.
private data class SpokenNode(
    val role: String,
    val words: String,
    val states: String,
    val actions: String,
)

// What: `semanticsNodesOf(node)` walks one subtree in the merged tree a screen reader sees.
// Why: merged nodes carry a clickable row's merged texts as TalkBack receives them.
private fun semanticsNodesOf(node: SemanticsNode): List<SemanticsNode> =
    listOf(node) + node.children.flatMap { semanticsNodesOf(it) }

// What: `spokenOf(node)` collects one node's role, spoken words, states and actions.
// Why: a screen reader hears the texts and descriptions, the role, the disabled and selected states and the click action.
private fun spokenOf(node: SemanticsNode): SpokenNode {
    val config = node.config
    val role = config.getOrNull(SemanticsProperties.Role)?.toString() ?: ""
    val words = buildList {
        config.getOrNull(SemanticsProperties.Text)?.forEach { add(it.text) }
        config.getOrNull(SemanticsProperties.ContentDescription)?.let { addAll(it) }
        config.getOrNull(SemanticsProperties.StateDescription)?.let { add(it) }
    }.joinToString(" ")
    val states = buildList {
        config.getOrNull(SemanticsProperties.Selected)?.let { add("Selected=$it") }
        config.getOrNull(SemanticsProperties.ToggleableState)?.let { add("Toggle=$it") }
        if (config.contains(SemanticsProperties.Disabled)) add("Disabled")
    }.joinToString(",")
    val actions = buildList {
        if (config.contains(SemanticsActions.OnClick)) add("OnClick")
        if (config.contains(SemanticsActions.OnLongClick)) add("OnLongClick")
        config.getOrNull(SemanticsActions.CustomActions)?.forEach { add("Action=${it.label}") }
    }.joinToString(",")
    return SpokenNode(role, words, states, actions)
}

// What: `screenReaderOf(rule, tag)` lists the non-empty spoken nodes of one page's accessibility subtree.
// Why: empty container nodes are not heard by a screen reader, so only nodes it meets take part.
private fun screenReaderOf(
    rule: ComposeContentTestRule,
    tag: String,
): List<SpokenNode> = semanticsNodesOf(rule.onNodeWithTag(tag, useUnmergedTree = false).fetchSemanticsNode())
    .map(::spokenOf)
    .filter { it.role.isNotEmpty() || it.words.isNotEmpty() || it.states.isNotEmpty() || it.actions.isNotEmpty() }
    .sortedWith(compareBy({ it.role }, { it.words }, { it.states }, { it.actions }))

// What: `GeneratedPermissionsPageParityTest` compares what TalkBack gets from the two Permissions pages.
// Why: the shared Slint page must give Android's listener the same texts, roles, states and actions as today.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w822dp-h891dp-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class GeneratedPermissionsPageParityTest {
    // What: `composeTestRule` hosts both pages in one scene.
    // Why: the two trees are read at the same density, size and text scale.
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `bothPagesGiveAScreenReaderTheSamePage` compares the semantics of both pages for allowed and denied states.
    // Why: a listener must meet the same entries, words, role and action in both pages.
    @Test
    fun bothPagesGiveAScreenReaderTheSamePage() {
        // The handwritten page's permission answers, changed while the scene stands.
        val allowed = mutableStateOf(PermissionsAllowed(music = true, notifications = true))
        // Which permission kind the handwritten page was pressed for.
        val pressedKinds = mutableListOf<PermissionKind>()
        // How many times the generated page's music row was pressed.
        var musicPresses = 0
        // How many times the generated page's notification row was pressed.
        var notificationPresses = 0
        // The generated page's state, with both rows and the Android words.
        val state = PermissionsPageState().apply {
            musicRow.value = true
            musicStatus.value = "Allowed"
            notificationsRow.value = true
            notificationsStatus.value = "Allowed"
            notificationsExplanation.value = PermissionKind.NOTIFICATIONS.explanation
            backSpokenName.value = PERMISSIONS_BACK_DESCRIPTION
        }
        composeTestRule.setContent {
            CompositionLocalProvider(LocalDensity provides Density(composeTestRule.density.density, 1f)) {
                playerTheme {
                    Row {
                        Box(modifier = Modifier.requiredSize(PAGE_WIDTH, PAGE_HEIGHT).testTag(HANDWRITTEN_PAGE_TAG)) {
                            permissionsPage(
                                allowed = allowed.value,
                                onPress = { pressedKinds.add(it) },
                                onBack = { },
                                modifier = Modifier.fillMaxSize(),
                            )
                        }
                        Box(modifier = Modifier.requiredSize(PAGE_WIDTH, PAGE_HEIGHT).testTag(GENERATED_PAGE_TAG)) {
                            generatedScreenHost(fold = flatCrease()) {
                                PermissionsPage(state, Modifier.fillMaxSize())
                            }
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        state.pressMusic.f = { musicPresses += 1 }
        state.pressNotifications.f = { notificationPresses += 1 }
        // Compare the whole page's spoken nodes for allowed permissions.
        assertEquals(
            "allowed page as a screen reader hears it",
            screenReaderOf(composeTestRule, HANDWRITTEN_PAGE_TAG),
            screenReaderOf(composeTestRule, GENERATED_PAGE_TAG),
        )
        // A real click on each entry presses the same permission in both pages.
        fun clickAt(node: SemanticsNode) {
            val center = node.boundsInRoot.center
            composeTestRule.onRoot().performTouchInput { click(Offset(center.x, center.y)) }
            composeTestRule.waitForIdle()
        }
        val handwrittenRoot = composeTestRule.onNodeWithTag(HANDWRITTEN_PAGE_TAG, useUnmergedTree = false)
            .fetchSemanticsNode()
        val generatedRoot = composeTestRule.onNodeWithTag(GENERATED_PAGE_TAG, useUnmergedTree = false)
            .fetchSemanticsNode()
        for (title in listOf("Music on this device", "Notifications")) {
            val handwritten = semanticsNodesOf(handwrittenRoot)
                .filter { spokenOf(it).role == "Button" && spokenOf(it).words.contains(title) }
            val generated = semanticsNodesOf(generatedRoot)
                .filter { spokenOf(it).role == "Button" && spokenOf(it).words.contains(title) }
            clickAt(handwritten.single())
            clickAt(generated.single())
        }
        assertEquals(
            "the handwritten page pressed each kind once",
            listOf(PermissionKind.MUSIC, PermissionKind.NOTIFICATIONS),
            pressedKinds,
        )
        assertEquals("the generated music row pressed once", 1, musicPresses)
        assertEquals("the generated notification row pressed once", 1, notificationPresses)
        // Both pages say Not allowed when the permissions are denied.
        allowed.value = PermissionsAllowed(music = false, notifications = false)
        state.musicStatus.value = "Not allowed"
        state.notificationsStatus.value = "Not allowed"
        composeTestRule.waitForIdle()
        assertEquals(
            "denied page as a screen reader hears it",
            screenReaderOf(composeTestRule, HANDWRITTEN_PAGE_TAG),
            screenReaderOf(composeTestRule, GENERATED_PAGE_TAG),
        )
    }
}
