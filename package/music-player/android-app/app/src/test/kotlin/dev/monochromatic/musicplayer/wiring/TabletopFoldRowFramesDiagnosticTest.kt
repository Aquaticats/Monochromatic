// Temporary diagnostic for the template editor's fold rows: prints the row values of ten frames after a lying fold
// is handed to the generated page, so a reader can see which row alternates and what makes it change back.
// What:     `package ...wiring` groups the Robolectric Compose tests, which share the fixtures of this package.
// Why:      The case renders the generated TemplateEditor directly and reads its generated row states frame by frame.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import androidx.compose.material3.MaterialTheme` and `lightColorScheme` supply the page's colours.
// Why:      The generated page reads Theme roles from the host palette, which the test provides.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, lightColorScheme } from "@compose/material3";
// ```
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onNodeWithTag
import dev.monochromatic.musicplayer.core.CreaseSource
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.FoldReading
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TemplateEditorState
import dev.monochromatic.musicplayer.DESTINATION_SIDE_INSET
import dev.monochromatic.musicplayer.generated.RowClearOfLyingFoldState
import dev.monochromatic.musicplayer.generated.S_EditorFieldRow
import dev.monochromatic.musicplayer.generated.S_EditorPreviewRow
import dev.monochromatic.musicplayer.generated.TemplateEditor
import dev.monochromatic.musicplayer.generated.TemplateEditorState as GeneratedTemplateEditorState
import dev.monochromatic.musicplayer.generatedScreenHost
import kotlin.math.roundToInt
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What:     `private const val SURFACE_QUALIFIER` sizes the rendered surface.
// Why:      At one physical pixel per dp the code and the node bounds use the same unit.
//
// In TS you'd write (pseudocode):
// ```ts
// const SURFACE_QUALIFIER = "w400dp-h800dp-mdpi";
// ```
private const val SURFACE_QUALIFIER = "w400dp-h800dp-mdpi"

// What:     `private const val HOP_FLOOR_PX: Int = 110` is the crease floor the band is widened by.
// Why:      The generated rows read the band the surface really sees, widened to that floor.
//
// In TS you'd write (pseudocode):
// ```ts
// const HOP_FLOOR_PX = 110;
// ```
private const val HOP_FLOOR_PX: Int = 110

// What:     `class TabletopFoldRowFramesDiagnosticTest` prints the generated fold rows frame by frame.
// Why:      The red case only says the page never rests; the printed values name the row and the value that loops.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("fold rows frame trace", () => { /* one case */ });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = SURFACE_QUALIFIER)
class TabletopFoldRowFramesDiagnosticTest {
    // Compose test rule that hosts the page in an empty activity.
    @get:Rule
    val composeTestRule = createComposeRule()

    // Scheme whose canvas and ink are far apart.
    private val scheme = lightColorScheme(
        primary = Color(0xFFFF0000),
        onPrimary = Color(0xFF0000FF),
        surface = Color(0xFFFFFFFF),
        onSurface = Color(0xFF000000),
        onSurfaceVariant = Color(0xFF333333),
    )

    // The fold report that draws the generated editor's row hop for [band].
    private fun templateFoldForBand(band: TabletopBand?): CreaseState {
        if (band == null) {
            return CreaseState(
                present = false,
                reportedWidthPx = 0f,
                fold = null,
                source = CreaseSource.FOLDING_FEATURE,
                tabletopBand = null,
                horizontalFold = null,
            )
        }
        return CreaseState(
            present = false,
            reportedWidthPx = 0f,
            fold = null,
            source = CreaseSource.FOLDING_FEATURE,
            tabletopBand = band,
            horizontalFold = FoldReading(
                vertical = false,
                separating = true,
                occluding = false,
                leftPx = 0,
                rightPx = 1000,
                topPx = band.topPx,
                bottomPx = band.bottomPx,
            ),
        )
    }

