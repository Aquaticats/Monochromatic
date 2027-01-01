// Temporary comparison captures of the player's top bars over the old conditions named in the brief.
// Writes one PNG and the semantics node bounds per condition into MUSIC_PLAYER_HEADER_COMPARE_SHOTS.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.content.res.Configuration
import android.graphics.Bitmap
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.coverTopRow
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.unfoldedFoldersHeader
import dev.monochromatic.musicplayer.unfoldedTrackHeader
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private const val STAGE_TAG: String = "comparison-stage"
private const val STAGE_HEIGHT_DP: Int = 200
private const val FOLDER: String = "Aster Vale"
private const val LONG_FOLDER: String = "Aster Vale Studio and the long way home"
private const val SYSTEM_LIBRARY: String = "Music library"
private const val LIGHT_WINDOW: String = "w1800dp-h400dp-mdpi"

private enum class TitleKind { NORMAL, LONG, NONE }

private data class Condition(
    val name: String,
    val widthDp: Int,
    val fontScale: Float = 1f,
    val rtl: Boolean = false,
    val title: TitleKind = TitleKind.NORMAL,
    val pickerOpen: Boolean = false,
    val dark: Boolean = false,
)

private fun coverConditions(): List<Condition> = buildList {
    for (width in listOf(320, 411, 851)) {
        val w = "$width"
        add(Condition("cover-$w-light-100", width))
        add(Condition("cover-$w-dark-100", width, dark = true))
        add(Condition("cover-$w-light-200", width, fontScale = 2f))
        add(Condition("cover-$w-dark-200", width, fontScale = 2f, dark = true))
    }
    add(Condition("cover-320-rtl-light-100", 320, rtl = true))
    add(Condition("cover-320-rtl-light-200", 320, fontScale = 2f, rtl = true))
    add(Condition("cover-411-rtl-light-100", 411, rtl = true))
    add(Condition("cover-411-rtl-dark-100", 411, rtl = true, dark = true))
    add(Condition("cover-851-rtl-light-100", 851, rtl = true))
    add(Condition("cover-320-open-light-100", 320, pickerOpen = true))
    add(Condition("cover-411-open-light-100", 411, pickerOpen = true))
    add(Condition("cover-411-open-dark-100", 411, pickerOpen = true, dark = true))
    add(Condition("cover-411-open-light-200", 411, fontScale = 2f, pickerOpen = true))
    add(Condition("cover-851-open-light-100", 851, pickerOpen = true))
    add(Condition("cover-320-long-light-100", 320, title = TitleKind.LONG))
    add(Condition("cover-320-long-light-200", 320, fontScale = 2f, title = TitleKind.LONG))
    add(Condition("cover-411-long-light-100", 411, title = TitleKind.LONG))
    add(Condition("cover-411-long-dark-100", 411, title = TitleKind.LONG, dark = true))
    add(Condition("cover-411-long-rtl-light-100", 411, rtl = true, title = TitleKind.LONG))
    add(Condition("cover-851-long-light-100", 851, title = TitleKind.LONG))
    add(Condition("cover-411-long-open-light-100", 411, title = TitleKind.LONG, pickerOpen = true))
    add(Condition("cover-320-empty-light-100", 320, title = TitleKind.NONE))
    add(Condition("cover-411-empty-light-100", 411, title = TitleKind.NONE))
    add(Condition("cover-411-empty-dark-100", 411, title = TitleKind.NONE, dark = true))
    add(Condition("cover-411-empty-light-200", 411, fontScale = 2f, title = TitleKind.NONE))
    add(Condition("cover-411-empty-rtl-light-100", 411, rtl = true, title = TitleKind.NONE))
    add(Condition("cover-851-empty-light-100", 851, title = TitleKind.NONE))
}

