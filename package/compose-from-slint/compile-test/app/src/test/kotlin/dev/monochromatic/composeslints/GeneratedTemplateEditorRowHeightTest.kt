// Checks that every field row of the standing template page keeps the height it has when the page is drawn fresh.
package dev.monochromatic.composeslints

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.monochromatic.composeslints.player.S_EditorFieldRow
import dev.monochromatic.composeslints.player.S_EditorPreviewRow
import dev.monochromatic.composeslints.player.Sp
import dev.monochromatic.composeslints.player.TemplateEditor
import dev.monochromatic.composeslints.player.TemplateEditorState
import dev.monochromatic.composeslints.player.support.LocalSlintContext
import dev.monochromatic.composeslints.player.support.LocalSlintFontHost
import dev.monochromatic.composeslints.player.support.SlintContext
import dev.monochromatic.composeslints.player.support.SlintFontHost
import dev.monochromatic.composeslints.player.support.SlintTextScaleArea
import dev.monochromatic.composeslints.player.support.slintSpAt
import java.io.File
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private const val PAGE_WIDTH_DP: Float = 411f
private const val PAGE_HEIGHT_DP: Float = 891f

@Composable
private fun SlintTextScaleAreaAfterComposition(
    table: List<Float>,
    content: @Composable () -> Unit,
) {
    SideEffect { Sp.to.value = table }
    content()
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class GeneratedTemplateEditorRowHeightTest {
    @get:Rule
    val rule = createComposeRule()

    private val tableBefore: List<Float> = Sp.to.value

    @After
    fun putTheTableBack() {
        Sp.to.value = tableBefore
    }

    private fun baseTable(): List<Float> = Sp.from.value

    private fun largeTable(): List<Float> = listOf(16f, 20f, 24f, 26f, 30f, 34f, 36f, 38f, 100f)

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

    private fun newState(): TemplateEditorState = TemplateEditorState().apply {
        title.set("Track rows")
        text.set("mi(len) mi(peak)")
        previewRows.set(
            listOf(
                S_EditorPreviewRow(title = "Bright Tide", supporting = "3:20 -1.0 dBTP"),
                S_EditorPreviewRow(title = "Paper Lantern", supporting = "2:48 -1.3 dBTP"),
            ),
        )
        notes.set(listOf("From your library."))
        fields.set(
            listOf(
                S_EditorFieldRow(label = "Title", insert = "mi(title)", value = "Bright Tide"),
                S_EditorFieldRow(label = "File name", insert = "mi(file)", value = "Bright Tide.flac"),
                S_EditorFieldRow(label = "Extension", insert = "mi(ext)", value = "flac"),
                S_EditorFieldRow(label = "Folder", insert = "mi(folder)", value = "Lantern Harbour"),
                S_EditorFieldRow(
                    label = "Path",
                    insert = "mi(path)",
                    value = "Lantern Harbour/Bright Tide.flac",
                ),
                S_EditorFieldRow(label = "Duration", insert = "mi(len)", value = "215"),
                S_EditorFieldRow(label = "True peak", insert = "mi(peak)", value = "-1.0 dBTP"),
            ),
        )
        canReset.set(false)
    }

    private var shown = mutableStateOf<TemplateEditorState?>(null)
    private var pageWidth = mutableStateOf(PAGE_WIDTH_DP)
    private var table = mutableStateOf(baseTable())
    private var oldTable = mutableStateOf(baseTable())

    private fun startPage(startTable: List<Float> = baseTable()) {
        shown = mutableStateOf(null)
        pageWidth = mutableStateOf(PAGE_WIDTH_DP)
        table = mutableStateOf(startTable)
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = benchRobotoFlex(emptyList()),
                        letterSpacing = 0.sp,
                        lineHeight = androidx.compose.ui.unit.TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                ) {
                    CompositionLocalProvider(
                        LocalSlintFontHost provides SlintFontHost { request ->
                            benchRobotoFlex(request.axes.map { it.tag to it.value })
                        },
                    ) {
                        CompositionLocalProvider(LocalSlintContext provides SlintContext()) {
                            val density = LocalDensity.current
                            SlintTextScaleArea(
                                density = density,
                                table = table.value,
                                applyTable = { given -> Sp.to.value = given },
                            ) {
                                Box(Modifier.requiredSize(pageWidth.value.dp, PAGE_HEIGHT_DP.dp)) {
                                    shown.value?.let { state -> key(state) { TemplateEditor(state) } }
                                }
                            }
                        }
                    }
                }
            }
        }
        settle()
    }

    private fun rowHeights(): List<String> = rule.onAllNodesWithTag("field-row", useUnmergedTree = true)
        .fetchSemanticsNodes()
        .map { node ->
            val box = node.boundsInRoot
            "top=${box.top / rule.density.density} h=${box.height / rule.density.density}"
        }

    private fun settle() {
        rule.waitForIdle()
        repeat(3) {
            rule.mainClock.advanceTimeBy(1000L, ignoreFrameDuration = true)
            rule.waitForIdle()
        }
    }

    private fun freshHeights(): List<String> {
        rule.runOnIdle { shown.value = newState() }
        settle()
        return rowHeights()
    }

    private fun heightsPrinted(): List<String> = rowHeights().also { println("HEIGHTS probe $it") }


    @Test
    fun aStandingPageKeepsTheHeightsItHasWhenDrawnFresh() {
        Sp.to.value = baseTable()
        startPage()
        val freshAtBase = freshHeights()
        println("HEIGHTS fresh base $freshAtBase")

        rule.runOnIdle { table.value = largeTable() }
        settle()
        println("HEIGHTS standing large ${rowHeights()}")

        rule.runOnIdle { table.value = baseTable() }
        settle()
        val afterLarge = rowHeights()
        println("HEIGHTS standing back to base $afterLarge")
        assertEquals("rows after the text sizes returned", freshAtBase, afterLarge)

        rule.runOnIdle { Sp.to.value = baseTable().toList() }
        settle()
        val afterEqual = rowHeights()
        println("HEIGHTS standing equal list $afterEqual")
        assertEquals("rows after an equal text-size list", freshAtBase, afterEqual)

        for (width in listOf(360f, 320f, 280f, 240f, 300f, 411f, 500f, 280f, 411f)) {
            rule.runOnIdle { pageWidth.value = width }
            settle()
            val standing = rowHeights()
            val fresh = freshHeights()
            println("HEIGHTS standing width $width $standing fresh $fresh")
            assertEquals("rows after the window narrowed to $width", fresh, standing)
        }

        rule.runOnIdle {
            Sp.to.value = largeTable()
            Sp.to.value = baseTable()
        }
        settle()
        val afterSameTurn = rowHeights()
        println("HEIGHTS standing same-turn back $afterSameTurn")
        assertEquals("rows after the text sizes changed and returned in one turn", freshAtBase, afterSameTurn)

        rule.runOnIdle {
            pageWidth.value = 300f
            table.value = largeTable()
        }
        settle()
        val standingNarrowLarge = rowHeights()
        val freshNarrowLarge = freshHeights()
        println("HEIGHTS standing narrow large $standingNarrowLarge fresh $freshNarrowLarge")
        assertEquals("rows after the window narrowed at large text", freshNarrowLarge, standingNarrowLarge)
    }

    @Test
    fun aTableWrittenAfterTheFirstCompositionLeavesTheRowsAsFresh() {
        Sp.to.value = largeTable()
        oldTable = mutableStateOf(baseTable())
        shown = mutableStateOf(newState())
        pageWidth = mutableStateOf(PAGE_WIDTH_DP)
        rule.mainClock.autoAdvance = false
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = benchRobotoFlex(emptyList()),
                        letterSpacing = 0.sp,
                        lineHeight = androidx.compose.ui.unit.TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                ) {
                    CompositionLocalProvider(
                        LocalSlintFontHost provides SlintFontHost { request ->
                            benchRobotoFlex(request.axes.map { it.tag to it.value })
                        },
                    ) {
                        CompositionLocalProvider(LocalSlintContext provides SlintContext()) {
                            val density = LocalDensity.current
                            SlintTextScaleAreaAfterComposition(table = oldTable.value) {
                                CompositionLocalProvider(LocalDensity provides Density(density.density, 1f)) {
                                    Box(Modifier.requiredSize(pageWidth.value.dp, PAGE_HEIGHT_DP.dp)) {
                                        shown.value?.let { state -> key(state) { TemplateEditor(state) } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        settle()
        val freshBase = rowHeights()
        println("HEIGHTS old host fresh base $freshBase")
        rule.runOnIdle { oldTable.value = largeTable() }
        settle()
        println("HEIGHTS old host standing large ${rowHeights()}")
        rule.runOnIdle { oldTable.value = baseTable() }
        settle()
        val standing = rowHeights()
        val fresh = freshHeights()
        println("HEIGHTS old host back standing $standing fresh $fresh")
        assertEquals("rows after the table returned under the old host", fresh, standing)
    }

    @Test
    fun aPageDrawnAtLargeTextKeepsFreshRowsWhenTheTextShrinks() {
        Sp.to.value = largeTable()
        startPage(startTable = largeTable())
        val freshLarge = freshHeights()
        println("HEIGHTS fresh large $freshLarge")
        rule.runOnIdle { table.value = baseTable() }
        settle()
        val standing = rowHeights()
        val fresh = freshHeights()
        println("HEIGHTS from large to base standing $standing fresh $fresh")
        assertEquals("rows after the text sizes shrank from a page drawn large", fresh, standing)
    }
}
