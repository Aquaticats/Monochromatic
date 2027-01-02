// Wiring cases of Roboto Flex (D218): every Material text role draws in the shared font at its own optical size,
// a chosen folder and the playing song's title turn bold by the grade without changing a letter's width or a line
// break, a script the font lacks keeps its line breaks and height while its song plays, a line that mixes scripts
// keeps the height of a Latin-only line, and the clocks keep their width as the digits change. The generated Search
// page's result text is checked by the desktop Slint tests and the picture comparison.

// What:     `package ...wiring` places these Robolectric Compose tests beside the other rendered app tests.
// Why:      The cases render the real folder picker, track list and transport deck with native graphics.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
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
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInputSelection
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.font.createFontFamilyResolver
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.width
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.LocalPlayingIndex
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateEditorEdit
import dev.monochromatic.musicplayer.core.TemplateEditorState
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrackListEntry
import dev.monochromatic.musicplayer.core.TrackRowModel
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.listNameStyle
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.trackListPane
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Longer than the pause between two questions of the window to the engine. */
private const val ENGINE_POLL_MS: Long = 250

/** Invented sample text whose width differs between the system font and Roboto Flex. */
private const val SAMPLE_TEXT: String = "Invoiced 89 Hamburgefonstiv"

/** Invented folder name used as the current folder and as a search result's context. */
private const val FOLDER_NAME: String = "Aster Vale"

/** Second invented folder name so the picker has another target. */
private const val OTHER_FOLDER: String = "Another folder"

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

/**
 * Asserts that every letter of [drawn] stands where Roboto Flex puts it at the same text size.
 *
 * The same words in a monospace font have to stand elsewhere, or the comparison could not tell the fonts apart.
 */
