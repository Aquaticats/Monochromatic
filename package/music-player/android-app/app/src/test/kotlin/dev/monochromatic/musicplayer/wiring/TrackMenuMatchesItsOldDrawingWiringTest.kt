// The generated track menu must keep the geometry the old hand-written Android popup drew: the card height, the
// 3 dp row inset that kept the focus ring inside the card, the divider's 8 dp end margin, Material label-large's
// medium weight, no window margin in a low window, and the value wrapping inside the card at 200 percent text.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.view.View
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Height of the old hand-written card at 100 percent text on the phone, in dp. */
private const val OLD_CARD_HEIGHT_DP: Float = 345f

/** Least width in dp of the old 500-weight Start shuffle from here label's ink at 100 percent text. */
private const val OLD_SHUFFLE_LABEL_WIDTH_DP: Float = 138f

/** Least width in dp of the old 500-weight File details row ink at 100 percent text. */
private const val OLD_DETAILS_ROW_WIDTH_DP: Float = 186.5f

/** Width in dp of one side of the phone window's low window, used by the low-window case. */
private const val LOW_WINDOW_HEIGHT_DP: Float = 320f

/** Tolerance in dp for drawing and layout rounding. */
private const val ROUNDING_DP: Float = 0.75f

/** Low folded window in which the card scrolls its rows. */
private const val LOW_WINDOW: String = "w411dp-h320dp-mdpi"

/** Narrow window at 200 percent text, where the details row's value does not fit beside its label. */
private const val NARROW_WINDOW: String = "w320dp-h700dp-mdpi"

/** Folded cover with an attached hardware keyboard, whose shortcuts widen the card. */
private const val COVER_WITH_KEYBOARD: String = COVER_LIGHT + "-qwerty"

/** Font scale of the 200 percent text case. */
private const val DOUBLE_TEXT_SCALE: Float = 2f

