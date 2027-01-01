// The message while Android's question about notifications waits, and when that question is put (D170).

package dev.monochromatic.musicplayer.wiring

import android.Manifest
import android.app.Application
import android.content.Context
import android.content.res.Configuration
import android.os.Bundle
import android.os.Looper
import androidx.activity.ComponentActivity
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.AnalysisControl
import dev.monochromatic.musicplayer.AnalysisNotificationPermission
import dev.monochromatic.musicplayer.FEEDBACK_EDGE_INSET
import dev.monochromatic.musicplayer.FEEDBACK_MESSAGE_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.feedbackFolderOpenFailed
import dev.monochromatic.musicplayer.MusicPlayerApplication
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.core.NOTIFICATIONS_REASON_SENTENCE
import dev.monochromatic.musicplayer.core.PERMISSIONS_TITLE
import dev.monochromatic.musicplayer.core.PermissionKind
import dev.monochromatic.musicplayer.keepsEveryWordWhole
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.android.controller.ActivityController
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Tracks of the invented measuring. */
private const val TRACKS: Int = 5

/** Share of the height above the lowest quarter. */
private const val LOWEST_QUARTER_FROM: Float = 0.75f

/** Half the width of Android's dialog on a folded phone on its side, 1496 px at 390 dpi. */
private val DIALOG_REACHES_ASIDE: Dp = 307.dp

/** What a folded phone's camera takes from one side of the window when it lies on its side: 152 px at 390 dpi. */
private val CAMERA_INSET: Dp = 62.dp

/** The width in dp Android told the player in split screen, about half of the 883 dp its window had. */
private const val TOLD_WIDTH_DP: Int = 426

/** Slack of a measured edge, for the rounding to whole pixels. */
private const val ONE_DP: Float = 1f

/** The largest text size Android's settings offer. */
private const val LARGEST_TEXT_SCALE: Float = 2.0f

/** How far Android's dialog was measured to reach below the middle of a tall window. */
private val DIALOG_REACHES: Dp = 180.dp

/** Size of Material's large title. */
private val TITLE_LARGE: TextUnit = 22.sp

/** Size of Material's medium title. */
private val TITLE_MEDIUM: TextUnit = 16.sp

/** The asker, on real activities driven through their lifecycle. */
@RunWith(RobolectricTestRunner::class)
class NotificationQuestionAskerTest {
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** An activity with its asker, created and not yet started, as `onCreate` leaves it. */
    private fun created(saved: Bundle? = null): ActivityController<ComponentActivity> {
        val controller: ActivityController<ComponentActivity> =
            Robolectric.buildActivity(ComponentActivity::class.java)
        val asker = AnalysisNotificationPermission(controller.get())
        controller.create(saved)
        asker.start()
        return controller
    }

    /** An activity whose window is open. */
    private fun opened(): ActivityController<ComponentActivity> = created().start().resume().also { idle() }

    private fun idle() = shadowOf(Looper.getMainLooper()).idle()

    private fun measure() {
        AnalysisControl.setActiveTotal(TRACKS)
        idle()
    }

    private fun questions(controller: ActivityController<ComponentActivity>): Int =
        generateSequence { shadowOf(controller.get()).nextStartedActivityForResult }
            .count { started -> started.intent.action == "android.content.pm.action.REQUEST_PERMISSIONS" }

    /** The system's answer; empty arrays are what back, home and a closed prompt give. */
    private fun answer(controller: ActivityController<ComponentActivity>, granted: Boolean?) {
        val request = checkNotNull(shadowOf(controller.get()).lastRequestedPermission)
        val results: IntArray = if (granted == null) intArrayOf() else intArrayOf(if (granted) 0 else -1)
        val names: Array<String> = if (granted == null) emptyArray() else request.requestedPermissions
        controller.get().onRequestPermissionsResult(request.requestCode, names, results)
        idle()
    }

    @Before
    fun freshInstall() {
        NotificationQuestion.answered()
        AnalysisControl.setActiveTotal(0)
        SessionStore.saveNotificationAccessRequested(context, requested = false)
        shadowOf(context as Application).denyPermissions(Manifest.permission.POST_NOTIFICATIONS)
    }

    @After
    fun stop() {
        AnalysisControl.setActiveTotal(0)
        NotificationQuestion.answered()
        dev.monochromatic.musicplayer.ChosenFolderWalks.receiver = null
    }

