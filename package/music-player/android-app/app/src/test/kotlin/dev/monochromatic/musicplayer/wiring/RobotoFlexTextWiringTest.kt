// Wiring cases of Roboto Flex (D218): every Material text role draws in the shared font at its own optical size,
// a chosen folder, the playing song's title and the playing Search result turn bold by the grade without changing a
// letter's width or a line break, a script the font lacks keeps its line breaks and height while its song plays, a
// line that mixes scripts keeps the height of a Latin-only line, and the clocks keep their width as the digits change.

// What:     `package ...wiring` places these Robolectric Compose tests beside the other rendered app tests.
// Why:      The cases render the real folder picker, Search page, track list and transport deck with native graphics.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.Typography
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.PixelMap
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.LocalPlayingIndex
import dev.monochromatic.musicplayer.TemplateEditorActions
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.core.SEARCH_FIELD_LABEL
import dev.monochromatic.musicplayer.core.SearchHighlight
import dev.monochromatic.musicplayer.core.SearchResult
import dev.monochromatic.musicplayer.core.SearchResultKind
import dev.monochromatic.musicplayer.core.SearchState
import dev.monochromatic.musicplayer.core.TemplateEditorEdit
import dev.monochromatic.musicplayer.core.TemplateEditorState
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackRowModel
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import dev.monochromatic.musicplayer.listNameStyle
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.searchPage
import dev.monochromatic.musicplayer.trackListPane
import dev.monochromatic.musicplayer.templateEditor
import dev.monochromatic.musicplayer.transportDeck
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Invented sample text whose width differs between the system font and Roboto Flex. */
private const val SAMPLE_TEXT: String = "Invoiced 89 Hamburgefonstiv"

/** Invented folder name used as the current folder and as a search result's context. */
private const val FOLDER_NAME: String = "Aster Vale"

/** Second invented folder name so the picker has another target. */
private const val OTHER_FOLDER: String = "Another folder"

/** Invented song title that fits one line in a list row. */
private const val SONG_TITLE: String = "Hamburgefonstiv"

/** Invented long Arabic title, written right to left, that needs two lines in a list row. */
private const val LONG_ARABIC: String =
    "عنوان أغنية خيالي طويل جدا يحتاج إلى أكثر من سطرين لكي تظهر كل كلماته على الشاشة " +
        "وتستمر الكلمات الطويلة في السطور حتى تحتاج إلى أكثر من سطرين كاملين"

/** Invented long Japanese title that needs two lines in a list row. */
private const val LONG_JAPANESE: String =
    "夜明けの向こう側にある長い名前の曲を想像して作ったとても長い架空のタイトルです" +
        "そして長い夜が明けて新しい朝が来るまでこの曲は静かに流れ続けるでしょう"

/** Invented long Hebrew title, written right to left, that needs two lines in a list row. */
private const val LONG_HEBREW: String =
    "שם שיר דמיוני ארוך מאוד שצריך יותר משתי שורות כדי שכל המילים יופיעו על המסך " +
        "והמילים הארוכות ממשיכות בשורות עד שנדרשות יותר משתי שורות שלמות"

/** Invented title that mixes Latin and Japanese glyphs on one line. */
private const val MIXED_TITLE: String = "Invoiced 89 夜明けの向こう側にある長い名前の曲"

/** Invented Latin-only song title used as the line-height comparator for other scripts. */
private const val LATIN_ROW_TITLE: String = "Invoiced 89 song"

/** Invented body text whose Slint width was measured at the default text size. */
private const val SLINT_SAMPLE_TEXT: String = "42% done"

/** Invented Latin name with an accented middle match, so the letters after the match and their width are tested. */
private const val LATIN_ACCENTED_NAME: String = "Clé Émilie Chanson"

/** Invented Cyrillic name with a middle match, so a script Roboto Flex carries is checked beside Latin. */
private const val CYRILLIC_NAME: String = "Мой Иван Жар"

/** Invented Greek name with a middle match, so a third Roboto Flex script is checked. */
private const val GREEK_NAME: String = "Νέο Γάμμα Λόγος"

/** Invented Japanese name with a middle match, a script Roboto Flex lacks and the platform font draws. */
private const val JAPANESE_NAME: String = "夜明けの向こう側 曲名"

