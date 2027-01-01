// Temporary probe for the TemplateEditor preview row widths.
package dev.monochromatic.composeslints

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextMotion
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.monochromatic.composeslints.player.S_EditorFieldRow
import dev.monochromatic.composeslints.player.S_EditorPreviewRow
import dev.monochromatic.composeslints.player.TemplateEditor
import dev.monochromatic.composeslints.player.TemplateEditorState
import dev.monochromatic.composeslints.player.Theme
import dev.monochromatic.composeslints.player.support.LocalSlintFontHost
import dev.monochromatic.composeslints.player.support.SlintFontHost
import java.io.File
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class TemplateEditorProbeTest {
    @get:Rule
    val rule = createComposeRule()

    private fun benchRobotoFlex(axes: List<Pair<String, Float>>): FontFamily {
        val file = File(
            System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset"),
            "package/font/roboto-flex/android-res/font/roboto_flex.ttf",
        )
        val weights = listOf(FontWeight.Normal, FontWeight.Medium, FontWeight.SemiBold, FontWeight.Bold)
        return FontFamily(
            weights.map { weight ->
                val settings = ArrayList<FontVariation.Setting>()
                if (axes.none { axis -> axis.first.equals("wght", ignoreCase = true) }) {
                    settings.add(FontVariation.weight(weight.weight))
                }
                for (axis in axes) {
                    when (axis.first.lowercase()) {
                        "opsz" -> settings.add(FontVariation.Setting("opsz", axis.second))
                        "grad" -> settings.add(FontVariation.grade(axis.second.toInt()))
                        "wght" -> settings.add(FontVariation.weight(axis.second.toInt()))
                        else -> settings.add(FontVariation.Setting(axis.first, axis.second))
                    }
                }
                Font(
                    file = file,
                    weight = weight,
                    style = FontStyle.Normal,
                    variationSettings = FontVariation.Settings(*settings.toTypedArray()),
                )
            },
        )
    }

    @Test
    fun probeTemplateEditor() {
        val state = TemplateEditorState().apply {
            title.set("Track rows")
            text.set("\$tf(mi(len), m:ss)\$ \$mi(peak)\$")
            previewRows.set(
                listOf(
                    S_EditorPreviewRow(title = "Bright Tide", supporting = "3:35 −1.0 dBTP"),
                    S_EditorPreviewRow(title = "Paper Lantern", supporting = "2:48 −1.3 dBTP"),
                ),
            )
            notes.set(listOf("From your library."))
            fields.set(
                listOf(
                    S_EditorFieldRow(label = "Title", insert = "mi(title)", value = "Bright Tide"),
                    S_EditorFieldRow(label = "File name", insert = "mi(file)", value = "Bright Tide.flac"),
                ),
            )
            canReset.set(false)
        }
        Theme.schemeOverride.set(1)
        val fontFamily = benchRobotoFlex(listOf("opsz" to 14f, "GRAD" to 0f))
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = fontFamily,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                ) {
                    val density = LocalDensity.current
                    CompositionLocalProvider(
                        LocalDensity provides Density(density.density, 1f),
                        LocalSlintFontHost provides SlintFontHost { request ->
                            benchRobotoFlex(request.axes.map { it.tag to it.value })
                        },
                    ) {
                        Box(Modifier.requiredSize(411.dp, 891.dp)) {
                            Box(Modifier.fillMaxSize().background(Theme.canvas.value), contentAlignment = AbsoluteAlignment.TopLeft) {
                                TemplateEditor(state)
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.runOnIdle {
            for (row in state.scope_TemplateEditor_rowClearOfLyingFoldRows.instances()) {
                println(
                    "PROBE row previewFold.assignedWidth=${row.previewFold.assignedWidth} " +
                        "previewContent.assignedWidth=${row.previewContent.assignedWidth} " +
                        "rect.width=${row.rectangle.width.value} " +
                        "row.infoH=${row.infoH(Float.NaN)} previewFold.infoH=${row.previewFold.infoH(Float.NaN)} " +
                        "previewContent.infoH=${row.previewContent.infoH(Float.NaN)} row.assignedWidth=${row.assignedWidth}",
                )
            }
            for (node in rule.onAllNodesWithTag("preview-fold", useUnmergedTree = true).fetchSemanticsNodes()) {
                println("PROBE node preview-fold bounds=${node.boundsInRoot}")
            }
        }
    }
}
