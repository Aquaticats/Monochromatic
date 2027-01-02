// Temporary probe, deleted before the branch lands: renders the generated Settings page directly at chosen widths
// and prints the page's written content height beside the switch row's width and height as the runtime computed them.

package dev.monochromatic.musicplayer.wiring

import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.generated.SettingsPage
import dev.monochromatic.musicplayer.generated.S_SettingsTemplateRow
import dev.monochromatic.musicplayer.generated.SettingsPageState
import dev.monochromatic.musicplayer.generated.support.SlintPropEvaluations
import dev.monochromatic.musicplayer.generatedScreenHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Temporary probe of the generated page's preferred height against its switch row. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = INNER_PANEL)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class SettingsLastRowProbeTest {
    /** Compose test rule hosting each measurement. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Renders the generated page in a box [widthDp] wide and [heightDp] tall at [fontScale], then reports values. */
    private fun probe(widthDp: Float, heightDp: Float, fontScale: Float) {
        val state = SettingsPageState()
        state.wide.set(true)
        state.rows.set(listOf(S_SettingsTemplateRow(icon = "queue_music", label = "Track rows", line = "flac"), S_SettingsTemplateRow(icon = "play_circle", label = "Playing track", line = "1 of 16, peak -1.0 dBTP")))
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            CompositionLocalProvider(LocalDensity provides Density(inherited.density, fontScale)) {
                playerTheme {
                    Box(Modifier.requiredSize(widthDp.dp, heightDp.dp)) {
                        generatedScreenHost {
                            SettingsPage(state, Modifier.fillMaxSize())
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        val row = state.switchRow
        val text = StringBuilder()
        text.append("PROBE width=$widthDp height=$heightDp scale=$fontScale\n")
        text.append("page.assignedWidth=${state.assignedWidth} body.assignedWidth=${state.body.assignedWidth}\n")
        text.append("body.intrinsicInfoV(page)FIRST=${state.body.intrinsicInfoV(state.assignedWidth).preferred}\n")
        text.append("flick.contentHeight=${state.bodyFlick.contentHeight.value} flick.assignedHeight=${state.bodyFlick.assignedHeight} flick.assignedWidth=${state.bodyFlick.assignedWidth}\n")
        text.append("flick.contentHeightAgain=${state.bodyFlick.contentHeight.value}\n")
        SlintPropEvaluations.keepsLayoutInfo = false
        text.append("nocache flick.contentHeight=${state.bodyFlick.contentHeight.value} body.intrinsicInfoV(page)=${state.body.intrinsicInfoV(state.assignedWidth).preferred}\n")
        SlintPropEvaluations.keepsLayoutInfo = true
        text.append("recache flick.contentHeight=${state.bodyFlick.contentHeight.value}\n")
        text.append("body.intrinsicInfoV(page.assignedWidth)=${state.body.intrinsicInfoV(state.assignedWidth).preferred}\n")
        text.append("body.intrinsicInfoV(body.assignedWidth)=${state.body.intrinsicInfoV(state.body.assignedWidth).preferred}\n")
        text.append("row.assignedWidth=${row.assignedWidth} row.height=${row.height.value} row.infoV(row.assignedWidth)=${row.intrinsicInfoV(row.assignedWidth).preferred}\n")
        text.append("row.infoV(pageWidth)=${row.intrinsicInfoV(state.assignedWidth).preferred} row.infoV(277.3)=${row.intrinsicInfoV(277.3f).preferred} row.infoV(379.3)=${row.intrinsicInfoV(379.3f).preferred}\n")
        text.append("row.switchContent.assignedWidth=${row.switchContent.assignedWidth} row.switchText.assignedWidth=${row.switchText.assignedWidth} row.textRoom=${row.textRoom.value} row.textMinWidth=${row.textMinWidth.value}\n")
        text.append("hasBinding=${state.bodyFlick.contentHeight.hasBinding()} flick.height=${state.bodyFlick.height.value} flick.contentWidth=${state.bodyFlick.contentWidth.value}\n")
        text.append("listFocus.height=${state.listFocus.height.value} listFocus.assignedWidth=${state.listFocus.assignedWidth} page.assignedWidth=${state.page.assignedWidth}\n")
        text.append("intrinsic(flickW)=${state.body.intrinsicInfoV(state.bodyFlick.assignedWidth).preferred} intrinsic(pageW)=${state.body.intrinsicInfoV(state.page.assignedWidth).preferred} intrinsic(listFocusW)=${state.body.intrinsicInfoV(state.listFocus.assignedWidth).preferred} intrinsic(headerW)=${state.body.intrinsicInfoV(state.header.assignedWidth).preferred}\n")
        state.assignedWidth = 200f
        text.append("afterWidth200 flick=${state.bodyFlick.contentHeight.value} intrinsic(state.assignedWidth)=${state.body.intrinsicInfoV(state.assignedWidth).preferred} intrinsic(200)=${state.body.intrinsicInfoV(200f).preferred}\n")
        state.assignedWidth = 309.33334f
        text.append("restoreWidth flick=${state.bodyFlick.contentHeight.value} intrinsic(state.assignedWidth)=${state.body.intrinsicInfoV(state.assignedWidth).preferred}\n")
        assertTrue(text.toString(), false)
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun probePaneWidth() { probe(309.3f, 636f, 1f) }

    @Test(timeout = CASE_LIMIT_MS)
    fun probeNarrowWidth() { probe(411f, 827f, 1f) }

    @Test(timeout = CASE_LIMIT_MS)
    fun probeWindowWidth() { probe(851f, 700f, 1f) }

    @Test(timeout = CASE_LIMIT_MS)
    fun probePaneWidthLargeText() { probe(309.3f, 636f, 2f) }
}