/**
 * Width Slint draws [SLINT_SAMPLE_TEXT] at 14 px, the 100 percent row of the 2026-12-31 text-width report,
 * in logical pixels.
 */
private const val SLINT_BODY_MEDIUM_WIDTH_PX: Int = 64

/** Valid editor template whose caret can sit in either argument of its tf call. */
private const val HELP_SIGNATURE_TEMPLATE: String = "\$tf(60, m:ss)\$"

/** Caret offset in [HELP_SIGNATURE_TEMPLATE] inside the seconds value, showing tf's seconds help. */
private const val HELP_SECONDS_CARET: Int = 5

/** Caret offset in [HELP_SIGNATURE_TEMPLATE] inside tf's format argument, showing its format help. */
private const val HELP_FORMAT_CARET: Int = 9

/** Empty editor actions: the rendered case only reads the drawn help. */
private val HELP_SIGNATURE_ACTIONS: TemplateEditorActions = TemplateEditorActions(
    onEdit = { },
    onFocusChanged = { },
    onInsertField = { },
    onReset = { },
    onBack = { },
)

/** Font weights the app asks of Material theme roles and list names. */
private val WEIGHTS: List<FontWeight> = listOf(
    FontWeight.Normal,
    FontWeight.Medium,
    FontWeight.SemiBold,
    FontWeight.Bold,
)

/** The fifteen Material text role names, in the order the typography exposes them. */
private val ROLE_NAMES: List<String> = listOf(
    "displayLarge",
    "displayMedium",
    "displaySmall",
    "headlineLarge",
    "headlineMedium",
    "headlineSmall",
    "titleLarge",
    "titleMedium",
    "titleSmall",
    "bodyLarge",
    "bodyMedium",
    "bodySmall",
    "labelLarge",
    "labelMedium",
    "labelSmall",
)

/** Returns every Material text role with its style, so one case covers the whole type ramp. */
private fun appRoleStyles(typography: Typography): List<Pair<String, TextStyle>> = listOf(
    "displayLarge" to typography.displayLarge,
    "displayMedium" to typography.displayMedium,
    "displaySmall" to typography.displaySmall,
    "headlineLarge" to typography.headlineLarge,
    "headlineMedium" to typography.headlineMedium,
    "headlineSmall" to typography.headlineSmall,
    "titleLarge" to typography.titleLarge,
    "titleMedium" to typography.titleMedium,
    "titleSmall" to typography.titleSmall,
    "bodyLarge" to typography.bodyLarge,
    "bodyMedium" to typography.bodyMedium,
    "bodySmall" to typography.bodySmall,
    "labelLarge" to typography.labelLarge,
    "labelMedium" to typography.labelMedium,
    "labelSmall" to typography.labelSmall,
)

/** Returns every Material text role, plain and emphasised, so one case covers the whole type ramp. */
private fun everyRoleStyle(typography: Typography): List<Pair<String, TextStyle>> = appRoleStyles(typography) + listOf(
    "displayLargeEmphasized" to typography.displayLargeEmphasized,
    "displayMediumEmphasized" to typography.displayMediumEmphasized,
    "displaySmallEmphasized" to typography.displaySmallEmphasized,
    "headlineLargeEmphasized" to typography.headlineLargeEmphasized,
    "headlineMediumEmphasized" to typography.headlineMediumEmphasized,
    "headlineSmallEmphasized" to typography.headlineSmallEmphasized,
    "titleLargeEmphasized" to typography.titleLargeEmphasized,
    "titleMediumEmphasized" to typography.titleMediumEmphasized,
    "titleSmallEmphasized" to typography.titleSmallEmphasized,
    "bodyLargeEmphasized" to typography.bodyLargeEmphasized,
    "bodyMediumEmphasized" to typography.bodyMediumEmphasized,
    "bodySmallEmphasized" to typography.bodySmallEmphasized,
    "labelLargeEmphasized" to typography.labelLargeEmphasized,
    "labelMediumEmphasized" to typography.labelMediumEmphasized,
    "labelSmallEmphasized" to typography.labelSmallEmphasized,
)

