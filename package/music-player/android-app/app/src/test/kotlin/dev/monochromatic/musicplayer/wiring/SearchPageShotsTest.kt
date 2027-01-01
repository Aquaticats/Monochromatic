// Temporary picture capture of the generated Search page, skipped unless MUSIC_PLAYER_SEARCH_SHOTS names the folder
// the pictures go to. The same conditions draw the hand-written Search page in the old drawing, so the two sets are
// compared pair by pair. The file is removed again before the comparison lands.

package dev.monochromatic.musicplayer.wiring

import android.content.res.Configuration
import android.graphics.Bitmap
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.CompositionLocalProvider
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
import dev.monochromatic.musicplayer.core.CreaseSource
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.SearchHighlight
import dev.monochromatic.musicplayer.core.SearchResult
import dev.monochromatic.musicplayer.core.SearchResultKind
import dev.monochromatic.musicplayer.core.SearchState
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.searchRoute
import java.io.File
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Environment variable naming the folder that receives the pictures. */
private const val SHOTS_FOLDER_VARIABLE: String = "MUSIC_PLAYER_SEARCH_SHOTS"

/** Height in pixels of the invented status bar inset, 24 dp at three pixels per dp. */
private const val SHOTS_STATUS_BAR_PX: Int = 72

/** Height in pixels of the invented keyboard inset, 300 dp at three pixels per dp. */
private const val SHOTS_KEYBOARD_PX: Int = 900

/** A window report with no fold, so the capture reads no platform tracker. */
private val FLAT_CREASE: CreaseState = CreaseState(
    present = false,
    reportedWidthPx = 0f,
    fold = null,
    source = CreaseSource.FOLDING_FEATURE,
    tabletopBand = null,
    horizontalFold = null,
)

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

