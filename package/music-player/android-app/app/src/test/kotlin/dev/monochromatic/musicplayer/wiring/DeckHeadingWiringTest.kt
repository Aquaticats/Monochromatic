// Reproduce issue 7020 by reading the folder, slash and track ink in the player panel of the generated window.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import dev.monochromatic.musicplayer.toComposeColor
import kotlin.math.abs
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import androidx.compose.ui.unit.width
import dev.monochromatic.musicplayer.FALLBACK_BASELINE_PALETTE
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.LocalThemePalette
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.theme.RoleSet
import dev.monochromatic.musicplayer.theme.Srgb8
import dev.monochromatic.musicplayer.theme.ThemePalette
import dev.monochromatic.musicplayer.theme.fromRgbInt
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Width in dp of the reporting phone whose turning line items the case draws. */
private const val PHONE_WIDTH_DP: Int = 486

/** Height in dp of the reporting phone. */
private const val PHONE_HEIGHT_DP: Int = 1080

/** Rounded-up width of a 1080 px screen at the reporting Pixel's 356 dpi. */
private const val PHONE = "w" + PHONE_WIDTH_DP + "dp-h" + PHONE_HEIGHT_DP + "dp-mdpi"

/** Short, single-line name in the report. */
private const val FOLDER = "Music"

/** A short title that previously had two empty lines beneath the visible letters. */
private const val SHORT = "01 Snow"

/** A mixed-script name that still needs an ellipsis at two lines. */
private const val LONG = "02 Through the Night 【春の光】 Galaxy Ensemble 光あふれる空の下で " +
    "(Festival performance with the Astral Orchestra)"

/** A folder drawn with the platform CJK fallback font. */
private const val CJK = "花譜"

/** The system text scale from the report and the scales on either side. */
private val SCALES = listOf(1.3f, 1.5f, 2f)

/** Android minimum size of each separate button. */
private val TARGET = 48.dp

/** Magenta role used to pick the heading's ink out of the drawn pixels. */
private val MAGENTA: Srgb8 = Srgb8.fromRgbInt(0xFF00FF)

/** Roles with black deck and magenta text so ink tests ignore the background and button hit areas. */
private val HEADING_ROLES: RoleSet = FALLBACK_BASELINE_PALETTE.light.let { role ->
    RoleSet(
        canvas = role.canvas,
        deck = Srgb8.fromRgbInt(0),
        currentRow = role.currentRow,
        surfaceHigh = role.surfaceHigh,
        onSurface = MAGENTA,
        onSurfaceVariant = MAGENTA,
        outline = role.outline,
        outlineVariant = role.outlineVariant,
        primary = role.primary,
        onPrimary = role.onPrimary,
        secondaryContainer = role.secondaryContainer,
        secondaryContainerHovered = role.secondaryContainerHovered,
        secondaryContainerPressed = role.secondaryContainerPressed,
        onSecondaryContainer = MAGENTA,
        matchFill = role.matchFill,
        error = role.error,
        errorContainer = role.errorContainer,
        onErrorContainer = role.onErrorContainer,
    )
}

/** Both schemes use the ink roles of the heading test. */
private val HEADING_PALETTE: ThemePalette = ThemePalette(dark = HEADING_ROLES, light = HEADING_ROLES)

