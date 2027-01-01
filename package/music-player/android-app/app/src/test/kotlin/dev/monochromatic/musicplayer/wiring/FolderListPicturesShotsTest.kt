// Temporary picture capture of the folder list, skipped unless MUSIC_PLAYER_FOLDER_PICTURES names the folder the
// pictures go to. The same file draws the hand-written picker (old) and the generated one (new) in every condition
// the report compares, and writes each condition's drawn bounds beside the picture.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.content.res.Configuration
import android.graphics.Bitmap
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import dev.monochromatic.musicplayer.playerTheme
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Environment variable naming the folder that receives the pictures and bounds. */
private const val SHOTS_FOLDER_VARIABLE: String = "MUSIC_PLAYER_FOLDER_PICTURES"

/** Environment variable naming this run's file prefix, "old" or "new". */
private const val SHOTS_PREFIX_VARIABLE: String = "MUSIC_PLAYER_FOLDER_PICTURE_PREFIX"

/** Test tag of the shaped stage that is captured. */
private const val STAGE_TAG: String = "folder-list-picture-stage"

/** Dp per screen width and height of each device size. */
private const val PHONE_WIDTH_DP: Int = 411
private const val PHONE_HEIGHT_DP: Int = 891
private const val NARROW_WIDTH_DP: Int = 320
private const val NARROW_HEIGHT_DP: Int = 640
private const val WIDE_WIDTH_DP: Int = 851
private const val WIDE_HEIGHT_DP: Int = 700

/** Dp scrolled down for the middle pictures. */
private const val MIDDLE_SCROLL_DP: Float = 380f

/** Dp scrolled down for the end pictures, larger than any list. */
private const val END_SCROLL_DP: Float = 100_000f

/** One invented library over eight letters, enough rows to scroll. */
private val BASE_NAMES: List<String> = listOf(
    "Aster Vale", "Amber Hall", "Alder Garden", "Ash Grove", "Arcade Room",
    "Birch Lane", "Beacon Hill", "Bright Meadow", "Brook House", "Bay Window",
    "Cedar Park", "Copper Yard", "Coral Bay", "Cloud Terrace", "Crane Studio",
    "Dune Lantern", "Driftwood Inn", "Dawn Market", "Dusk Harbor", "Dove Garden",
    "Ember Court", "Echo Valley", "Elm Street", "Evening Pier", "East Orchard",
    "Fern Hollow", "Foxglove Farm", "Field Note", "Frost Mill", "Fable House",
    "Gale Point", "Golden Field", "Green Quay", "Grain Loft", "Garden Wall",
    "Harbor Light", "Hazel Row", "Hollow Pines", "Hearth Kitchen", "Haven Walk",
)

/** Invented names whose first wraps to two lines and whose second is cut with an ellipsis. */
private val LONG_NAMES: List<String> = listOf(
    "Aster Vale and the very long invented folder name under which the imaginary songs are kept " +
        "for this picture",
    "A Lantern Hall and the long winding path that keeps going beyond the edge of the picker",
    "Almanac Room",
    "Birch Lane",
    "Beacon Hill",
    "Cedar Park",
    "Dune Lantern",
    "Ember Court",
)

/** Invented names in several scripts so the rail carries several writing-system sections. */
private val SCRIPT_NAMES: List<String> = listOf(
    "Aster Vale", "Lantern Hall", "Salt Garden",
    "Медный Бор", "Тихий Двор", "Белый Сад",
    "Φάρος", "Γαλήνη", "Όρμος",
    "あいさつ集", "ヴィオラ曲", "漢字の庭", "夜明けの図書館",
    "한국 정원", "가나 초원",
    "حديقة القمر",
    "גן ירח",
)

/** One picture condition. */
private data class PictureCondition(
    val name: String,
    val widthDp: Int,
    val heightDp: Int,
    val dark: Boolean = false,
    val fontScale: Float = 1f,
    val rtl: Boolean = false,
    val names: List<String> = BASE_NAMES,
    val current: String? = null,
    val scrollDp: Float? = null,
)