private fun assertDrawnInRobotoFlex(drawn: TextLayoutResult) {
    /** What the drawn text was laid out with: its words, style, room and density. */
    val input = drawn.layoutInput
    /** Lays the same words out again in a font of the test's choice. */
    val measurer = TextMeasurer(
        defaultFontFamilyResolver = createFontFamilyResolver(ApplicationProvider.getApplicationContext<Context>()),
        defaultDensity = input.density,
        defaultLayoutDirection = input.layoutDirection,
    )
    /** Left edges of the same letters drawn in [family]. */
    fun leftsIn(family: FontFamily): List<Float> = characterLefts(
        measurer.measure(
            text = input.text,
            style = input.style.copy(fontFamily = family),
            constraints = input.constraints,
        ),
    )
    /** Left edges of the letters as Roboto Flex draws them. */
    val expected: List<Float> = leftsIn(referenceFamily(input.style.fontSize))
    assertTrue("a monospace font puts the letters elsewhere", expected != leftsIn(FontFamily.Monospace))
    assertEquals("letters of \"${input.text}\" in Roboto Flex", expected, characterLefts(drawn))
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

    /** Application context whose stored templates the host reads. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Matches the folder name [name] drawn inside the folder picker, not its title in the header. */
    private fun folderNameMatcher(name: String): SemanticsMatcher =
        hasText(name) and hasAnyAncestor(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** Returns the interaction of the folder name [name] drawn in the folder picker. */
    private fun folderNameNode(name: String): SemanticsNodeInteraction =
        composeTestRule.onNode(folderNameMatcher(name), useUnmergedTree = true)

    /** Returns the layout of the folder name [name] drawn in the folder picker. */
    private fun layoutOfFolderName(name: String): TextLayoutResult =
        layoutOfNode(folderNameNode(name).fetchSemanticsNode())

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
        /** Controller over a test engine, whose library holds both invented folders. */
        val controller = PlayerController(ReportingAudioEngine())
        controller.openLibrary(
            listOf(
                Track(uri = "content://invented/aster/0", displayPath = "$FOLDER_NAME/${titleOf(0)}.mp3"),
                Track(uri = "content://invented/other/1", displayPath = "$OTHER_FOLDER/${titleOf(1)}.mp3"),
            ),
        )
        /** Page of the invented other folder, which stands current before the picker opens. */
        val otherPage: Int = controller.uiState.pageLabels.indexOf(OTHER_FOLDER)
        assertTrue("the library has the other folder", otherPage >= 0)
        controller.selectPage(otherPage)
        composeTestRule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription(OTHER_FOLDER)).performClick()
        composeTestRule.waitForIdle()
        val before = layoutOfFolderName(FOLDER_NAME)
        val beforeEnds: List<Int> = lineEnds(before)
        val beforeInk: Int = inkPixels(folderNameNode(FOLDER_NAME))
        folderNameNode(FOLDER_NAME).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription(FOLDER_NAME)).performClick()
        composeTestRule.waitForIdle()
        val after = layoutOfFolderName(FOLDER_NAME)
        assertEquals("chosen folder name width", before.size.width, after.size.width)
        assertEquals("chosen folder name height", before.size.height, after.size.height)
        assertEquals("chosen folder name line breaks", beforeEnds, lineEnds(after))
        val afterInk: Int = inkPixels(folderNameNode(FOLDER_NAME))
        assertTrue("chosen folder name draws heavier: before=$beforeInk after=$afterInk", afterInk > beforeInk)
    }

    /** The help signature grades the argument around the caret without moving any letter of the line. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theHelpSignatureGradesTheArgumentWithoutMovingTheLine() {
        /** The editor state whose caret sits in the seconds argument of tf. */
        val secondsState = TemplateEditorState.initial(emptyList()).withFocus(true).withEdit(
            TemplateEditorEdit(
                text = HELP_SIGNATURE_TEMPLATE,
                selectionStart = HELP_SECONDS_CARET,
                selectionEnd = HELP_SECONDS_CARET,
            ),
        )
        /** Help around the seconds argument. */
        val secondsHelp = secondsState.help ?: error("the caret inside the first argument shows tf help")
        assertEquals("seconds", secondsHelp.parameter)
        /** The editor state whose caret sits in the format argument of tf. */
        val formatState = TemplateEditorState.initial(emptyList()).withFocus(true).withEdit(
            TemplateEditorEdit(
                text = HELP_SIGNATURE_TEMPLATE,
                selectionStart = HELP_FORMAT_CARET,
                selectionEnd = HELP_FORMAT_CARET,
            ),
        )
        /** Help around the format argument. */
        val formatHelp = formatState.help ?: error("the caret inside the second argument shows tf help")
        assertEquals("format", formatHelp.parameter)
        assertEquals("the same signature names both arguments", secondsHelp.signature, formatHelp.signature)
        SessionStore.saveTemplate(
            context = context,
            kind = TemplateKind.TRACK_ROWS,
            text = HELP_SIGNATURE_TEMPLATE,
        )
        SessionStore.saveTemplate(
            context = context,
            kind = TemplateKind.PLAYING_TRACK,
            text = TemplateKind.PLAYING_TRACK.defaultTemplate,
        )
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = PlayerController(ReportingAudioEngine()),
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                )
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.openSettings()
        composeTestRule.onNode(
            hasContentDescription("Track rows", substring = true) and hasClickAction(),
            useUnmergedTree = true,
        ).performScrollTo().performClick()
        composeTestRule.waitForIdle()
        /** The template field, which holds the caret inside tf. */
        val field = composeTestRule.onNode(hasSetTextAction())
        assertDrawnInRobotoFlex(layoutOfNode(field.fetchSemanticsNode()))
        field.requestFocus()
        field.performTextInputSelection(TextRange(HELP_SECONDS_CARET))
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasContentDescription(secondsHelp.signature), useUnmergedTree = true)
                .fetchSemanticsNodes().isNotEmpty()
        }
        /** Drawn row of the signature with its plain spoken name. */
        val secondsNode = composeTestRule.onNodeWithContentDescription(secondsHelp.signature, useUnmergedTree = true)
        /** Pixels of the signatures drawn with the seconds argument graded. */
        val secondsPixels = secondsNode.captureToImage().toPixelMap()
        /** First and last inked columns of the signature with seconds graded. */
        val secondsSpan = inkColumnSpan(secondsPixels)
        field.performTextInputSelection(TextRange(HELP_FORMAT_CARET))
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(hasContentDescription(formatHelp.signature), useUnmergedTree = true)
                .fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitForIdle()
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
            // A generated row says one name, so its drawn title is read through its `title-text` tag.
            val layout = composeTestRule.drawnTextLayout("title-text", title)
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
            val after = composeTestRule.drawnTextLayout("title-text", title)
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

    /** Making a rail cell current turns its label bold by grade without moving its letters in any script. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun aChosenRailCellTurnsBoldWithoutChangingItsWidth() {
        val names = listOf("Øystein", "нан", "Γάμμα")
        val labels = listOf("Ø", "Н", "Γ")
        /** Controller over a test engine, whose library holds one folder for each invented name. */
        val controller = PlayerController(ReportingAudioEngine())
        val folders = listOf(FOLDER_NAME) + names
        controller.openLibrary(
            folders.mapIndexed { at, folder ->
                Track(uri = "content://invented/rail/$at", displayPath = "$folder/${titleOf(at)}.mp3")
            },
        )
        /** Page of the invented other folder, which stands current before any rail cell is chosen. */
        val otherPage: Int = controller.uiState.pageLabels.indexOf(FOLDER_NAME)
        assertTrue("the library has the other folder", otherPage >= 0)
        controller.selectPage(otherPage)
        composeTestRule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        for ((name, label) in names.zip(labels)) {
            val plain = railLabelLayout(label)
            val plainLefts = characterLefts(plain)
            assertEquals("$label plain rail label keeps weight 400", FontWeight.Normal, plain.layoutInput.style.fontWeight)
            folderNameNode(name).performClick()
            composeTestRule.waitForIdle()
            val chosen = railLabelLayout(label)
            assertEquals("$label chosen rail label width", plain.size.width, chosen.size.width)
            assertEquals("$label chosen rail label letters", plainLefts, characterLefts(chosen))
            assertEquals("$label chosen rail label keeps weight 400", FontWeight.Normal, chosen.layoutInput.style.fontWeight)
            assertTrue(
                "$label chosen rail label takes the graded family",
                plain.layoutInput.style.fontFamily != chosen.layoutInput.style.fontFamily,
            )
        }
    }

    /** The clocks keep their width as the digits change, because Roboto Flex gives every digit one width. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theClocksKeepTheirWidthWhileTheSongRuns() {
        /** Engine that reports the place in the song and the song's length the case sets. */
        val engine = ReportingAudioEngine()
        /** Controller over that engine, with a song that plays. */
        val controller = PlayerController(engine)
        controller.openLibrary(alpha(count = 2))
        controller.playIndex(0)
        engine.durationSecValue = 100.0
        /** Waits for the window to ask the engine again after the case moved the song on. */
        fun afterTheEngineMoved(change: () -> Unit) {
            composeTestRule.runOnIdle(change)
            composeTestRule.mainClock.advanceTimeBy(ENGINE_POLL_MS)
            composeTestRule.waitForIdle()
        }
        /** Bounds of the drawn piece with this tag; the window holds a second panel that is not on the screen. */
        fun boundsOf(tag: String) = checkNotNull(composeTestRule.firstOnScreen(hasTestTag(tag))) { "no $tag on the screen" }
            .getUnclippedBoundsInRoot()
        val probe = IntArray(4)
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
                probe[3] = with(density) { measurer.measure("0:11", flexStyle).size.width }
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        val widths = mutableListOf<Float>()
        val bounds = mutableListOf<Float>()
        for (seconds in listOf(0.0, 11.0, 38.0, 59.0)) {
            afterTheEngineMoved { engine.positionSecValue = seconds }
            val box = boundsOf("elapsed-text")
            widths += box.width.value
            bounds += box.left.value
            bounds += box.right.value
        }
        assertEquals("every elapsed clock cell has the same width: $widths", 1, widths.distinct().size)
        assertEquals("the elapsed clock stays at the same edges", 2, bounds.distinct().size)
        /** Widths of the total clock cell for durations of equal digit count. */
        val totalWidths = mutableListOf<Float>()
        for (seconds in listOf(100.0, 260.0, 599.0)) {
            afterTheEngineMoved { engine.durationSecValue = seconds }
            totalWidths += boundsOf("total-text").width.value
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
        assertEquals("the drawn clock uses Roboto Flex's equal-width digits", probe[0], probe[3])
        val sliderEdges = mutableListOf<Float>()
        for (seconds in listOf(0.0, 59.0)) {
            afterTheEngineMoved { engine.positionSecValue = seconds }
            val box = boundsOf("slider-box")
            sliderEdges += box.left.value
            sliderEdges += box.right.value
        }
        assertEquals("the bar stays between the same clock cells", 2, sliderEdges.distinct().size)
    }
}