private fun unfoldedConditions(): List<Condition> = buildList {
    for (width in listOf(320, 411, 851)) {
        val w = "$width"
        add(Condition("unfolded-$w-light-100", width))
        add(Condition("unfolded-$w-dark-100", width, dark = true))
        add(Condition("unfolded-$w-light-200", width, fontScale = 2f))
        add(Condition("unfolded-$w-dark-200", width, fontScale = 2f, dark = true))
    }
    add(Condition("unfolded-320-rtl-light-100", 320, rtl = true))
    add(Condition("unfolded-320-rtl-light-200", 320, fontScale = 2f, rtl = true))
    add(Condition("unfolded-411-rtl-light-100", 411, rtl = true))
    add(Condition("unfolded-411-rtl-dark-100", 411, rtl = true, dark = true))
    add(Condition("unfolded-851-rtl-light-100", 851, rtl = true))
    add(Condition("unfolded-320-long-light-100", 320, title = TitleKind.LONG))
    add(Condition("unfolded-320-long-light-200", 320, fontScale = 2f, title = TitleKind.LONG))
    add(Condition("unfolded-411-long-light-100", 411, title = TitleKind.LONG))
    add(Condition("unfolded-411-long-dark-100", 411, title = TitleKind.LONG, dark = true))
    add(Condition("unfolded-411-long-rtl-light-100", 411, rtl = true, title = TitleKind.LONG))
    add(Condition("unfolded-851-long-light-100", 851, title = TitleKind.LONG))
    add(Condition("unfolded-320-empty-light-100", 320, title = TitleKind.NONE))
    add(Condition("unfolded-411-empty-light-100", 411, title = TitleKind.NONE))
    add(Condition("unfolded-411-empty-dark-100", 411, title = TitleKind.NONE, dark = true))
    add(Condition("unfolded-411-empty-light-200", 411, fontScale = 2f, title = TitleKind.NONE))
    add(Condition("unfolded-411-empty-rtl-light-100", 411, rtl = true, title = TitleKind.NONE))
    add(Condition("unfolded-851-empty-light-100", 851, title = TitleKind.NONE))
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = LIGHT_WINDOW)
class HeaderComparisonShotsTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private fun outputFolder(): File {
        val folder: String = System.getenv("MUSIC_PLAYER_HEADER_COMPARE_SHOTS").orEmpty()
        assumeTrue("MUSIC_PLAYER_HEADER_COMPARE_SHOTS is not set", folder.isNotEmpty())
        return File(folder).apply { mkdirs() }
    }

    private fun jsonEscape(text: String): String =
        text.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n")

    private fun dumpNodes(condition: Condition, nodes: List<SemanticsNode>, out: File) {
        val parts = nodes.map { node ->
            val desc = node.config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString("|").orEmpty()
            val text = node.config.getOrNull(SemanticsProperties.Text)?.joinToString("|") { it.text }.orEmpty()
            val role = node.config.getOrNull(SemanticsProperties.Role)?.toString().orEmpty()
            val b = node.boundsInRoot
            "{\"desc\":\"${jsonEscape(desc)}\",\"text\":\"${jsonEscape(text)}\",\"role\":\"$role\"," +
                "\"left\":${b.left},\"top\":${b.top},\"right\":${b.right},\"bottom\":${b.bottom}}"
        }
        out.appendText("{\"name\":\"${condition.name}\",\"widthDp\":${condition.widthDp}," +
            "\"nodes\":[${parts.joinToString(",")}]}\n")
    }

    private fun collect(node: SemanticsNode, out: MutableList<SemanticsNode>) {
        out.add(node)
        for (child in node.children) collect(child, out)
    }

    private fun capture(folder: File, condition: Condition) {
        composeTestRule.waitForIdle()
        File(folder, "${condition.name}.png").outputStream().use { out ->
            composeTestRule.onNodeWithTag(STAGE_TAG, useUnmergedTree = true)
                .captureToImage()
                .asAndroidBitmap()
                .compress(Bitmap.CompressFormat.PNG, 100, out)
        }
        val nodes = mutableListOf<SemanticsNode>()
        collect(composeTestRule.onRoot(useUnmergedTree = true).fetchSemanticsNode(), nodes)
        dumpNodes(condition, nodes, File(folder, "nodes.jsonl"))
    }

    private fun nightConfiguration(context: Context): Configuration =
        Configuration(context.resources.configuration).apply {
            uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or Configuration.UI_MODE_NIGHT_YES
        }

    private fun stageDirection(rtl: Boolean): LayoutDirection =
        if (rtl) LayoutDirection.Rtl else LayoutDirection.Ltr

    @Test
    fun coverShots() {
        val folder = outputFolder()
        var condition by mutableStateOf(coverConditions().first())
        val context: Context = ApplicationProvider.getApplicationContext()
        composeTestRule.setContent {
            val configuration =
                if (condition.dark) nightConfiguration(context) else context.resources.configuration
            CompositionLocalProvider(
                LocalConfiguration provides configuration,
                LocalDensity provides Density(1f, condition.fontScale),
                LocalLayoutDirection provides stageDirection(condition.rtl),
            ) {
                playerTheme {
                    Box(
                        modifier = Modifier
                            .requiredSize(condition.widthDp.dp, STAGE_HEIGHT_DP.dp)
                            .background(MaterialTheme.colorScheme.surface)
                            .testTag(STAGE_TAG),
                    ) {
                        Surface(modifier = Modifier.fillMaxSize()) {
                            Column(modifier = Modifier.fillMaxSize()) {
                                coverTopRow(
                                    folderTitle = when (condition.title) {
                                        TitleKind.NORMAL -> FOLDER
                                        TitleKind.LONG -> LONG_FOLDER
                                        TitleKind.NONE -> null
                                    },
                                    pickerOpen = condition.pickerOpen,
                                    onToggleFolderPicker = { },
                                    onOpen = { },
                                    onSettings = { },
                                    onSearch = { },
                                    modifier = Modifier.fillMaxWidth(),
                                )
                            }
                        }
                    }
                }
            }
        }
        for (item in coverConditions()) {
            composeTestRule.runOnIdle { condition = item }
            capture(folder, item)
        }
    }

    @Test
    fun unfoldedShots() {
        val folder = outputFolder()
        var condition by mutableStateOf(unfoldedConditions().first())
        val context: Context = ApplicationProvider.getApplicationContext()
        composeTestRule.setContent {
            val configuration =
                if (condition.dark) nightConfiguration(context) else context.resources.configuration
            CompositionLocalProvider(
                LocalConfiguration provides configuration,
                LocalDensity provides Density(1f, condition.fontScale),
                LocalLayoutDirection provides stageDirection(condition.rtl),
            ) {
                playerTheme {
                    Row(
                        modifier = Modifier
                            .requiredSize((2 * condition.widthDp).dp, STAGE_HEIGHT_DP.dp)
                            .background(MaterialTheme.colorScheme.surface)
                            .testTag(STAGE_TAG),
                    ) {
                        Surface(modifier = Modifier.fillMaxSize()) {
                            Row(modifier = Modifier.fillMaxSize()) {
                                Box(modifier = Modifier.weight(1f).fillMaxHeight()) {
                                    unfoldedFoldersHeader(
                                        title = when (condition.title) {
                                            TitleKind.NORMAL -> FOLDER
                                            TitleKind.LONG -> LONG_FOLDER
                                            TitleKind.NONE -> SYSTEM_LIBRARY
                                        },
                                        onOpen = { },
                                    )
                                }
                                Box(modifier = Modifier.weight(1f).fillMaxHeight()) {
                                    unfoldedTrackHeader(
                                        folderTitle = when (condition.title) {
                                            TitleKind.NORMAL -> FOLDER
                                            TitleKind.LONG -> LONG_FOLDER
                                            TitleKind.NONE -> ""
                                        },
                                        onSettings = { },
                                        onSearch = { },
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
        for (item in unfoldedConditions()) {
            composeTestRule.runOnIdle { condition = item }
            capture(folder, item)
        }
    }
}