/** Finds the shared Roboto Flex file above the directory Gradle starts the test JVM in. */
private fun sharedFontFile(): File {
    val fontPath = "package/font/roboto-flex/android-res/font/roboto_flex.ttf"
    var dir: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
    while (dir != null) {
        val file = File(dir, fontPath)
        if (file.isFile) {
            return file
        }
        dir = dir.parentFile
    }
    error("$fontPath was not found above ${System.getProperty("user.dir")}")
}

/** Returns a family of shared Roboto Flex at [fontSize] and [grade], the reference the app must draw with. */
private fun referenceFamily(fontSize: TextUnit, grade: Int = 0): FontFamily =
    FontFamily(
        WEIGHTS.map { weight ->
            Font(
                sharedFontFile(),
                weight,
                FontStyle.Normal,
                FontVariation.Settings(
                    FontVariation.weight(weight.weight),
                    FontVariation.grade(grade),
                    FontVariation.opticalSizing(fontSize),
                ),
            )
        },
    )

/** Reads the drawn text layout of one Compose semantics node. */
private fun layoutOfNode(node: SemanticsNode): TextLayoutResult {
    val results: MutableList<TextLayoutResult> = mutableListOf()
    val action = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
        ?: error("node has no text layout result action")
    require(action.invoke(results)) { "text layout result action refused" }
    return results.single()
}

/** Returns the line end offsets, which are the line breaks of the drawn paragraph. */
private fun lineEnds(layout: TextLayoutResult): List<Int> =
    (0 until layout.lineCount).map { line -> layout.getLineEnd(line) }

/** Returns the left edge of every character's drawn box, so a width change in one span moves later characters. */
private fun characterLefts(layout: TextLayoutResult): List<Float> =
    (0 until layout.layoutInput.text.length).map { offset -> layout.getBoundingBox(offset).left }

/** Returns the context line that holds the same match as the title of [name]. */
private fun searchContextFor(name: String): String = "P$name"

/** Returns the highlight range of [query] inside [text], or an empty list when it does not match. */
private fun highlightsFor(text: String, query: String): List<SearchHighlight> {
    val start = text.indexOf(query, ignoreCase = true)
    return if (query.isNotEmpty() && start >= 0) {
        listOf(SearchHighlight(start, start + query.length))
    } else {
        emptyList()
    }
}

/** Returns the one invented result for [query] in [name] and its context, with each middle match highlighted. */
private fun searchResultFor(name: String, query: String, index: Int): SearchResult {
    val context = searchContextFor(name)
    return SearchResult(
        kind = SearchResultKind.TRACK,
        name = name,
        parentContext = context,
        indexInLibrary = index,
        folderName = null,
        tier = 0,
        nameHighlights = highlightsFor(name, query),
        parentHighlights = highlightsFor(context, query),
    )
}

/** Counts dark pixels of the drawn node, which shows how heavy its letters are. */
private fun inkPixels(node: SemanticsNodeInteraction): Int {
    val pixels = node.captureToImage().toPixelMap()
    var dark = 0
    for (y in 0 until pixels.height) {
        for (x in 0 until pixels.width) {
            val color = pixels[x, y]
            val luminance = (color.red + color.green + color.blue) / 3f
            if (luminance < 0.5f) {
                dark += 1
            }
        }
    }
    return dark
}

/** Returns the first and last columns of a drawn line that hold dark letter pixels. */
private fun inkColumnSpan(pixels: PixelMap): IntRange {
    /** Columns that have at least one dark pixel. */
    val columns: MutableList<Int> = mutableListOf()
    for (x in 0 until pixels.width) {
        for (y in 0 until pixels.height) {
            val color = pixels[x, y]
            /** Mean channel value of this pixel, below which it counts as ink. */
            val luminance = (color.red + color.green + color.blue) / 3f
            if (luminance < 0.5f) {
                columns.add(x)
                break
            }
        }
    }
    require(columns.isNotEmpty()) { "the drawn line has no dark pixels" }
    return columns.first()..columns.last()
}

/** One invented track row carrying [title]. */
private fun rowEntry(index: Int, title: String): TrackListEntry =
    TrackListEntry.RowEntry(
        TrackRowModel(
            indexInLibrary = index,
            title = title,
            supportingLine = "mp3",
            isCurrent = false,
        ),
    )