/** Draws the generated Search page in the named states. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class SearchPageShotsTest {
    /** Hosts each rendered page. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Root view of the composition, which receives the invented window insets. */
    private var rootView: View? = null

    /** The folder the run named for pictures, or null when this run asked for none. */
    private fun shotsFolder(): File? = System.getenv(SHOTS_FOLDER_VARIABLE)?.let { folder ->
        File(folder).apply { mkdirs() }
    }

    /** Writes the root image as a PNG file under the shots folder. */
    private fun capture(name: String) {
        val folder = shotsFolder() ?: return
        File(folder, "new-$name.png").outputStream().use { out ->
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
                    .setInsets(WindowInsetsCompat.Type.statusBars(), Insets.of(0, SHOTS_STATUS_BAR_PX, 0, 0))
                    .setInsets(WindowInsetsCompat.Type.ime(), Insets.of(0, 0, 0, keyboardPx))
                    .setVisible(WindowInsetsCompat.Type.ime(), keyboardPx > 0)
                    .build(),
            )
        }
        composeTestRule.waitForIdle()
    }

    /** Draws the generated page for [state] and [query] in the named appearance and waits for its frames. */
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
                        searchRoute(
                            creaseWidthPx = null,
                            state = state,
                            query = query,
                            onQueryChange = { },
                            onBack = { },
                            onClear = { },
                            onOpenResult = { },
                            currentTrackIndex = currentTrackIndex,
                            deck = {
                                Box(
                                    modifier = Modifier.fillMaxWidth().height(120.dp)
                                        .background(MaterialTheme.colorScheme.surfaceVariant),
                                )
                            },
                            modifier = Modifier.fillMaxSize(),
                            isPlaying = isPlaying,
                            complete = complete,
                            folderBrowser = { modifier ->
                                Box(
                                    modifier = modifier.background(MaterialTheme.colorScheme.surfaceVariant),
                                )
                            },
                            fold = FLAT_CREASE,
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

    /** Draws the status page for [state] in the requested appearance and scale. */
    private fun statusPicture(
        name: String,
        state: SearchState,
        query: String,
        dark: Boolean = false,
        textScale: Float = 1f,
        rtl: Boolean = false,
        complete: Boolean = true,
        keyboardPx: Int = 0,
    ) {
        show(
            state = state,
            query = query,
            dark = dark,
            textScale = textScale,
            rtl = rtl,
            complete = complete,
            keyboardPx = keyboardPx,
        )
        capture(name)
    }

    /** Draws the long-name result page in the requested appearance and scale. */
    private fun longPicture(
        name: String,
        dark: Boolean = false,
        textScale: Float = 1f,
        rtl: Boolean = false,
    ) {
        show(
            state = SearchState.Results(
                items = listOf(shotTrack(SEARCH_SHOT_LONG_TITLE, 1000, SEARCH_SHOT_LONG_FOLDER)),
                truncated = false,
            ),
            query = "invented",
            dark = dark,
            textScale = textScale,
            rtl = rtl,
        )
        capture(name)
    }

    @Test
    fun phoneLight100() = resultsPicture("phone-light-100")

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun phoneDark100() = resultsPicture("phone-dark-100", dark = true)

    @Test
    fun phoneLight200() = resultsPicture("phone-light-200", textScale = 2f)

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun phoneDark200() = resultsPicture("phone-dark-200", dark = true, textScale = 2f)

    @Test
    @Config(qualifiers = "w320dp-h640dp-xhdpi")
    fun narrowLight100() = resultsPicture("narrow-light-100")

    @Test
    @Config(qualifiers = "w320dp-h640dp-night-xhdpi")
    fun narrowDark100() = resultsPicture("narrow-dark-100", dark = true)

    @Test
    @Config(qualifiers = "w320dp-h640dp-xhdpi")
    fun narrowLight200() = resultsPicture("narrow-light-200", textScale = 2f)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xhdpi")
    fun wideLight100() = resultsPicture("wide-light-100")

    @Test
    @Config(qualifiers = "w851dp-h700dp-night-xhdpi")
    fun wideDark100() = resultsPicture("wide-dark-100", dark = true)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xhdpi")
    fun wideLight200() = resultsPicture("wide-light-200", textScale = 2f)

    @Test
    fun phoneRtlLight100() = resultsPicture("phone-rtl-light-100", rtl = true)

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun phoneRtlDark100() = resultsPicture("phone-rtl-dark-100", dark = true, rtl = true)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xhdpi")
    fun wideRtlLight100() = resultsPicture("wide-rtl-light-100", rtl = true)

    @Test
    @Config(qualifiers = "w320dp-h640dp-xhdpi")
    fun narrowRtlLight100() = resultsPicture("narrow-rtl-light-100", rtl = true)

    @Test
    fun phoneLightKeyboard() =
        resultsPicture("phone-light-100-keyboard", keyboardPx = SHOTS_KEYBOARD_PX)

    @Test
    fun emptyPhoneLight() =
        statusPicture("phone-light-empty", SearchState.EmptyQuery, query = "")

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun emptyPhoneDark() =
        statusPicture("phone-dark-empty", SearchState.EmptyQuery, query = "", dark = true)

    @Test
    fun emptyPhoneLight200() =
        statusPicture("phone-light-empty-200", SearchState.EmptyQuery, query = "", textScale = 2f)

    @Test
    @Config(qualifiers = "w320dp-h640dp-xhdpi")
    fun emptyNarrowLight() =
        statusPicture("narrow-light-empty", SearchState.EmptyQuery, query = "")

    @Test
    @Config(qualifiers = "w851dp-h700dp-xhdpi")
    fun emptyWideLight() =
        statusPicture("wide-light-empty", SearchState.EmptyQuery, query = "")

    @Test
    fun emptyPhoneRtlLight() =
        statusPicture("phone-rtl-light-empty", SearchState.EmptyQuery, query = "", rtl = true)

    @Test
    fun emptyPhoneLightKeyboard() =
        statusPicture("phone-light-empty-keyboard", SearchState.EmptyQuery, query = "",
            keyboardPx = SHOTS_KEYBOARD_PX)

    @Test
    fun noMatchPhoneLight() =
        statusPicture("phone-light-nomatch", SearchState.NoMatch(query = "zzq"), query = "zzq")

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun noMatchPhoneDark() =
        statusPicture("phone-dark-nomatch", SearchState.NoMatch(query = "zzq"), query = "zzq", dark = true)

    @Test
    fun noMatchPhoneLight200() =
        statusPicture("phone-light-nomatch-200", SearchState.NoMatch(query = "zzq"), query = "zzq", textScale = 2f)

    @Test
    @Config(qualifiers = "w320dp-h640dp-xhdpi")
    fun noMatchNarrowLight() =
        statusPicture("narrow-light-nomatch", SearchState.NoMatch(query = "zzq"), query = "zzq")

    @Test
    @Config(qualifiers = "w851dp-h700dp-xhdpi")
    fun noMatchWideLight() =
        statusPicture("wide-light-nomatch", SearchState.NoMatch(query = "zzq"), query = "zzq")

    @Test
    fun noMatchPhoneRtlLight() =
        statusPicture("phone-rtl-light-nomatch", SearchState.NoMatch(query = "zzq"), query = "zzq", rtl = true)

    @Test
    fun scanningPhoneLight() =
        statusPicture("phone-light-scanning", SearchState.NoMatch(query = "zzq"), query = "zzq", complete = false)

    @Test
    @Config(qualifiers = "w320dp-h640dp-xhdpi")
    fun scanningNarrowLight() =
        statusPicture("narrow-light-scanning", SearchState.NoMatch(query = "zzq"), query = "zzq", complete = false)

    @Test
    @Config(qualifiers = "w851dp-h700dp-xhdpi")
    fun scanningWideLight() =
        statusPicture("wide-light-scanning", SearchState.NoMatch(query = "zzq"), query = "zzq", complete = false)

    @Test
    fun longPhoneLight() = longPicture("phone-light-long")

    @Test
    @Config(qualifiers = "w411dp-h891dp-night-xhdpi")
    fun longPhoneDark() = longPicture("phone-dark-long", dark = true)

    @Test
    fun longPhoneLight200() = longPicture("phone-light-long-200", textScale = 2f)

    @Test
    @Config(qualifiers = "w320dp-h640dp-xhdpi")
    fun longNarrowLight() = longPicture("narrow-light-long")

    @Test
    @Config(qualifiers = "w851dp-h700dp-xhdpi")
    fun longWideLight() = longPicture("wide-light-long")

    @Test
    fun longPhoneRtlLight() = longPicture("phone-rtl-light-long", rtl = true)
}
