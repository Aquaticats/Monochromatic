// Temporary capture, timing and accessibility dump of the hand-written Search page before it is replaced by the
// generated one. It writes PNG pictures, the old TalkBack node tree and the opening time into the folder named by
// MUSIC_PLAYER_SEARCH_SHOTS. The file is removed again before the change lands.

package dev.monochromatic.musicplayer.wiring

import android.content.res.Configuration
import android.graphics.Bitmap
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.Surface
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
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import dev.monochromatic.musicplayer.core.SearchHighlight
import dev.monochromatic.musicplayer.core.SearchResult
import dev.monochromatic.musicplayer.core.SearchResultKind
import dev.monochromatic.musicplayer.core.SearchState
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.searchPage
import java.io.File
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Environment variable naming the folder that receives the pictures, dump and timings. */
private const val SEARCH_SHOTS_FOLDER_VARIABLE: String = "MUSIC_PLAYER_SEARCH_SHOTS"

/** Pixels per dp of the xxhdpi qualifiers used by the pictures. */
private const val SEARCH_SHOTS_PX_PER_DP: Float = 3f

/** Height in pixels of the invented status bar inset, 24 dp at three pixels per dp. */
private const val SEARCH_SHOTS_STATUS_BAR_PX: Int = 72

/** Height in pixels of the invented keyboard inset, 300 dp at three pixels per dp. */
private const val SEARCH_SHOTS_KEYBOARD_PX: Int = 900

/** One invented track result. */
private fun shotTrack(
    name: String,
    index: Int,
    parent: String,
    highlights: List<SearchHighlight> = emptyList(),
): SearchResult = SearchResult(
    kind = SearchResultKind.TRACK,
    name = name,
    parentContext = parent,
    indexInLibrary = index,
    folderName = parent.substringBefore('/'),
    tier = 0,
    nameHighlights = highlights,
    parentHighlights = emptyList(),
)

/** One invented folder result. */
private fun shotFolder(name: String): SearchResult = SearchResult(
    kind = SearchResultKind.FOLDER,
    name = name,
    parentContext = null,
    indexInLibrary = null,
    folderName = name,
    tier = 0,
    nameHighlights = emptyList(),
    parentHighlights = emptyList(),
)

/** Three invented results: a folder, one track and the playing track. */
private val SEARCH_SHOT_RESULTS: List<SearchResult> = listOf(
    shotFolder("Lantern Hall"),
    shotTrack("Dune Lantern", 1000, "Aster Vale/Salt Garden", listOf(SearchHighlight(0, 3))),
    shotTrack("Lantern Season", 1001, "Aster Vale", listOf(SearchHighlight(0, 3))),
)

/** Long invented title and folder that need two lines and then an ellipsis. */
private const val SEARCH_SHOT_LONG_TITLE: String =
    "夜明けの向こう側にある長い名前の曲を想像して作ったとても長い架空のタイトルです" +
        "そして長い夜が明けて新しい朝が来るまでこの曲は静かに流れ続けるでしょう"

/** Long invented folder line that needs two lines and then an ellipsis. */
private const val SEARCH_SHOT_LONG_FOLDER: String =
    "Aster Vale and the very long invented folder name under which the imaginary song is kept for this picture"