/** Renders the player panel of the generated window with the two reveal actions enabled. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = PHONE)
class DeckHeadingWiringTest {
    /** The test uses the Android font engine and native drawing. */
    @get:Rule
    val compose = createComposeRule()

    /** Controller over a fake engine, whose playing song the panel names. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** The player's configuration follows Android's text setting. */
    private val scale = mutableStateOf(SCALES.first())

    /** Counts the libraries opened so each one gets fresh URIs. */
    private var songSerial: Int = 0

    /** Density the test window reported inside composition. */
    private var seenDensity: Float = 0f

    /** Container size the test window reported inside composition, in dp. */
    private var seenContainer: String = ""

    /** Opens a one-song library whose folder and title are [folder] and [title], playing that song. */
    private fun setSong(folder: String, title: String) {
        songSerial += 1
        controller.openLibrary(
            listOf(
                Track(
                    uri = "content://invented/heading/$songSerial",
                    displayPath = "$folder/$title.mp3",
                ),
                // A second top-level folder keeps the library's common root empty, so $folder stays the page label.
                Track(
                    uri = "content://invented/heading/elsewhere/$songSerial",
                    displayPath = "Elsewhere/Dummy.mp3",
                ),
            ),
        )
        controller.playIndex(0)
    }

    /** Color only the relevant text, so the ink test ignores the background and button hit areas. */
    private fun show() {
        setSong(FOLDER, SHORT)
        compose.setContent {
            /** Density the test window uses before it applies the scale under test. */
            val base = LocalDensity.current
            seenDensity = base.density
            seenContainer = androidx.compose.ui.platform.LocalWindowInfo.current.containerDpSize.toString()
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(base.density, scale.value),
                ) {
                    Box(modifier = Modifier.requiredSize(width = PHONE_WIDTH_DP.dp, height = PHONE_HEIGHT_DP.dp)) {
                        playerHost(
                            controller = controller,
                            feedback = FeedbackHostState(),
                            onChooseFolder = { },
                        )
                    }
                }
            }
        }
        compose.waitForIdle()
        compose.mainClock.advanceTimeBy(1_000L)
        compose.waitForIdle()
    }

    /** Opens a two-folder library and shows [browsingFolder] while [playingFolder] plays. */
    private fun showTwoFolders(browsingFolder: String, playingFolder: String) {
        controller.openLibrary(
            listOf(
                Track(uri = "content://invented/heading/browse", displayPath = "$browsingFolder/Browse 01.mp3"),
                Track(uri = "content://invented/heading/play", displayPath = "$playingFolder/$SHORT.mp3"),
            ),
        )
        controller.playIndex(1)
        controller.selectPage(controller.uiState.pageLabels.indexOf(browsingFolder))
        compose.setContent {
            /** Density the test window uses before it applies the scale under test. */
            val base = LocalDensity.current
            seenDensity = base.density
            seenContainer = androidx.compose.ui.platform.LocalWindowInfo.current.containerDpSize.toString()
            playerTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(base.density, scale.value),
                ) {
                    Box(modifier = Modifier.requiredSize(width = PHONE_WIDTH_DP.dp, height = PHONE_HEIGHT_DP.dp)) {
                        playerHost(
                            controller = controller,
                            feedback = FeedbackHostState(),
                            onChooseFolder = { },
                        )
                    }
                }
            }
        }
        compose.waitForIdle()
        compose.mainClock.advanceTimeBy(1_000L)
        compose.waitForIdle()
    }

    /** Deck background colour of the default light palette. */
    private val deckBackground: Color = FALLBACK_BASELINE_PALETTE.light.deck.toComposeColor()

    /** True when a drawn pixel differs from the deck background and is opaque enough to be ink. */
    private fun isInk(color: Color): Boolean {
        /** Sum of channel differences from the deck background. */
        val distance: Float = abs(color.red - deckBackground.red) +
            abs(color.green - deckBackground.green) +
            abs(color.blue - deckBackground.blue)
        return color.alpha > 0.5f && distance > 0.1f
    }

    /** Matches a node inside one of the window's player panels. */
    private fun inDeck(): androidx.compose.ui.test.SemanticsMatcher = hasAnyAncestor(hasTestTag("deck"))

    /** The placed node interactions whose tag is [tag] inside the player panel. */
    private fun placedWithTag(tag: String): List<SemanticsNodeInteraction> {
        val all = compose.onAllNodes(hasTestTag(tag) and inDeck(), useUnmergedTree = true)
        val nodes = all.fetchSemanticsNodes()
        return nodes.indices.filter { index -> nodes[index].layoutInfo.isPlaced }.map { index -> all[index] }
    }

    /** The visible line interactions of the folder or title column under [roleTag]. */
    private fun linesOf(roleTag: String): List<SemanticsNodeInteraction> {
        val all = compose.onAllNodes(
            (hasTestTag("first") or hasTestTag("second-line")) and hasAnyAncestor(hasTestTag(roleTag)),
            useUnmergedTree = true,
        )
        val nodes = all.fetchSemanticsNodes()
        return nodes.indices
            .filter { index -> nodes[index].layoutInfo.isPlaced }
            .map { index -> all[index] }
            .sortedBy { interaction -> interaction.fetchSemanticsNode().boundsInRoot.top }
    }

    /** The drawn ink rectangle of one line or separator, in window pixels. */
    private fun inkBounds(node: SemanticsNodeInteraction): IntRect {
        val placed: SemanticsNode = node.fetchSemanticsNode()
        val origin = placed.boundsInRoot
        val pixels = node.captureToImage().toPixelMap()
        var left = pixels.width
        var right = -1
        var top = pixels.height
        var bottom = -1
        for (y in 0 until pixels.height) {
            for (x in 0 until pixels.width) {
                if (!isInk(pixels[x, y])) continue
                left = minOf(left, x)
                right = maxOf(right, x)
                top = minOf(top, y)
                bottom = maxOf(bottom, y)
            }
        }
        assertTrue("line at $origin must be painted", left <= right && top <= bottom)
        return IntRect(
            origin.left.toInt() + left,
            origin.top.toInt() + top,
            origin.left.toInt() + right + 1,
            origin.top.toInt() + bottom + 1,
        )
    }

    /** The ink rectangle of the one line or separator node carrying [tag]. */
    private fun inkOfTag(tag: String): IntRect {
        /** The placed node carrying the tag. */
        val node = placedWithTag(tag).single()
        try {
            return inkBounds(node)
        } catch (error: AssertionError) {
            /** Bounds of the root semantics node. */
            val root = compose.onRoot(useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            /** Bounds of each placed deck root. */
            val decks = compose.onAllNodes(hasTestTag("deck"), useUnmergedTree = true).fetchSemanticsNodes()
                .map { placed -> placed.boundsInRoot to placed.size to placed.layoutInfo.isPlaced }
            /** Bounds of the heading pieces for a readable failure. */
            val pieces = listOf("folder-text", "sep-text", "title-text").map { piece ->
                val all = compose.onAllNodes(hasTestTag(piece), useUnmergedTree = true).fetchSemanticsNodes()
                piece to all.map { placed -> placed.boundsInRoot to placed.size }
            }
            throw AssertionError("$tag node=${node.fetchSemanticsNode().boundsInRoot} size=${node.fetchSemanticsNode().size} root=$root decks=$decks pieces=$pieces seenDensity=$seenDensity seenContainer=$seenContainer ruleDensity=${compose.density.density}: ${error.message}")
        }
    }

    /** The middle row of all drawn ink in the node carrying [tag]. */
    private fun inkCenterY(tag: String): Float {
        val bounds = inkOfTag(tag)
        return (bounds.top + bounds.bottom) / 2f
    }

    /** The visible ink rectangles for the folder or title column, one per line. */
    private fun visibleInkOf(roleTag: String): List<IntRect> = linesOf(roleTag).map { line -> inkBounds(line) }

    /** The content descriptions Android gives the placed screen-reader node labelled [label]. */
    private fun spokenDescriptionOf(label: String): List<String> = compose
        .onAllNodes(hasContentDescription(label, substring = true) and inDeck(), useUnmergedTree = true)
        .fetchSemanticsNodes()
        .single { node -> node.layoutInfo.isPlaced }
        .config[SemanticsProperties.ContentDescription]

    /** The placed node interaction labelled [label]. */
    private fun placedButton(label: String): SemanticsNodeInteraction {
        val all = compose.onAllNodes(hasContentDescription(label, substring = true) and inDeck(), useUnmergedTree = true)
        val nodes = all.fetchSemanticsNodes()
        val index = nodes.indexOfFirst { node -> node.layoutInfo.isPlaced }
        assertTrue("a placed node says $label", index >= 0)
        return all[index]
    }

    /** Opens a one-song library and waits for the window to show it. */
    private fun showSong(folder: String, title: String) {
        compose.runOnIdle { setSong(folder, title) }
        compose.waitForIdle()
    }

    /** Changes the open folder of the two-folder library, keeping the playing song. */
    private fun browse(folder: String) {
        compose.runOnIdle { controller.selectPage(controller.uiState.pageLabels.indexOf(folder)) }
        compose.waitForIdle()
    }

    /** The space for wrapping belongs to the row, never below a single line of text. */
    @Test
    fun visibleFolderAndTrackStayCenteredOnTheSeparator() {
        show()
        for (fontScale in SCALES) {
            compose.runOnIdle { scale.value = fontScale }
            for ((folder, title) in listOf(FOLDER to SHORT, FOLDER to LONG, LONG to SHORT)) {
                showSong(folder, title)
                val slash = inkCenterY("sep-text")
                // Latin and Japanese glyphs differ in their natural ascenders and descenders.
                val tolerance = with(compose.density) { 4.dp.toPx() }
                assertEquals("folder ink at $fontScale", slash, inkCenterY("folder-text"), tolerance)
                assertEquals("title ink at $fontScale", slash, inkCenterY("title-text"), tolerance)
            }
        }
    }

    /** Compact, scaled typography keeps the folder and title on one line or two, with their full names spoken. */
    @Test
    fun aLongNameWrapsOnceAtEverySizeAndStaysClearOfTheSubtitle() {
        show()
        for (fontScale in SCALES) {
            compose.runOnIdle { scale.value = fontScale }
            showSong(FOLDER, SHORT)
            val shortLines: List<SemanticsNodeInteraction> = linesOf("title-text")
            assertEquals("short title lines at $fontScale", 1, shortLines.size)
            val shortHeight = placedWithTag("title-text").single().getUnclippedBoundsInRoot().height
            showSong(FOLDER, LONG)
            val longLines: List<SemanticsNodeInteraction> = linesOf("title-text")
            assertEquals("visible title lines at $fontScale", 2, longLines.size)
            val longRoot = placedWithTag("title-text").single().getUnclippedBoundsInRoot()
            assertTrue("two lines grow the column at $fontScale", longRoot.height > shortHeight)
            val firstLine = longLines[0].getUnclippedBoundsInRoot()
            val secondLine = longLines[1].getUnclippedBoundsInRoot()
            assertTrue("the first title line stands above the second at $fontScale", firstLine.top < secondLine.top)
            val deckBounds = compose.firstOnScreen(hasOneTagOf(DECK_TAGS))!!.getUnclippedBoundsInRoot()
            val deckLeftPx = deckBounds.left.value * compose.density.density
            val deckRightPx = deckBounds.right.value * compose.density.density
            for (line in longLines) {
                val ink: IntRect = inkBounds(line)
                assertTrue("every title line paints ink at $fontScale", ink.right > ink.left && ink.bottom > ink.top)
                assertTrue(
                    "title ink stays inside the deck at $fontScale: $ink outside $deckLeftPx..$deckRightPx",
                    ink.left >= deckLeftPx && ink.right <= deckRightPx,
                )
            }
            val titleButton: List<String> = spokenDescriptionOf("Show playing track")
            assertTrue(
                "TalkBack hears the whole long title at $fontScale",
                titleButton.any { text -> text.contains(LONG) },
            )
            val subtitleTop: Float = placedWithTag("subtitle-text").single().getUnclippedBoundsInRoot().top.value
            assertTrue(
                "the subtitle stays below a wrapped title at $fontScale: $subtitleTop < ${longRoot.bottom.value}",
                subtitleTop >= longRoot.bottom.value - 1f,
            )
        }
    }

    /** Clicks reveal different things, and a track without a directory has no slash or stray folder action. */
    @Test
    fun revealTargetsStayIndependentAndKeepTheFullNames() {
        show()
        for (fontScale in SCALES) {
            compose.runOnIdle { scale.value = fontScale }
            showSong(FOLDER, LONG)
            val folderButton = placedButton("Show folder of playing track")
            val titleButton = placedButton("Show playing track")
            val folderBounds = folderButton.getUnclippedBoundsInRoot()
            val titleBounds = titleButton.getUnclippedBoundsInRoot()
            assertTrue("folder target is tall enough at $fontScale", folderBounds.height >= TARGET)
            assertTrue("title target is tall enough at $fontScale", titleBounds.height >= TARGET)
            /** Spoken words of the folder target, for a readable failure. */
            val spokenFolder: List<String> = spokenDescriptionOf("Show folder of playing track")
            assertTrue(
                "TalkBack hears the folder name at $fontScale: $spokenFolder",
                spokenFolder.any { text -> text.contains(FOLDER) },
            )
            /** Spoken words of the title target, for a readable failure. */
            val spokenTitle: List<String> = spokenDescriptionOf("Show playing track")
            assertTrue(
                "TalkBack hears the title at $fontScale: $spokenTitle",
                spokenTitle.any { text -> text.contains(LONG) },
            )
            // A tap moves the list to what plays without leaving the folder; the targets keep their own words.
            folderButton.performClick()
            compose.waitForIdle()
            titleButton.performClick()
            compose.waitForIdle()
            assertTrue("the full title stays spoken after the taps", spokenDescriptionOf("Show playing track").any { text -> text.contains(LONG) })
        }
    }

    /** Compare both edges so the test covers a top-anchored host as well as a bottom-anchored deck. */
    private fun verticalSpan(): Pair<Float, Float> {
        val first = placedWithTag("subtitle-text").single().fetchSemanticsNode().boundsInRoot
        val last = compose.onAllNodes(hasContentDescription("Shuffle all folders") and inDeck(), useUnmergedTree = true)
            .fetchSemanticsNodes().single { it.layoutInfo.isPlaced }.boundsInRoot
        return first.top to last.bottom
    }

    /** Browsing names with different scripts must not move the library's lower edge or the deck. */
    @Test
    fun browsingBetweenLatinAndJapaneseKeepsTheDeckStill() {
        showTwoFolders(CJK, FOLDER)
        for (fontScale in SCALES) {
            compose.runOnIdle { scale.value = fontScale }
            for (selected in listOf(PlaybackMode.IN_ORDER, PlaybackMode.SHUFFLE_PAGE)) {
                compose.runOnIdle { controller.setPlaybackMode(selected) }
                browse(FOLDER)
                val latin = verticalSpan()
                browse(CJK)
                val japanese = verticalSpan()
                assertEquals("deck moved at $fontScale in $selected", latin, japanese)
            }
        }
    }
    /** Returns the label-text node inside the shuffle segment whose spoken name is the CJK folder. */
    private fun shuffleLabelNode(): SemanticsNodeInteraction {
        val segment = compose.onAllNodes(hasContentDescription("Shuffle $CJK"), useUnmergedTree = true)
            .fetchSemanticsNodes().single { it.layoutInfo.isPlaced }.boundsInRoot
        val all = compose.onAllNodes(hasTestTag("label-text") and inDeck(), useUnmergedTree = true)
        val nodes = all.fetchSemanticsNodes()
        val index = nodes.indexOfFirst { node ->
            node.layoutInfo.isPlaced && segment.contains(node.boundsInRoot.center)
        }
        assertTrue("the shuffle label node is drawn", index >= 0)
        return all[index]
    }

    /** Fallback glyphs can have different metrics even for identical font sizes. */
    @Test
    fun cjkFolderSharesTheShuffleBaselineWithAndWithoutACheck() {
        showTwoFolders(CJK, FOLDER)
        for (fontScale in SCALES) {
            compose.runOnIdle { scale.value = fontScale }
            val tops = mutableListOf<Int>()
            val bottoms = mutableListOf<Int>()
            for (selected in listOf(PlaybackMode.IN_ORDER, PlaybackMode.SHUFFLE_PAGE)) {
                compose.runOnIdle { controller.setPlaybackMode(selected) }
                compose.waitForIdle()
                val ink = inkBounds(shuffleLabelNode())
                assertTrue("the label paints at $fontScale in $selected", ink.bottom > ink.top)
                tops += ink.top
                bottoms += ink.bottom
            }
            assertEquals("shuffle label shares its top at $fontScale", 1, tops.distinct().size)
            assertEquals("shuffle label shares its baseline at $fontScale", 1, bottoms.distinct().size)
        }
    }

    /** Read the actual magenta glyph mask in window pixels, excluding advances and blank bearings. */
    private fun visibleInk(roleTag: String): List<IntRect> = visibleInkOf(roleTag)

    /** A narrow folder must not donate its unused tap width to just one gap beside the slash. */
    @Test
    fun gapsMatchForShortAndMixedScriptNamesAtEverySize() {
        show()
        val samples = listOf(
            "Sun" to "08 星の降る街 (Over the Moon) Live at Orion Hall, 2026",
            "夜明けのランタン LANTERN ALBUM vol.3" to "05 Tide",
            "summerNightRecordings" to "09_midnightRadioSignal_liveMix_v3",
            "超銀河鉄道 (Cosmic Polaris Express)" to "Air-Chronicle (Star-Canvas) (月見ユメ (Yume Tsukimi) ver.)",
        )
        for (fontScale in listOf(1f, 1.5f, 2f)) {
            compose.runOnIdle { scale.value = fontScale }
            for (sample in samples) {
                showSong(sample.first, sample.second)
                val folder = visibleInk("folder-text")
                val title = visibleInk("title-text")
                val slash = inkOfTag("sep-text")
                val before = slash.left - folder.maxOf { it.right }
                val after = title.minOf { it.left } - slash.right
                val label = "$sample at $fontScale"
                assertTrue("names lost at $label", folder.size in 1..2 && title.size in 1..2)
                assertTrue("overlap at $label", minOf(before, after) > 0)
                // Software rasterization may round a partial-coverage edge differently from the window.
                assertEquals(
                    "slash gaps at $label",
                    before.toFloat(),
                    after.toFloat(),
                    with(compose.density) { 2.dp.toPx() },
                )
                if (fontScale == 1f) {
                    assertTrue(
                        "TalkBack keeps the full title at $label",
                        spokenDescriptionOf("Show playing track").any { text -> text.contains(sample.second) },
                    )
                }
                if (folder.size == 2) {
                    assertEquals("folder starts at $label", folder[0].left.toFloat(), folder[1].left.toFloat(), 1f)
                }
                if (title.size == 2) {
                    assertEquals("title starts at $label", title[0].left.toFloat(), title[1].left.toFloat(), 1f)
                }
            }
        }
    }

    /** The Latin digits in the folder and title must share a baseline despite a Japanese fallback run. */
    @Test
    fun aMixedFolderAndLatinTitleHaveTheSameBaseline() {
        show()
        compose.runOnIdle { scale.value = 1f }
        showSong("夜明けのランタン LANTERN ALBUM vol.3", "05 Tide")
        fun lineTop(tag: String): Float = placedWithTag(tag).single().fetchSemanticsNode().boundsInRoot.top
        assertEquals(lineTop("folder-text"), lineTop("title-text"), 1f)
        assertEquals(lineTop("sep-text"), lineTop("title-text"), 1f)
    }
}