    @Test
    fun theFirstMeasuringAsksAndTheMessageWaitsUntilTheAnswer() {
        val window = opened()
        assertFalse(NotificationQuestion.waiting)
        measure()
        assertEquals(1, questions(window))
        assertTrue(NotificationQuestion.waiting)
        answer(window, granted = true)
        assertFalse(NotificationQuestion.waiting)
    }

    @Test
    fun aRefusalEndsTheMessage() {
        val window = opened()
        measure()
        answer(window, granted = false)
        assertFalse(NotificationQuestion.waiting)
    }

    @Test
    fun aPromptLeftOrClosedByTheSystemEndsTheMessage() {
        val window = opened()
        measure()
        answer(window, granted = null)
        assertFalse(NotificationQuestion.waiting)
    }

    @Test
    fun comingBackWithoutAnyAnswerEndsTheMessage() {
        val window = opened()
        measure()
        window.pause()
        assertTrue("still asked while the prompt covers the app", NotificationQuestion.waiting)
        window.stop().restart().start().resume()
        idle()
        assertFalse(NotificationQuestion.waiting)
    }

    @Test
    fun anActivityThatFinishesTakesTheMessageWithIt() {
        val window = opened()
        measure()
        window.get().finish()
        window.pause().stop().destroy()
        assertFalse(NotificationQuestion.waiting)
    }

    @Test
    fun theMessageOfAPromptThatOutlivedItsProcessIsShownAgain() {
        val first = opened()
        measure()
        val saved = Bundle()
        first.pause().stop().saveInstanceState(saved)
        // A new process starts with nothing in memory.
        NotificationQuestion.answered()
        created(saved)
        assertTrue(NotificationQuestion.waiting)
    }

    @Test
    fun twoMeasuringsAtOnceAskOnce() {
        val window = opened()
        measure()
        AnalysisControl.setActiveTotal(TRACKS + 1)
        idle()
        val second = opened()
        assertEquals(1, questions(window))
        assertEquals(0, questions(second))
    }

    @Test
    fun aVersionThatAlreadyAskedIsNotAskedAgain() {
        SessionStore.saveNotificationAccessRequested(context, requested = true)
        val window = opened()
        measure()
        assertEquals(0, questions(window))
        assertFalse(NotificationQuestion.waiting)
    }

    /** Under the app's own application class, which is what writes down that a measuring began. */
    @Test
    @Config(application = MusicPlayerApplication::class)
    fun aMeasuringNoWindowSawIsFollowedByTheQuestionWhenAWindowOpens() {
        val window = created()
        measure()
        assertNull(shadowOf(window.get()).lastRequestedPermission)
        // The measuring ends before anybody opens the window.
        AnalysisControl.setActiveTotal(0)
        window.start().resume()
        idle()
        assertNotNull(shadowOf(window.get()).lastRequestedPermission)
        assertTrue(NotificationQuestion.waiting)
    }
}