    // Gives the generated page's state seeded from the shared editor state, as the app wrapper seeds it.
    private fun pageFor(state: TemplateEditorState): GeneratedTemplateEditorState {
        val page = GeneratedTemplateEditorState()
        val help = state.help
        page.title.value = state.kind.label
        page.embedded.value = true
        page.backSpokenName.value = "Back to Settings"
        page.startInset.value = DESTINATION_SIDE_INSET.value
        page.plainKeyboard.value = true
        page.text.value = state.text
        page.fieldInput.text.value = state.text
        page.previewRows.value = state.previewRows.map { row ->
            S_EditorPreviewRow(title = row.title, supporting = row.supporting)
        }
        page.fields.value = state.fields.map { field ->
            S_EditorFieldRow(label = field.label, insert = field.insert, value = field.value)
        }
        page.mistakeLines.value = state.mistakeLines
        page.notes.value = state.previewNotes
        page.keptNote.value = state.keptNote
        page.canReset.value = state.canReset
        page.hasHelp.value = help != null
        page.helpSignature.value = help?.signature ?: ""
        page.helpDescription.value = help?.description ?: ""
        return page
    }

    // Prints one row's values for one frame.
    private fun printRow(
        frame: Int,
        name: String,
        row: RowClearOfLyingFoldState,
    ) {
        println(
            "FRAME $frame $name placed-top=${row.placedTop.value} abs-y=${row.absoluteY.value} " +
                "abs-pos-y=${row.absolutePosition.value.y} assigned-h=${row.assignedHeight} " +
                "text-top=${row.textTop.value} touches=${row.touches.value} opens=${row.opens.value} " +
                "shift=${row.shift.value} text-height=${row.textHeight.value}",
        )
    }

    // Hands the editor a band over its first field row's label and prints ten frames of row values.
    @Test(timeout = 60_000)
    fun theTemplateEditorRowsAlternateUnderALyingFold() {
        val band: MutableState<TabletopBand?> = mutableStateOf(null)
        val state = TemplateEditorState.initial(emptyList())
        val page = pageFor(state)
        composeTestRule.setContent {
            MaterialTheme(colorScheme = scheme) {
                Box(modifier = Modifier.fillMaxSize().background(color = scheme.surface)) {
                    generatedScreenHost(fold = templateFoldForBand(band.value)) {
                        TemplateEditor(page, Modifier.fillMaxSize())
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        val field = state.fields.first()
        val label = composeTestRule
            .onAllNodes(hasText(field.label), useUnmergedTree = true)[0]
            .fetchSemanticsNode().boundsInRoot
        val centre: Int = ((label.top + label.bottom) / 2f).roundToInt()
        val half: Int = maxOf(HOP_FLOOR_PX, (label.bottom - label.top).roundToInt()) / 2
        val cut = TabletopBand(topPx = centre - half, bottomPx = centre + half)
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.runOnUiThread { band.value = cut }
        for (frame in 1..12) {
            composeTestRule.mainClock.advanceTimeByFrame()
            println("FRAME $frame band=${cut.topPx}..${cut.bottomPx}")
            printRow(frame, "preview-heading", page.rowClearOfLyingFold)
            page.scope_TemplateEditor_rowClearOfLyingFoldRows.instances().forEachIndexed { index, row ->
                printRow(frame, "preview-$index", row)
            }
            printRow(frame, "kept-note", page.rowClearOfLyingFold1)
            printRow(frame, "template-field", page.rowClearOfLyingFold2)
            printRow(frame, "fields-heading", page.rowClearOfLyingFold3)
            page.scope_TemplateEditor_rowClearOfLyingFold2Rows.instances().forEachIndexed { index, row ->
                printRow(frame, "field-$index", row)
            }
            val nodes = composeTestRule.onAllNodesWithTag("field-row", useUnmergedTree = true)
                .fetchSemanticsNodes()
            println("FRAME $frame field-row-boxes=${nodes.take(2).map { it.boundsInRoot }}")
            println(
                "FRAME $frame flick stored-content-y=${page.flick.storedContentY} " +
                    "content-y=${page.flick.contentY.value} content-height=${page.flick.contentHeight.value} " +
                    "body-assigned-h=${page.body.assignedHeight} body-abs-y=${page.body.absoluteY.value}",
            )
            val headingNodes = composeTestRule.onAllNodesWithTag("fields-heading-fold", useUnmergedTree = true)
                .fetchSemanticsNodes()
            println("FRAME $frame fields-heading-fold-boxes=${headingNodes.map { it.boundsInRoot }}")
        }
    }
}