/** Draws the old Search page in the named states and dumps its TalkBack tree and opening time. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class SearchOldPageCaptureTest {
    /** Hosts each rendered page. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Root view of the composition, which receives the invented window insets. */
    private var rootView: View? = null

    /** The folder the run named for pictures, dump and timings, or null when this run asked for none. */
    private fun shotsFolder(): File? = System.getenv(SEARCH_SHOTS_FOLDER_VARIABLE)?.let { folder ->
        File(folder).apply { mkdirs() }
    }

    /** Writes the root image as a PNG file under the shots folder. */
    private fun capture(name: String) {
        val folder = shotsFolder() ?: return
        File(folder, "$name.png").outputStream().use { out ->
            composeTestRule.onRoot().captureToImage().asAndroidBitmap()
                .compress(Bitmap.CompressFormat.PNG, 100, out)
        }
    }

    /** Dispatches invented status bar and keyboard insets to the composition and waits for the frames. */
    private fun insets(keyboardPx: Int = 0) {
        val view = rootView ?: return
        composeTestRule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                view,
                WindowInsetsCompat.Builder()
                    .setInsets(WindowInsetsCompat.Type.statusBars(), Insets.of(0, SEARCH_SHOTS_STATUS_BAR_PX, 0, 0))
                    .setInsets(WindowInsetsCompat.Type.ime(), Insets.of(0, 0, 0, keyboardPx))
                    .setVisible(WindowInsetsCompat.Type.ime(), keyboardPx > 0)
                    .build(),
            )
        }
        composeTestRule.waitForIdle()
    }

    /** Draws the old page for [state] and [query] in the named appearance and waits for its frames. */
    private fun show(
        state: SearchState,
        query: String,
        dark: Boolean = false,
        textScale: Float = 1f,
        rtl: Boolean = false,
        currentTrackIndex: Int? = null,
        isPlaying: Boolean? = null,
        complete: Boolean = true,
        keyboardPx: Int = 0,
    ) {
        composeTestRule.setContent {
            rootView = LocalView.current
            val configuration = Configuration(LocalConfiguration.current).apply {
                uiMode = (uiMode and Configuration.UI_MODE_NIGHT_MASK.inv()) or
                    if (dark) Configuration.UI_MODE_NIGHT_YES else Configuration.UI_MODE_NIGHT_NO
            }
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalConfiguration provides configuration,
                LocalDensity provides Density(inherited.density, textScale),
                LocalLayoutDirection provides if (rtl) LayoutDirection.Rtl else LayoutDirection.Ltr,
            ) {
                playerTheme {
                    Surface(modifier = Modifier.fillMaxSize()) {
                        searchPage(
                            creaseWidthPx = null,
                            state = state,
                            query = query,
                            onQueryChange = { },
                            onBack = { },
                            onClear = { },
                            onOpenResult = { },
                            currentTrackIndex = currentTrackIndex,
                            deck = { Box(modifier = Modifier.fillMaxWidth().height(120.dp)) },
                            isPlaying = isPlaying,
                            complete = complete,
                            folderBrowser = { modifier ->
                                folderPickerPane(
                                    sections = railFor(listOf("Aster Vale", "Lantern Hall", "Salt Garden")),
                                    currentFolder = "Aster Vale",
                                    onSelectFolder = { },
                                    modifier = modifier,
                                )
                            },
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        insets(keyboardPx = keyboardPx)
    }

    /** Draws the results page with the playing track marked in the requested appearance and scale. */
    private fun resultsPicture(
        name: String,
        dark: Boolean = false,
        textScale: Float = 1f,
        rtl: Boolean = false,
        keyboardPx: Int = 0,
    ) {
        show(
            state = SearchState.Results(items = SEARCH_SHOT_RESULTS, truncated = false),
            query = "lan",
            dark = dark,
            textScale = textScale,
            rtl = rtl,
            currentTrackIndex = 1001,
            isPlaying = true,
            keyboardPx = keyboardPx,
        )
        capture(name)
    }

    @Test
    @Config(qualifiers = "w411dp-h891dp-xhdpi")
    fun narrowLight() = resultsPicture("old-narrow-light-100")

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun narrowDark() = resultsPicture("old-narrow-dark-100", dark = true)

    @Test
    fun narrowLightTwoHundred() = resultsPicture("old-narrow-light-200", textScale = 2f)

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun narrowDarkTwoHundred() = resultsPicture("old-narrow-dark-200", dark = true, textScale = 2f)

    @Test
    fun narrowRtl() = resultsPicture("old-narrow-rtl-light-100", rtl = true)

    @Test
    fun narrowLightKeyboard() = resultsPicture("old-narrow-light-100-keyboard", keyboardPx = SEARCH_SHOTS_KEYBOARD_PX)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xhdpi")
    fun wideLight() = resultsPicture("old-wide-light-100")

    @Test
    @Config(qualifiers = "w851dp-h700dp-night-xhdpi")
    fun wideDark() = resultsPicture("old-wide-dark-100", dark = true)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xhdpi")
    fun wideLightTwoHundred() = resultsPicture("old-wide-light-200", textScale = 2f)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xhdpi")
    fun wideRtl() = resultsPicture("old-wide-rtl-light-100", rtl = true)

    @Test
    fun emptyPrompt() {
        show(state = SearchState.EmptyQuery, query = "")
        capture("old-narrow-empty-light-100")
    }

    @Test
    fun noMatch() {
        show(state = SearchState.NoMatch(query = "zzq"), query = "zzq")
        capture("old-narrow-nomatch-light-100")
    }

    @Test
    fun scanningNoMatch() {
        show(state = SearchState.NoMatch(query = "zzq"), query = "zzq", complete = false)
        capture("old-narrow-scanning-light-100")
    }

    @Test
    fun longName() {
        show(
            state = SearchState.Results(
                items = listOf(shotTrack(SEARCH_SHOT_LONG_TITLE, 1000, SEARCH_SHOT_LONG_FOLDER)),
                truncated = false,
            ),
            query = "invented",
        )
        capture("old-narrow-light-long")
    }

    @Test
    fun talkBackDump() {
        val folder = shotsFolder() ?: return
        show(
            state = SearchState.Results(items = SEARCH_SHOT_RESULTS, truncated = false),
            query = "lan",
            currentTrackIndex = 1001,
            isPlaying = true,
        )
        val view = rootView ?: return
        val lines: MutableList<String> = mutableListOf()
        for (node in talkBackNodes(view)) {
            val info = node.info
            val actions = info.actionList.joinToString(separator = ";") { action ->
                "${action.id}${if (action.label != null) ":${action.label}" else ""}"
            }
            lines += "id=${node.id}" +
                " class=${info.className}" +
                " text=${info.text}" +
                " description=${info.contentDescription}" +
                " state=${info.stateDescription}" +
                " editable=${info.isEditable}" +
                " selected=${info.isSelected}" +
                " checkable=${info.isCheckable}" +
                " focused=${info.isFocused}" +
                " actions=[$actions]" +
                " collection=${info.collectionInfo}" +
                " item=${info.collectionItemInfo}"
        }
        File(folder, "old-talkback.txt").writeText(lines.joinToString(separator = "\n", postfix = "\n"))
    }

    @Test
    fun openingTime() {
        val folder = shotsFolder() ?: return
        var mounted by mutableStateOf(false)
        var generation by mutableStateOf(0)
        composeTestRule.setContent {
            playerTheme {
                if (mounted) {
                    key(generation) {
                        searchPage(
                            creaseWidthPx = null,
                            state = SearchState.Results(items = SEARCH_SHOT_RESULTS, truncated = false),
                            query = "lan",
                            onQueryChange = { },
                            onBack = { },
                            onClear = { },
                            onOpenResult = { },
                            currentTrackIndex = 1001,
                            deck = { },
                            isPlaying = true,
                            complete = true,
                        )
                    }
                }
            }
        }
        val times: MutableList<Long> = mutableListOf()
        repeat(3) {
            composeTestRule.runOnIdle { mounted = false }
            composeTestRule.waitForIdle()
            composeTestRule.runOnIdle {
                generation += 1
                mounted = true
            }
            val started = System.nanoTime()
            composeTestRule.waitForIdle()
            times += System.nanoTime() - started
        }
        File(folder, "old-opening-times.txt").writeText(times.joinToString(separator = "\n", postfix = "\n"))
    }
}
