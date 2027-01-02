// Temporary probe: a SlintTextInput alone in the app module, driven as the template editor drives it.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTextReplacement
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.generated.support.AccessibleRole
import dev.monochromatic.musicplayer.generated.support.SlintFocusHostScope
import dev.monochromatic.musicplayer.generated.support.SlintTextInput
import dev.monochromatic.musicplayer.generated.support.SlintTextInputState
import dev.monochromatic.musicplayer.generated.support.TextWrap
import dev.monochromatic.musicplayer.generated.support.VerticalAlignment
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = INNER_PANEL)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PlainFieldAppProbeTest {
    @get:Rule
    val rule = createComposeRule()

    private fun editableText(tag: String): String =
        rule.onNodeWithTag(tag).fetchSemanticsNode().config.getOrNull(SemanticsProperties.EditableText)?.text ?: "<none>"

    @Test
    fun textAgainAfterSelectionWrites() {
        val trackRows = "\$tf(mi(len), m:ss)\$ \$mi(peak)\$"
        val playingTrack = "\$mi(track)\$ of \$mi(total)\$ \$mi(peak)\$"
        val edited = "\$mi(title)\$"
        val state = SlintTextInputState("").apply {
            fontSize = 16f
            singleLine = false
            wrap = TextWrap.WordWrap
            verticalAlignment = VerticalAlignment.Center
            plainKeyboard = true
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Template"
        }
        state.text = trackRows
        state.setSelectionOffsets(trackRows.length, trackRows.length)
        val otherState = SlintTextInputState("").apply {
            fontSize = 16f
            accessibleRole = AccessibleRole.TextInput
            accessibleLabel = "Other"
        }
        var outerText by mutableStateOf(trackRows)
        var wrapperText by mutableStateOf(trackRows)
        rule.setContent {
            MaterialTheme {
                SlintFocusHostScope {
                    Box(Modifier.requiredSize(420.dp, 60.dp)) {
                        val target = outerText
                        SideEffect {
                            if (wrapperText != target) {
                                wrapperText = target
                                if (state.text != target) {
                                    state.text = target
                                    state.setSelectionOffsets(target.length, target.length)
                                }
                            }
                        }
                        SlintTextInput(state, Modifier.requiredSize(320.dp, 60.dp).testTag("field"))
                        SlintTextInput(otherState, Modifier.requiredSize(100.dp, 60.dp).testTag("other"))
                    }
                }
            }
        }
        rule.waitForIdle()
        fun giveFromOutside(text: String) {
            rule.runOnIdle { outerText = text }
            rule.waitForIdle()
        }
        giveFromOutside(playingTrack)
        assertEquals("after choosing Playing track", playingTrack, editableText("field"))
        rule.onNodeWithTag("field").requestFocus()
        rule.waitForIdle()
        rule.onNodeWithTag("field").performTextReplacement(edited)
        rule.waitForIdle()
        assertEquals("after typing", edited, editableText("field"))
        rule.runOnIdle {
            otherState.focus()
            outerText = trackRows
        }
        rule.waitForIdle()
        assertEquals("after choosing Track rows", trackRows, editableText("field"))
        giveFromOutside(edited)
        assertEquals("after the typed text is given again", edited, editableText("field"))
    }
}