/** Every condition the report compares. */
private val CONDITIONS: List<PictureCondition> = listOf(
    PictureCondition("base-light-phone-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP),
    PictureCondition("base-dark-phone-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, dark = true),
    PictureCondition("base-light-phone-200", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, fontScale = 2f),
    PictureCondition("base-dark-phone-200", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, dark = true, fontScale = 2f),
    PictureCondition("base-light-narrow-100", NARROW_WIDTH_DP, NARROW_HEIGHT_DP),
    PictureCondition("base-dark-narrow-100", NARROW_WIDTH_DP, NARROW_HEIGHT_DP, dark = true),
    PictureCondition("base-light-narrow-200", NARROW_WIDTH_DP, NARROW_HEIGHT_DP, fontScale = 2f),
    PictureCondition("base-dark-narrow-200", NARROW_WIDTH_DP, NARROW_HEIGHT_DP, dark = true, fontScale = 2f),
    PictureCondition("base-light-wide-100", WIDE_WIDTH_DP, WIDE_HEIGHT_DP),
    PictureCondition("base-dark-wide-100", WIDE_WIDTH_DP, WIDE_HEIGHT_DP, dark = true),
    PictureCondition("base-light-wide-200", WIDE_WIDTH_DP, WIDE_HEIGHT_DP, fontScale = 2f),
    PictureCondition("base-dark-wide-200", WIDE_WIDTH_DP, WIDE_HEIGHT_DP, dark = true, fontScale = 2f),
    PictureCondition("base-light-phone-rtl-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, rtl = true),
    PictureCondition("base-dark-phone-rtl-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, dark = true, rtl = true),
    PictureCondition("base-light-narrow-rtl-100", NARROW_WIDTH_DP, NARROW_HEIGHT_DP, rtl = true),
    PictureCondition("base-light-wide-rtl-100", WIDE_WIDTH_DP, WIDE_HEIGHT_DP, rtl = true),
    PictureCondition("long-light-phone-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, names = LONG_NAMES),
    PictureCondition("long-dark-phone-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, dark = true, names = LONG_NAMES),
    PictureCondition("long-light-phone-200", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, fontScale = 2f, names = LONG_NAMES),
    PictureCondition("long-light-narrow-100", NARROW_WIDTH_DP, NARROW_HEIGHT_DP, names = LONG_NAMES),
    PictureCondition("long-light-narrow-200", NARROW_WIDTH_DP, NARROW_HEIGHT_DP, fontScale = 2f, names = LONG_NAMES),
    PictureCondition("long-light-phone-rtl-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, rtl = true, names = LONG_NAMES),
    PictureCondition("long-light-wide-100", WIDE_WIDTH_DP, WIDE_HEIGHT_DP, names = LONG_NAMES),
    PictureCondition("current-light-phone-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, current = "Cedar Park"),
    PictureCondition("current-dark-phone-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, dark = true, current = "Cedar Park"),
    PictureCondition("current-light-phone-200", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, fontScale = 2f, current = "Cedar Park"),
    PictureCondition("current-light-narrow-100", NARROW_WIDTH_DP, NARROW_HEIGHT_DP, current = "Cedar Park"),
    PictureCondition("current-light-wide-100", WIDE_WIDTH_DP, WIDE_HEIGHT_DP, current = "Cedar Park"),
    PictureCondition("current-light-phone-rtl-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, rtl = true, current = "Cedar Park"),
    PictureCondition("scripts-light-phone-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, names = SCRIPT_NAMES),
    PictureCondition("scripts-dark-phone-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, dark = true, names = SCRIPT_NAMES),
    PictureCondition("scripts-light-phone-200", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, fontScale = 2f, names = SCRIPT_NAMES),
    PictureCondition("scripts-light-narrow-100", NARROW_WIDTH_DP, NARROW_HEIGHT_DP, names = SCRIPT_NAMES),
    PictureCondition("scripts-light-narrow-200", NARROW_WIDTH_DP, NARROW_HEIGHT_DP, fontScale = 2f, names = SCRIPT_NAMES),
    PictureCondition("scripts-light-phone-rtl-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, rtl = true, names = SCRIPT_NAMES),
    PictureCondition("scripts-light-wide-100", WIDE_WIDTH_DP, WIDE_HEIGHT_DP, names = SCRIPT_NAMES),
    PictureCondition("scroll-light-phone-middle-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, scrollDp = MIDDLE_SCROLL_DP),
    PictureCondition("scroll-light-phone-end-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, scrollDp = END_SCROLL_DP),
    PictureCondition("scroll-dark-phone-middle-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, dark = true, scrollDp = MIDDLE_SCROLL_DP),
    PictureCondition("scroll-light-narrow-middle-100", NARROW_WIDTH_DP, NARROW_HEIGHT_DP, scrollDp = MIDDLE_SCROLL_DP),
    PictureCondition("scroll-light-narrow-end-100", NARROW_WIDTH_DP, NARROW_HEIGHT_DP, scrollDp = END_SCROLL_DP),
    PictureCondition("scroll-light-phone-middle-200", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, fontScale = 2f, scrollDp = MIDDLE_SCROLL_DP),
    PictureCondition("scroll-light-phone-end-200", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, fontScale = 2f, scrollDp = END_SCROLL_DP),
    PictureCondition("scroll-light-wide-middle-100", WIDE_WIDTH_DP, WIDE_HEIGHT_DP, scrollDp = MIDDLE_SCROLL_DP),
    PictureCondition("scroll-light-wide-end-100", WIDE_WIDTH_DP, WIDE_HEIGHT_DP, scrollDp = END_SCROLL_DP),
    PictureCondition("scroll-light-phone-rtl-middle-100", PHONE_WIDTH_DP, PHONE_HEIGHT_DP, rtl = true, scrollDp = MIDDLE_SCROLL_DP),
)

/** Draws the folder picker in every condition and saves its pixels and drawn bounds. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w851dp-h891dp-xxhdpi")
class FolderListPicturesShotsTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private fun outputFolder(): File {
        val folder: String = System.getenv(SHOTS_FOLDER_VARIABLE).orEmpty()
        assumeTrue("$SHOTS_FOLDER_VARIABLE is not set", folder.isNotEmpty())
        return File(folder).apply { mkdirs() }
    }

    private fun outputPrefix(): String = System.getenv(SHOTS_PREFIX_VARIABLE) ?: "shot"

    private fun nightConfiguration(context: Context): Configuration =
        Configuration(context.resources.configuration).apply {
            uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or Configuration.UI_MODE_NIGHT_YES
        }

    private fun jsonEscape(text: String): String =
        text.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n")

    private fun collect(node: SemanticsNode, out: MutableList<SemanticsNode>) {
        out.add(node)
        for (child in node.children) collect(child, out)
    }

    private fun dumpNodes(condition: PictureCondition, out: File) {
        val nodes = mutableListOf<SemanticsNode>()
        collect(composeTestRule.onRoot(useUnmergedTree = true).fetchSemanticsNode(), nodes)
        val parts = nodes.map { node ->
            val desc = node.config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString("|").orEmpty()
            val text = node.config.getOrNull(SemanticsProperties.Text)?.joinToString("|") { it.text }.orEmpty()
            val role = node.config.getOrNull(SemanticsProperties.Role)?.toString().orEmpty()
            val selected = node.config.getOrNull(SemanticsProperties.Selected)?.toString().orEmpty()
            val heading = node.config.contains(SemanticsProperties.Heading).toString()
            val itemIndex = node.config.getOrNull(SemanticsProperties.CollectionItemInfo)?.rowIndex
            val b = node.boundsInRoot
            "{\"desc\":\"${jsonEscape(desc)}\",\"text\":\"${jsonEscape(text)}\",\"role\":\"$role\"," +
                "\"selected\":\"$selected\",\"heading\":$heading,\"itemIndex\":${itemIndex ?: -1}," +
                "\"left\":${b.left},\"top\":${b.top},\"right\":${b.right},\"bottom\":${b.bottom}}"
        }
        out.appendText(
            "{\"name\":\"${condition.name}\",\"widthDp\":${condition.widthDp}," +
                "\"heightDp\":${condition.heightDp},\"fontScale\":${condition.fontScale}," +
                "\"rtl\":${condition.rtl},\"dark\":${condition.dark}," +
                "\"nodes\":[${parts.joinToString(",")}]}\n",
        )
    }

    @Test
    fun pictures() {
        val folder = outputFolder()
        val prefix = outputPrefix()
        val nodesFile = File(folder, "$prefix-nodes.jsonl")
        nodesFile.writeText("")
        val context: Context = ApplicationProvider.getApplicationContext()
        // The activity window is wide and tall enough for every condition, so a wide stage is not centred outside it.
        var condition by mutableStateOf(CONDITIONS.first())
        composeTestRule.setContent {
            val configuration = if (condition.dark) nightConfiguration(context) else context.resources.configuration
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalConfiguration provides configuration,
                LocalDensity provides Density(inherited.density, condition.fontScale),
                LocalLayoutDirection provides if (condition.rtl) LayoutDirection.Rtl else LayoutDirection.Ltr,
            ) {
                playerTheme {
                    key(condition.name) {
                        Box(
                            modifier = Modifier
                                .requiredSize(condition.widthDp.dp, condition.heightDp.dp)
                                .background(MaterialTheme.colorScheme.surface)
                                .testTag(STAGE_TAG),
                        ) {
                            val sections: List<RailSection> = railFor(condition.names)
                            folderPickerPane(
                                sections = sections,
                                currentFolder = condition.current,
                                onSelectFolder = { },
                                modifier = Modifier.requiredSize(condition.widthDp.dp, condition.heightDp.dp),
                            )
                        }
                    }
                }
            }
        }
        for (item in CONDITIONS) {
            composeTestRule.runOnIdle { condition = item }
            composeTestRule.waitForIdle()
            val scrollDp = item.scrollDp
            if (scrollDp != null) {
                val px = scrollDp * composeTestRule.density.density
                composeTestRule.onNode(hasScrollToIndexAction())
                    .performSemanticsAction(SemanticsActions.ScrollBy) { scroll -> scroll(0f, px) }
                composeTestRule.waitForIdle()
            }
            File(folder, "$prefix-${item.name}.png").outputStream().use { out ->
                composeTestRule.onNodeWithTag(STAGE_TAG, useUnmergedTree = true)
                    .captureToImage()
                    .asAndroidBitmap()
                    .compress(Bitmap.CompressFormat.PNG, 100, out)
            }
            dumpNodes(item, nodesFile)
        }
    }
}