/** Renders the generated track menu through the real player host and measures what it draws. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class TrackMenuMatchesItsOldDrawingWiringTest {
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    private val engine = ReportingAudioEngine()
    private val controller = PlayerController(engine)
    private val context: Context = ApplicationProvider.getApplicationContext()
    private lateinit var inputModes: InputModeManager

    @Before
    fun resetProcessState() {
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        RuntimeEnvironment.setFontScale(1f)
    }

    @After
    fun restoreTextScale() {
        RuntimeEnvironment.setFontScale(1f)
    }

    private fun openMenu(fontScale: Float = 1f) {
        RuntimeEnvironment.setFontScale(fontScale)
        controller.openLibrary(alpha(6))
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.useKeyboard(inputModes)
        composeTestRule.onRoot().performKeyInput {
            keyDown(Key.AltLeft)
            pressKey(Key.Two)
            keyUp(Key.AltLeft)
        }
        composeTestRule.waitForIdle()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Menu) }
        composeTestRule.waitForIdle()
    }

    private fun popupView(): View {
        val wmgClass = Class.forName("android.view.WindowManagerGlobal")
        val wmg = wmgClass.getMethod("getInstance").invoke(null)
        val viewsField = wmgClass.getDeclaredField("mViews").apply { isAccessible = true }
        @Suppress("UNCHECKED_CAST")
        val views = viewsField.get(wmg) as List<View>
        return views.first { view -> view.javaClass.name == "androidx.compose.ui.window.PopupLayout" }
    }

    private fun popupPixels(): Bitmap {
        val view = popupView()
        val bitmap = Bitmap.createBitmap(view.width, view.height, Bitmap.Config.ARGB_8888)
        view.draw(Canvas(bitmap))
        return bitmap
    }

    private fun popupOrigin(): WindowManager.LayoutParams =
        popupView().layoutParams as WindowManager.LayoutParams

    private fun density(): Float = context.resources.displayMetrics.density

    private fun inkAt(bitmap: Bitmap, xDp: Float, yDp: Float): Boolean {
        val density = density()
        val pixel = bitmap.getPixel((xDp * density).toInt(), (yDp * density).toInt())
        val red = (pixel shr 16) and 0xFF
        val green = (pixel shr 8) and 0xFF
        val blue = pixel and 0xFF
        return red + green + blue < 700
    }

    /** The drawn card keeps the old hand-written card's height, including its 3 dp bottom ring room. */
    @Test
    fun theCardKeepsItsOldHeight() {
        openMenu()
        val heightDp = popupView().height / density()
        assertTrue(
            "card height $heightDp dp should be $OLD_CARD_HEIGHT_DP dp",
            kotlin.math.abs(heightDp - OLD_CARD_HEIGHT_DP) <= ROUNDING_DP,
        )
    }

    /** The divider rule stops 8 dp short of the card's end edge, as the old Material divider did. */
    @Test
    fun theDividerStopsEightDpShortOfTheCardEnd() {
        openMenu()
        val bitmap = popupPixels()
        val cardWidthDp = popupView().width / density()
        assertTrue(
            "the divider should end 8 dp before the card edge at $cardWidthDp dp",
            !inkAt(bitmap, cardWidthDp - 4f, 133.5f),
        )
    }

    /** The rows keep their content 3 dp in from the card's side edges, as the old focus ring room did. */
    @Test
    fun theRowContentKeepsItsOldSideRoom() {
        openMenu()
        val bitmap = popupPixels()
        val startX = (4f * density()).toInt()
        val endX = (40f * density()).toInt()
        val startY = (45f * density()).toInt()
        val endY = (65f * density()).toInt()
        var leftmostInk = Int.MAX_VALUE
        for (y in startY until endY) {
            for (x in startX until endX) {
                val pixel = bitmap.getPixel(x, y)
                val red = (pixel shr 16) and 0xFF
                val green = (pixel shr 8) and 0xFF
                val blue = pixel and 0xFF
                if (red + green + blue < 600) {
                    leftmostInk = minOf(leftmostInk, x)
                }
            }
        }
        assertTrue(
            "first row ink starts at ${leftmostInk / density()} dp instead of 27 dp",
            leftmostInk != Int.MAX_VALUE && leftmostInk / density() >= 26.5f,
        )
    }

    /** The row label and its value keep the old Material label-large medium weight, so their ink is as wide. */
    @Test
    fun theRowLabelAndValueKeepTheirMaterialWeight() {
        openMenu()
        val bitmap = popupPixels()
        val density = density()
        val cardWidthDp = popupView().width / density
        fun inkWidth(yStartDp: Float, yEndDp: Float): Float {
            val xStart = (45f * density).toInt()
            val xEnd = ((cardWidthDp - 16f) * density).toInt()
            var left = Int.MAX_VALUE
            var right = Int.MIN_VALUE
            for (y in (yStartDp * density).toInt() until (yEndDp * density).toInt()) {
                for (x in xStart until xEnd) {
                    val pixel = bitmap.getPixel(x, y)
                    val red = (pixel shr 16) and 0xFF
                    val green = (pixel shr 8) and 0xFF
                    val blue = pixel and 0xFF
                    if (red + green + blue < 600) {
                        left = minOf(left, x)
                        right = maxOf(right, x)
                    }
                }
            }
            return (right - left + 1) / density
        }
        val shuffleWidth = inkWidth(88f, 120f)
        assertTrue(
            "the shuffle label ink is $shuffleWidth dp wide, the old label was at least $OLD_SHUFFLE_LABEL_WIDTH_DP dp",
            shuffleWidth >= OLD_SHUFFLE_LABEL_WIDTH_DP,
        )
        val detailsWidth = inkWidth(148f, 178f)
        assertTrue(
            "the details row ink is $detailsWidth dp wide, the old row was at least $OLD_DETAILS_ROW_WIDTH_DP dp",
            detailsWidth >= OLD_DETAILS_ROW_WIDTH_DP,
        )
    }

    /** In a low window the old card touched both window edges; the generated card keeps no 8 dp margin. */
    @Test
    @Config(qualifiers = LOW_WINDOW)
    fun theLowWindowCardFillsTheWindow() {
        openMenu()
        val view = popupView()
        val heightDp = view.height / density()
        val originY = popupOrigin().y
        assertEquals("card top in the low window", 0f, originY.toFloat(), ROUNDING_DP)
        assertTrue(
            "card height $heightDp dp should fill the $LOW_WINDOW_HEIGHT_DP dp window",
            heightDp >= LOW_WINDOW_HEIGHT_DP - ROUNDING_DP,
        )
    }

    /** At 200 percent text on a narrow screen the details label stays on one line and its value stays in the card. */
    @Test
    @Config(qualifiers = NARROW_WINDOW)
    fun theDetailsValueWrapsInsideTheCardAtTwoHundredPercentText() {
        openMenu(fontScale = DOUBLE_TEXT_SCALE)
        val labels = composeTestRule.onAllNodesWithTag("row-label", useUnmergedTree = true)
            .fetchSemanticsNodes()
        val playHeight = labels.first().boundsInRoot.height
        val detailsHeight = labels[2].boundsInRoot.height
        assertTrue(
            "the details label is $detailsHeight px high against a one-line $playHeight px label",
            detailsHeight <= playHeight + density(),
        )
        val value = composeTestRule.onAllNodesWithTag("row-value", useUnmergedTree = true)
            .fetchSemanticsNodes().first()
        val cardWidthDp = popupView().width / density()
        val valueRightDp = value.boundsInRoot.right / density()
        assertTrue(
            "the details value ends at $valueRightDp dp, inside the $cardWidthDp dp card",
            valueRightDp <= cardWidthDp - 16f + ROUNDING_DP,
        )
    }

    /** With a hardware keyboard every row keeps the old single-line presentation beside its shortcut. */
    @Test
    @Config(qualifiers = COVER_WITH_KEYBOARD)
    fun theKeyboardShortcutLeavesEveryRowLabelOnOneLine() {
        openMenu()
        val row = composeTestRule.onNode(
            hasContentDescription("Show in file manager", substring = true) and hasClickAction() and
                hasAnyAncestor(hasContentDescription("Track 00.mp3")),
        )
        val bounds = row.getUnclippedBoundsInRoot()
        val bitmap = popupPixels()
        val density = density()
        // One vertical scan through the label's own x range: one line of ink has one band, a wrapped label has two.
        val xPx = ((bounds.left.value + 100f) * density).toInt()
        var bands = 0
        var inBand = false
        var gapPx = 0
        val topPx = (bounds.top.value * density).toInt()
        val bottomPx = (bounds.bottom.value * density).toInt()
        for (y in topPx until bottomPx) {
            val pixel = bitmap.getPixel(xPx, y)
            val red = (pixel shr 16) and 0xFF
            val green = (pixel shr 8) and 0xFF
            val blue = pixel and 0xFF
            val ink = red + green + blue < 600
            if (ink) {
                if (!inBand) {
                    bands += 1
                }
                inBand = true
                gapPx = 0
            } else if (inBand) {
                gapPx += 1
                if (gapPx >= (3f * density).toInt()) inBand = false
            }
        }
        assertEquals("ink bands through the Show label", 1, bands)
        val cardWidthDp = popupView().width / density()
        assertTrue(
            "card width $cardWidthDp dp stays within the widest card 360 dp",
            cardWidthDp <= 360f + ROUNDING_DP,
        )
    }
}