/** The message on the pages of the player. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class NotificationReasonWiringTest {
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    private fun show() {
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
    }

    private fun message() = composeTestRule.onNodeWithText(NOTIFICATIONS_REASON_SENTENCE)

    @Before
    fun quiet() {
        NotificationQuestion.answered()
    }

    @After
    fun stop() {
        NotificationQuestion.answered()
    }

    @Test
    fun thePlayerShowsTheSentenceWhileTheQuestionWaitsAndNothingAfter() {
        show()
        message().assertDoesNotExist()
        NotificationQuestion.asked()
        message().assertIsDisplayed()
        NotificationQuestion.answered()
        message().assertDoesNotExist()
    }

    @Test
    fun theSettingsPagesShowItToo() {
        show()
        composeTestRule.onNodeWithContentDescription("Settings").performClick()
        NotificationQuestion.asked()
        message().assertIsDisplayed()
        composeTestRule.onNode(hasContentDescription(PERMISSIONS_TITLE) and hasClickAction()).performClick()
        message().assertIsDisplayed()
    }

    /** Android's dialog stands in the middle, so the message stands below it (measured on an emulator). */
    @Test
    fun onAnUprightPhoneItStandsInTheLowestQuarter() {
        show()
        NotificationQuestion.asked()
        val window = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        assertTrue(message().getUnclippedBoundsInRoot().top > window.bottom * LOWEST_QUARTER_FROM)
    }

    /** With two halves the message stands in the right one, like every other (D162). */
    @Test
    @Config(qualifiers = "w852dp-h883dp-xxhdpi")
    fun withTwoHalvesItStandsInTheRightOne() {
        show()
        NotificationQuestion.asked()
        val window = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        assertTrue(message().getUnclippedBoundsInRoot().left >= window.right / 2)
    }

    /**
     * In split screen Android told the player half of its window's width. The window's own width decides where the
     * sentence and every other message stand.
     */
    @Test
    @Config(qualifiers = "w883dp-h421dp-land-xxhdpi")
    fun theWindowsOwnWidthDecidesWhereMessagesStand() {
        val feedback = FeedbackHostState()
        composeTestRule.setContent {
            val told = Configuration(LocalConfiguration.current)
            told.screenWidthDp = TOLD_WIDTH_DP
            CompositionLocalProvider(LocalConfiguration provides told) {
                playerTheme {
                    playerHost(
                        controller = PlayerController(ReportingAudioEngine()),
                        feedback = feedback,
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.runOnIdle { feedback.showFeedback(feedbackFolderOpenFailed()) }
        composeTestRule.waitForIdle()
        val window = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        val other = composeTestRule.onNodeWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
        assertTrue(other.getUnclippedBoundsInRoot().left >= window.right / 2)
        NotificationQuestion.asked()
        assertTrue(message().getUnclippedBoundsInRoot().left >= window.right / 2)
    }

    /**
     * A camera's inset at one side of a folded phone on its side: the message stands at the right end of what the
     * inset leaves, and right of where Android's dialog ends in the middle of it.
     */
    private fun assertRightOfTheDialog(cameraAtTheLeft: Dp, cameraAtTheRight: Dp) {
        show()
        NotificationQuestion.asked()
        composeTestRule.runOnUiThread {
            val density: Float = composeTestRule.activity.resources.displayMetrics.density
            val insets: WindowInsetsCompat = WindowInsetsCompat.Builder()
                .setInsets(
                    WindowInsetsCompat.Type.displayCutout(),
                    Insets.of((cameraAtTheLeft.value * density).toInt(), 0, (cameraAtTheRight.value * density).toInt(), 0),
                )
                .build()
            ViewCompat.dispatchApplyWindowInsets(composeTestRule.activity.window.decorView, insets)
        }
        composeTestRule.waitForIdle()
        val window = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        val shown = message().getUnclippedBoundsInRoot()
        val middle: Dp = (cameraAtTheLeft + (window.right - cameraAtTheRight)) / 2
        assertTrue("under the dialog, from ${shown.left}", shown.left >= middle + DIALOG_REACHES_ASIDE)
        assertEquals((window.right - cameraAtTheRight - FEEDBACK_EDGE_INSET).value, shown.right.value, ONE_DP)
    }

    @Test
    @Config(qualifiers = "w994dp-h443dp-land-xxhdpi")
    fun inAShortWindowItStandsRightOfTheDialogWithTheCameraAtTheLeft() {
        assertRightOfTheDialog(cameraAtTheLeft = CAMERA_INSET, cameraAtTheRight = 0.dp)
    }

    @Test
    @Config(qualifiers = "w994dp-h443dp-land-xxhdpi")
    fun inAShortWindowItStandsRightOfTheDialogWithTheCameraAtTheRight() {
        assertRightOfTheDialog(cameraAtTheLeft = 0.dp, cameraAtTheRight = CAMERA_INSET)
    }

    /** A right-to-left layout mirrors the place. */
    @Test
    @Config(qualifiers = "ar-rEG-ldrtl-w994dp-h443dp-land-xxhdpi")
    fun aRightToLeftShortWindowPutsItAtTheLeft() {
        show()
        NotificationQuestion.asked()
        val window = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        assertEquals(FEEDBACK_EDGE_INSET.value, message().getUnclippedBoundsInRoot().left.value, ONE_DP)
        assertTrue(message().getUnclippedBoundsInRoot().right < window.right / 2)
    }

    /** How the sentence was laid out. */
    private fun laidOut(): TextLayoutResult {
        val layouts: MutableList<TextLayoutResult> = mutableListOf()
        message().fetchSemanticsNode().config[SemanticsActions.GetTextLayoutResult].action?.invoke(layouts)
        return layouts.single()
    }

    /** The type size the sentence was laid out in. */
    private fun typeSize(): TextUnit = laidOut().layoutInput.style.fontSize

    /** Shows the question at the largest text size Android offers. */
    private fun showAtTheLargestText() {
        RuntimeEnvironment.setFontScale(LARGEST_TEXT_SCALE)
        show()
        NotificationQuestion.asked()
    }

    /** No word broken apart, no line cut off, and the whole message inside the window. */
    private fun assertTheWholeSentence() {
        val text: TextLayoutResult = laidOut()
        assertTrue("a word is broken", text.keepsEveryWordWhole(NOTIFICATIONS_REASON_SENTENCE))
        assertFalse("the text is cut off", text.hasVisualOverflow)
        val window = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        val shown = message().getUnclippedBoundsInRoot()
        assertTrue("above the window", shown.top >= window.top)
        assertTrue("below the window", shown.bottom <= window.bottom)
        assertTrue("past the window's end", shown.right <= window.right)
    }

    /** A folded phone on its side, the camera's inset not taken off. */
    @Test
    @Config(qualifiers = "w994dp-h443dp-land-xxhdpi")
    fun theSentenceIsWholeBesideTheDialogAtTheLargestText() {
        showAtTheLargestText()
        assertTheWholeSentence()
    }

    /** The same phone, as wide as the camera's inset leaves it, on whichever side the inset is. */
    @Test
    @Config(qualifiers = "w932dp-h443dp-land-xxhdpi")
    fun theSentenceIsWholeBesideTheDialogWithoutTheCameraInset() {
        showAtTheLargestText()
        assertTheWholeSentence()
    }

    /** Below the dialog of a narrow upright screen the large title leaves too little room. */
    @Test
    @Config(qualifiers = "w426dp-h800dp-xxhdpi")
    fun theSentenceStaysWholeAndClearOfATallDialogAtTheLargestText() {
        showAtTheLargestText()
        assertTheWholeSentence()
        val window = composeTestRule.onRoot().getUnclippedBoundsInRoot()
        assertTrue(message().getUnclippedBoundsInRoot().top >= window.bottom / 2 + DIALOG_REACHES)
    }

    @Test
    fun itIsSetInTheLargeTitleOnAnUprightPhone() {
        show()
        NotificationQuestion.asked()
        assertEquals(TITLE_LARGE, typeSize())
    }

    /** The strip beside the dialog of a short window holds the longest word of the medium title only. */
    @Test
    @Config(qualifiers = "w994dp-h443dp-land-xxhdpi")
    fun aNarrowStripTakesTheMediumTitle() {
        show()
        NotificationQuestion.asked()
        assertEquals(TITLE_MEDIUM, typeSize())
    }

    @Test
    @Config(qualifiers = "w1500dp-h411dp-land-xxhdpi")
    fun aStripWideEnoughForTheLongestWordKeepsTheLargeTitle() {
        show()
        NotificationQuestion.asked()
        assertEquals(TITLE_LARGE, typeSize())
    }

    @Test
    fun aPressOnThePermissionsPageShowsIt() {
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveNotificationAccessRequested(context, requested = false)
        shadowOf(context as Application).denyPermissions(Manifest.permission.POST_NOTIFICATIONS)
        show()
        composeTestRule.onNodeWithContentDescription("Settings").performClick()
        composeTestRule.onNode(hasContentDescription(PERMISSIONS_TITLE) and hasClickAction()).performScrollTo().performClick()
        // The shared page gives a row's words to TalkBack as its description.
        composeTestRule.onNode(
            hasContentDescription(PermissionKind.NOTIFICATIONS.title) and hasClickAction(),
        ).performClick()
        composeTestRule.waitForIdle()
        message().assertIsDisplayed()
        composeTestRule.runOnUiThread {
            val request = checkNotNull(shadowOf(composeTestRule.activity).lastRequestedPermission)
            composeTestRule.activity.onRequestPermissionsResult(
                request.requestCode,
                request.requestedPermissions,
                IntArray(request.requestedPermissions.size),
            )
        }
        composeTestRule.waitForIdle()
        message().assertDoesNotExist()
    }
}