/** Renders the real player surfaces under Robolectric with native graphics. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class RobotoFlexTextWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Returns the interaction of the one drawn text node that carries [text]. */
    private fun textNode(text: String, substring: Boolean = false): SemanticsNodeInteraction =
        composeTestRule.onAllNodes(hasText(text, substring = substring), useUnmergedTree = true).onFirst()

    /** Returns the layout of the one drawn text node that carries [text]. */
    private fun layoutOfText(text: String, substring: Boolean = false): TextLayoutResult =
        layoutOfNode(textNode(text, substring).fetchSemanticsNode())

    /** Every Material text role and list name style the app draws with takes zero letter spacing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun noStyleOfTheAppAddsLetterSpacing() {
        /** Styles captured from the running theme, each with its role name. */
        val styles: MutableList<Pair<String, TextStyle>> = mutableListOf()
        composeTestRule.setContent {
            playerTheme {
                styles.clear()
                styles.addAll(everyRoleStyle(MaterialTheme.typography))
                styles.add("listNamePlain" to listNameStyle(emphasised = false))
                styles.add("listNameEmphasised" to listNameStyle(emphasised = true))
            }
        }
        composeTestRule.waitForIdle()
        /** Roles that add letter spacing, which would widen the drawn text beyond Slint's width. */
        val spaced: List<Pair<String, TextStyle>> = styles.filter { (_, style) ->
            style.letterSpacing != TextUnit.Unspecified && style.letterSpacing.value != 0f
        }
        assertTrue("styles with letter spacing: ${spaced.map { (name, _) -> name }}", spaced.isEmpty())
    }

    /** Drawn body text has the width Slint gives the same words at the same text size. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w800dp-h1600dp-mdpi")
    fun drawnBodyTextIsAsWideAsSlint() {
        composeTestRule.setContent {
            playerTheme {
                Text(
                    text = SLINT_SAMPLE_TEXT,
                    style = MaterialTheme.typography.bodyMedium,
                    modifier = Modifier.testTag("slint-sample"),
                )
            }
        }
        composeTestRule.waitForIdle()
        /** Layout of the drawn sample in the app's body medium style. */
        val layout: TextLayoutResult = layoutOfNode(
            composeTestRule.onNodeWithTag("slint-sample", useUnmergedTree = true).fetchSemanticsNode(),
        )
        assertEquals("drawn body text width in logical pixels", SLINT_BODY_MEDIUM_WIDTH_PX, layout.size.width)
    }

    /** Every Material text role draws in Roboto Flex at an optical size equal to its own text size. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w2000dp-h4000dp-mdpi")
    fun everyTextRoleDrawsInRobotoFlexAtItsOwnOpticalSize() {
        composeTestRule.setContent {
            playerTheme {
                Column {
                    appRoleStyles(MaterialTheme.typography).forEach { (name, style) ->
                        Text(
                            text = SAMPLE_TEXT,
                            style = style,
                            modifier = Modifier.testTag("app-$name"),
                        )
                        Text(
                            text = SAMPLE_TEXT,
                            style = style.copy(fontFamily = referenceFamily(style.fontSize)),
                            modifier = Modifier.testTag("ref-$name"),
                        )
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        for (name in ROLE_NAMES) {
            val app = layoutOfNode(
                composeTestRule.onNodeWithTag("app-$name", useUnmergedTree = true).fetchSemanticsNode(),
            )
            val reference = layoutOfNode(
                composeTestRule.onNodeWithTag("ref-$name", useUnmergedTree = true).fetchSemanticsNode(),
            )
            assertEquals("$name width in Roboto Flex at its own text size", reference.size.width, app.size.width)
            assertEquals("$name height in Roboto Flex at its own text size", reference.size.height, app.size.height)
        }
    }

    /** Making a folder current turns its name bold without moving its letters or its line breaks. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aChosenFolderTurnsBoldWithoutChangingItsWidthOrLineBreak() {
        val current = mutableStateOf<String?>(null)
        composeTestRule.setContent {
            playerTheme {
                Box(modifier = Modifier.size(411.dp, 640.dp)) {
                    folderPickerPane(
                        sections = railFor(listOf(FOLDER_NAME, OTHER_FOLDER)),
                        currentFolder = current.value,
                        onSelectFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        val before = layoutOfText(FOLDER_NAME)
        val beforeEnds: List<Int> = lineEnds(before)
        val beforeInk: Int = inkPixels(textNode(FOLDER_NAME))
        composeTestRule.runOnIdle { current.value = FOLDER_NAME }
        composeTestRule.waitForIdle()
        val after = layoutOfText(FOLDER_NAME)
        assertEquals("chosen folder name width", before.size.width, after.size.width)
        assertEquals("chosen folder name height", before.size.height, after.size.height)
        assertEquals("chosen folder name line breaks", beforeEnds, lineEnds(after))
        val afterInk: Int = inkPixels(textNode(FOLDER_NAME))
        assertTrue("chosen folder name draws heavier: before=$beforeInk after=$afterInk", afterInk > beforeInk)
    }

    /** Making a Search result current turns its name bold without moving its letters or its line breaks. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aPlayingSearchResultTurnsBoldWithoutChangingItsWidthOrLineBreak() {
        val result = SearchResult(
            kind = SearchResultKind.TRACK,
            name = SONG_TITLE,
            parentContext = FOLDER_NAME,
            indexInLibrary = 1000,
            folderName = FOLDER_NAME,
            tier = 0,
            nameHighlights = emptyList(),
            parentHighlights = emptyList(),
        )
        val current = mutableStateOf<Int?>(null)
        composeTestRule.setContent {
            playerTheme {
                searchPage(
                    creaseWidthPx = null,
                    state = SearchState.Results(items = listOf(result), truncated = false),
                    query = "invoiced",
                    onQueryChange = { },
                    onBack = { },
                    onClear = { },
                    onOpenResult = { },
                    currentTrackIndex = current.value,
                    deck = { Box(modifier = Modifier) },
                )
            }
        }
        composeTestRule.waitForIdle()
        val before = layoutOfText(SONG_TITLE)
        val beforeEnds: List<Int> = lineEnds(before)
        val beforeInk: Int = inkPixels(textNode(SONG_TITLE))
        composeTestRule.runOnIdle { current.value = 1000 }
        composeTestRule.waitForIdle()
        val after = layoutOfText(SONG_TITLE)
        assertEquals("playing Search result name width", before.size.width, after.size.width)
        assertEquals("playing Search result name height", before.size.height, after.size.height)
        assertEquals("playing Search result name line breaks", beforeEnds, lineEnds(after))
        val afterInk: Int = inkPixels(textNode(SONG_TITLE))
        assertTrue("playing Search result name draws heavier: before=$beforeInk after=$afterInk", afterInk > beforeInk)
    }

    /** The help signature grades the argument around the caret without moving any letter of the line. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theHelpSignatureGradesTheArgumentWithoutMovingTheLine() {
        /** The editor state whose caret moves between the two arguments of tf. */
        val state = mutableStateOf(
            TemplateEditorState.initial(emptyList()).withFocus(true).withEdit(
                TemplateEditorEdit(
                    text = HELP_SIGNATURE_TEMPLATE,
                    selectionStart = HELP_SECONDS_CARET,
                    selectionEnd = HELP_SECONDS_CARET,
                ),
            ),
        )
        composeTestRule.setContent {
            playerTheme {
                Box(modifier = Modifier.size(411.dp, 891.dp)) {
                    templateEditor(state = state.value, actions = HELP_SIGNATURE_ACTIONS, fold = flatCrease())
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Help around the seconds argument. */
        val secondsHelp = state.value.help ?: error("the caret inside the first argument shows tf help")
        assertEquals("seconds", secondsHelp.parameter)
        /** Drawn row of the signature with its plain spoken name. */
        val secondsNode = composeTestRule.onNodeWithContentDescription(secondsHelp.signature, useUnmergedTree = true)
        /** Pixels of the signatures drawn with the seconds argument graded. */
        val secondsPixels = secondsNode.captureToImage().toPixelMap()
        /** First and last inked columns of the signature with seconds graded. */
        val secondsSpan = inkColumnSpan(secondsPixels)
        composeTestRule.runOnIdle {
            state.value = state.value.withEdit(
                TemplateEditorEdit(
                    text = HELP_SIGNATURE_TEMPLATE,
                    selectionStart = HELP_FORMAT_CARET,
                    selectionEnd = HELP_FORMAT_CARET,
                ),
            )
        }
        composeTestRule.waitForIdle()
        /** Help around the format argument. */
        val formatHelp = state.value.help ?: error("the caret inside the second argument shows tf help")
        assertEquals("format", formatHelp.parameter)
        assertEquals("the same signature names both arguments", secondsHelp.signature, formatHelp.signature)
        /** Drawn row of the signature with its plain spoken name. */
        val formatNode = composeTestRule.onNodeWithContentDescription(formatHelp.signature, useUnmergedTree = true)
        /** Pixels of the signatures drawn with the format argument graded. */
        val formatPixels = formatNode.captureToImage().toPixelMap()
        /** First and last inked columns of the signature with format graded. */
        val formatSpan = inkColumnSpan(formatPixels)
        assertEquals("the signature row width", secondsPixels.width, formatPixels.width)
        assertEquals("the signature row height", secondsPixels.height, formatPixels.height)
        assertEquals("the signature starts at the same column", secondsSpan.first, formatSpan.first)
        assertEquals("the signature ends at the same column", secondsSpan.last, formatSpan.last)
        /** Pixels whose colour changes when the graded argument moves. */
        var movedPixels = 0
        for (y in 0 until secondsPixels.height) {
            for (x in 0 until secondsPixels.width) {
                if (secondsPixels[x, y] != formatPixels[x, y]) {
                    movedPixels += 1
                }
            }
        }
        assertTrue("moving the caret grades a different argument", movedPixels > 0)
    }

    /** A script Roboto Flex lacks keeps its line breaks and height when its song starts; mixed lines keep height. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aPlayingTitleInAScriptRobotoFlexLacksKeepsItsLineBreaksAndHeight() {
        val playing = mutableStateOf<Int?>(null)
        val entries: List<TrackListEntry> = listOf(
            rowEntry(index = 999, title = LATIN_ROW_TITLE),
            rowEntry(index = 1000, title = LONG_ARABIC),
            rowEntry(index = 1001, title = LONG_JAPANESE),
            rowEntry(index = 1002, title = MIXED_TITLE),
            rowEntry(index = 1003, title = LONG_HEBREW),
        )
        composeTestRule.setContent {
            playerTheme {
                CompositionLocalProvider(LocalPlayingIndex provides playing.value) {
                    trackListPane(
                        entries = entries,
                        onPlay = { },
                        onOpenMenu = null,
                        modifier = Modifier.fillMaxSize(),
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Width, line breaks and height of each row title before its song plays. */
        val before = mutableMapOf<String, Pair<TextLayoutResult, List<Int>>>()
        for (title in listOf(LONG_ARABIC, LONG_JAPANESE, MIXED_TITLE, LONG_HEBREW)) {
            val layout = layoutOfText(title)
            before[title] = layout to lineEnds(layout)
        }
        for ((title, index) in listOf(
            LONG_ARABIC to 1000,
            LONG_JAPANESE to 1001,
            MIXED_TITLE to 1002,
            LONG_HEBREW to 1003,
        )) {
            composeTestRule.runOnIdle { playing.value = index }
            composeTestRule.waitForIdle()
            val after = layoutOfText(title)
            val original = requireNotNull(before[title])
            assertEquals("$title width when its song plays", original.first.size.width, after.size.width)
            assertEquals("$title height when its song plays", original.first.size.height, after.size.height)
            assertEquals("$title line breaks when its song plays", original.second, lineEnds(after))
        }
    }

    /** Returns the layout of the one rail cell label [label], found left of the names list's own heading. */
    private fun railLabelLayout(label: String): TextLayoutResult {
        val nodes = composeTestRule.onAllNodes(hasText(label), useUnmergedTree = true).fetchSemanticsNodes()
        val railNode = nodes.minBy { node -> node.boundsInRoot.left }
        return layoutOfNode(railNode)
    }

    /** Types [query] into the Search field one character at a time, checking plain widths and steady letters. */
    private fun assertSearchMatchKeepsWidthAndSuffix(name: String, query: String) {
        val context = searchContextFor(name)
        val keptQuery = mutableStateOf("")
        val state = mutableStateOf<SearchState>(SearchState.EmptyQuery)
        val plainTitleWidth = IntArray(1)
        val plainContextWidth = IntArray(1)
        composeTestRule.setContent {
            playerTheme {
                val measurer = rememberTextMeasurer()
                val plainTitleStyle = listNameStyle(emphasised = false)
                val plainContextStyle = MaterialTheme.typography.bodyMedium
                plainTitleWidth[0] = with(LocalDensity.current) { measurer.measure(name, plainTitleStyle).size.width }
                plainContextWidth[0] = with(LocalDensity.current) {
                    measurer.measure(context, plainContextStyle).size.width
                }
                searchPage(
                    creaseWidthPx = null,
                    state = state.value,
                    query = keptQuery.value,
                    onQueryChange = { text ->
                        keptQuery.value = text
                        state.value = if (text.isEmpty()) {
                            SearchState.EmptyQuery
                        } else {
                            SearchState.Results(items = listOf(searchResultFor(name, text, 1000)), truncated = false)
                        }
                    },
                    onBack = { },
                    onClear = { },
                    onOpenResult = { },
                    currentTrackIndex = null,
                    deck = { Box(modifier = Modifier) },
                )
            }
        }
        composeTestRule.waitForIdle()
        var previousTitleLefts: List<Float>? = null
        var previousContextLefts: List<Float>? = null
        for (end in 1..query.length) {
            composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL)
                .performTextInput(query.substring(end - 1, end))
            composeTestRule.waitForIdle()
            val step = query.substring(0, end)
            val titleLayout = layoutOfText(name)
            val contextLayout = layoutOfText(context)
            assertEquals("$name width with match \"$step\"", plainTitleWidth[0], titleLayout.size.width)
            assertEquals(
                "$context context width with match \"$step\"",
                plainContextWidth[0],
                contextLayout.size.width,
            )
            val titleLefts = characterLefts(titleLayout)
            val contextLefts = characterLefts(contextLayout)
            previousTitleLefts?.let { before ->
                assertEquals("$name letters after the match at \"$step\"", before, titleLefts)
            }
            previousContextLefts?.let { before ->
                assertEquals("$context context letters after the match at \"$step\"", before, contextLefts)
            }
            previousTitleLefts = titleLefts
            previousContextLefts = contextLefts
        }
    }

    /** A match in a Latin accented name keeps the plain width and the letters after it as one types. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSearchMatchInALatinAccentedNameKeepsItsWidth() {
        assertSearchMatchKeepsWidthAndSuffix(LATIN_ACCENTED_NAME, "Émi")
    }

    /** A match in a Cyrillic name keeps the plain width and the letters after it as one types. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSearchMatchInACyrillicNameKeepsItsWidth() {
        assertSearchMatchKeepsWidthAndSuffix(CYRILLIC_NAME, "Ива")
    }

    /** A match in a Greek name keeps the plain width and the letters after it as one types. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSearchMatchInAGreekNameKeepsItsWidth() {
        assertSearchMatchKeepsWidthAndSuffix(GREEK_NAME, "Γάμ")
    }

    /** A match in a Japanese name keeps the plain width where the platform fallback draws it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSearchMatchInAJapaneseNameKeepsItsWidth() {
        assertSearchMatchKeepsWidthAndSuffix(JAPANESE_NAME, "向こ")
    }

    /** Making a rail cell current turns its label bold by grade without moving its letters in any script. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aChosenRailCellTurnsBoldWithoutChangingItsWidth() {
        val names = listOf("Øystein", "нан", "Γάμμα")
        val labels = listOf("Ø", "Н", "Γ")
        val current = mutableStateOf<String?>(null)
        composeTestRule.setContent {
            playerTheme {
                Box(modifier = Modifier.size(411.dp, 891.dp)) {
                    folderPickerPane(
                        sections = railFor(names),
                        currentFolder = current.value,
                        onSelectFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        for ((name, label) in names.zip(labels)) {
            val plain = railLabelLayout(label)
            val plainLefts = characterLefts(plain)
            assertEquals("$label plain rail label keeps weight 400", FontWeight.Normal, plain.layoutInput.style.fontWeight)
            composeTestRule.runOnIdle { current.value = name }
            composeTestRule.waitForIdle()
            val chosen = railLabelLayout(label)
            assertEquals("$label chosen rail label width", plain.size.width, chosen.size.width)
            assertEquals("$label chosen rail label letters", plainLefts, characterLefts(chosen))
            assertEquals("$label chosen rail label keeps weight 400", FontWeight.Normal, chosen.layoutInput.style.fontWeight)
            assertTrue(
                "$label chosen rail label takes the graded family",
                plain.layoutInput.style.fontFamily != chosen.layoutInput.style.fontFamily,
            )
            composeTestRule.runOnIdle { current.value = null }
            composeTestRule.waitForIdle()
        }
    }

    /** The clocks keep their width as the digits change, because Roboto Flex gives every digit one width. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theClocksKeepTheirWidthWhileTheSongRuns() {
        val position = mutableStateOf(0.0)
        val duration = mutableStateOf(100.0)
        val probe = IntArray(3)
        composeTestRule.setContent {
            playerTheme {
                val measurer = rememberTextMeasurer()
                val density = LocalDensity.current
                val style = MaterialTheme.typography.labelMedium
                /** The style drawing the shared Roboto Flex at this role's text size. */
                val flexStyle = style.copy(fontFamily = referenceFamily(style.fontSize))
                /** The same role in the platform's sans-serif font, the one the app drew with before Roboto Flex. */
                val systemStyle = style.copy(fontFamily = FontFamily.SansSerif)
                probe[0] = with(density) { measurer.measure("0:00", flexStyle).size.width }
                probe[1] = with(density) { measurer.measure(SAMPLE_TEXT, flexStyle).size.width }
                probe[2] = with(density) { measurer.measure(SAMPLE_TEXT, systemStyle).size.width }
                transportDeck(
                    model = TransportDeckModel(
                        title = SONG_TITLE,
                        subtitle = "1 of 2 mp3",
                        positionSec = position.value,
                        durationSec = duration.value,
                        playing = true,
                        mode = PlaybackMode.IN_ORDER,
                        shuffleFolderLabel = FOLDER_NAME,
                    ),
                    actions = TransportDeckActions(
                        onSeek = { },
                        onPrevious = { },
                        onTogglePlay = { },
                        onNext = { },
                        onSelectMode = { },
                    ),
                    modifier = Modifier.fillMaxSize(),
                )
            }
        }
        composeTestRule.waitForIdle()
        val widths = mutableListOf<Int>()
        val bounds = mutableListOf<Float>()
        for ((seconds, label) in listOf(0.0 to "0:00", 11.0 to "0:11", 38.0 to "0:38", 59.0 to "0:59")) {
            composeTestRule.runOnIdle { position.value = seconds }
            composeTestRule.waitForIdle()
            val layout = layoutOfText(label)
            widths += layout.size.width
            val box = textNode(label).getUnclippedBoundsInRoot()
            bounds += box.left.value
            bounds += box.right.value
        }
        assertEquals("every elapsed clock has the same width: $widths", 1, widths.distinct().size)
        assertEquals(
            "the elapsed clock stays at the same edges",
            2,
            bounds.distinct().size,
        )
        /** Widths of the total clock for durations of equal digit count. */
        val totalWidths = mutableListOf<Int>()
        for ((seconds, label) in listOf(100.0 to "1:40", 260.0 to "4:20", 599.0 to "9:59")) {
            composeTestRule.runOnIdle { duration.value = seconds }
            composeTestRule.waitForIdle()
            totalWidths += layoutOfText(label).size.width
        }
        assertEquals(
            "every total clock of equal digit count has the same width: $totalWidths",
            1,
            totalWidths.distinct().size,
        )
        assertTrue(
            "the probe tells Roboto Flex from the system font: ${probe[1]} and ${probe[2]}",
            probe[1] != probe[2],
        )
        assertEquals("the elapsed clock draws in Roboto Flex with equal-width digits", probe[0], widths.first())
    }
}
