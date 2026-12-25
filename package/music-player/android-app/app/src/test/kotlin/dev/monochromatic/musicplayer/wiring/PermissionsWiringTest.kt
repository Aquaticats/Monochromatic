// Wiring cases of the Permissions row and page (D152), rendered through the real host under Robolectric: opening and
// leaving the page, what each entry says in every state, what a press does, the reading after coming back, keyboard
// reach, spoken labels and hit areas.

package dev.monochromatic.musicplayer.wiring

import android.Manifest
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.PERMISSIONS_BACK_DESCRIPTION
import dev.monochromatic.musicplayer.core.PERMISSIONS_ROW_SUPPORTING_TEXT
import dev.monochromatic.musicplayer.core.PERMISSIONS_TITLE
import dev.monochromatic.musicplayer.core.PERMISSION_ALLOWED_TEXT
import dev.monochromatic.musicplayer.core.PERMISSION_NOT_ALLOWED_TEXT
import dev.monochromatic.musicplayer.core.PermissionKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.readPermissionsAllowed
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** The folded cover: 411 dp wide. */
private const val COVER = "w411dp-h891dp-xxhdpi"

/** The unfolded inner panel, where Settings shows two panes. */
private const val INNER = "w851dp-h700dp-xxhdpi"

/** Android 12L, the last version without the notification permission. */
private const val SDK_WITHOUT_NOTIFICATION_PERMISSION: Int = 32

/** Smallest side of a touch target. */
private val TOUCH_TARGET = 48.dp

/** Bound on a Tab walk from the top of a page to a row. */
private const val MAX_TABS: Int = 30

/** Renders the real host and checks the Permissions page through what the screen and Android show. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PermissionsWiringTest {
    /** Hosts the content in an activity whose lifecycle the cases move. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Application context that permissions and preferences belong to. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Controller over a fake engine. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Input mode switch of the composition. */
    private lateinit var inputModes: InputModeManager

    /** A fresh install: nothing granted, nothing asked, notifications switched on. */
    /** A press on the notifications entry leaves the question waiting, which later cases must not see (D170). */
    @After
    fun endTheQuestion() {
        NotificationQuestion.answered()
    }

    @Before
    fun freshInstall() {
        SessionStore.saveAudioAccessRequested(context, requested = false)
        SessionStore.saveNotificationAccessRequested(context, requested = false)
        musicGranted(false)
        notificationsGranted(false)
        notificationSwitch(true)
        SweepProgress.reset()
    }

    /** Name of the music permission on the running version. */
    private fun musicPermission(): String = Manifest.permission.READ_MEDIA_AUDIO

    /** Grants or denies one permission. */
    private fun permission(name: String, granted: Boolean) {
        val application = shadowOf(ApplicationProvider.getApplicationContext<android.app.Application>())
        if (granted) {
            application.grantPermissions(name)
        } else {
            application.denyPermissions(name)
        }
    }

    private fun musicGranted(granted: Boolean) = permission(musicPermission(), granted)

    private fun notificationsGranted(granted: Boolean) = permission(Manifest.permission.POST_NOTIFICATIONS, granted)

    /** Turns the app's notification switch. */
    private fun notificationSwitch(on: Boolean) {
        shadowOf(context.getSystemService(NotificationManager::class.java)).setNotificationsEnabled(on)
    }

    /** Sets Android's rationale rule, which is false after a refusal for good. */
    private fun rationale(name: String, show: Boolean) {
        shadowOf(context.packageManager).setShouldShowRequestPermissionRationale(name, show)
    }

    /** Shows the host and opens Settings. */
    private fun openSettings() {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Settings").performClick()
        composeTestRule.waitForIdle()
    }

    /** The Permissions row of the Settings list. */
    private fun permissionsRow(): SemanticsNodeInteraction = composeTestRule.onNode(
        hasText(PERMISSIONS_TITLE) and hasText(PERMISSIONS_ROW_SUPPORTING_TEXT) and hasClickAction(),
    )

    /** Opens Settings and then the page. */
    private fun openPage() {
        openSettings()
        permissionsRow().performScrollTo().performClick()
        composeTestRule.waitForIdle()
    }

    /** The one node of an entry: clickable, with its title and explanation. */
    private fun entry(kind: PermissionKind): SemanticsNodeInteraction =
        composeTestRule.onNode(hasText(kind.title) and hasText(kind.explanation) and hasClickAction())

    /** Checks that an entry says the given state and not the other. */
    private fun assertState(kind: PermissionKind, allowed: Boolean) {
        entry(kind).assert(hasText(if (allowed) PERMISSION_ALLOWED_TEXT else PERMISSION_NOT_ALLOWED_TEXT))
    }

    private fun press(kind: PermissionKind) {
        entry(kind).performScrollTo().performClick()
        composeTestRule.waitForIdle()
    }

    /** Takes the page from the front and brings it back, as a visit to Android's settings does. */
    private fun leaveAndComeBack(change: () -> Unit) {
        composeTestRule.activityRule.scenario.moveToState(Lifecycle.State.STARTED)
        change()
        composeTestRule.activityRule.scenario.moveToState(Lifecycle.State.RESUMED)
        composeTestRule.waitForIdle()
    }

    /** The permission of the prompt that was opened, or null when none was. */
    private fun prompted(): String? =
        shadowOf(composeTestRule.activity).lastRequestedPermission?.requestedPermissions?.single()

    /** The settings page that was opened, or null when none was; the prompt's own intent is passed over. */
    private fun opened(): Intent? {
        val activity = shadowOf(composeTestRule.activity)
        return generateSequence { activity.nextStartedActivity }
            .firstOrNull { intent -> intent.action != "android.content.pm.action.REQUEST_PERMISSIONS" }
    }

    @Test
    fun theRowOpensThePageAndBackReturnsToSettings() {
        openPage()
        entry(PermissionKind.MUSIC).assertIsDisplayed()
        entry(PermissionKind.NOTIFICATIONS).assertIsDisplayed()
        composeTestRule.onNodeWithContentDescription(PERMISSIONS_BACK_DESCRIPTION).performClick()
        composeTestRule.waitForIdle()
        permissionsRow().assertExists()
        entry(PermissionKind.MUSIC).assertDoesNotExist()
    }

    @Test
    fun systemBackReturnsToSettings() {
        openPage()
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
        entry(PermissionKind.MUSIC).assertDoesNotExist()
        permissionsRow().assertExists()
    }

    /** Escape closes the wide Settings, as from the Licenses pane; a narrow screen leaves it to Android's Back. */
    @Test
    @Config(qualifiers = INNER)
    fun unfoldedEscapeFromAnEntryClosesSettings() {
        openPage()
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        entry(PermissionKind.MUSIC).requestFocus()
        entry(PermissionKind.MUSIC).performKeyInput { pressKey(Key.Escape) }
        composeTestRule.waitForIdle()
        entry(PermissionKind.MUSIC).assertDoesNotExist()
        permissionsRow().assertDoesNotExist()
    }

    @Test
    @Config(qualifiers = INNER)
    fun unfoldedThePageFillsTheRightPaneBesideTheList() {
        openPage()
        permissionsRow()
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.Selected, true))
        val list = permissionsRow().fetchSemanticsNode().boundsInRoot
        val music = entry(PermissionKind.MUSIC).fetchSemanticsNode().boundsInRoot
        assertTrue("the entry stands right of the list row", music.left >= list.right)
        composeTestRule.onNodeWithContentDescription(PERMISSIONS_BACK_DESCRIPTION).assertDoesNotExist()
    }

    @Test
    fun aFreshInstallSaysNotAllowedForBoth() {
        openPage()
        assertState(PermissionKind.MUSIC, allowed = false)
        assertState(PermissionKind.NOTIFICATIONS, allowed = false)
    }

    @Test
    fun grantedPermissionsSayAllowed() {
        musicGranted(true)
        notificationsGranted(true)
        openPage()
        assertState(PermissionKind.MUSIC, allowed = true)
        assertState(PermissionKind.NOTIFICATIONS, allowed = true)
    }

    @Test
    fun theSwitchedOffNotificationsSayNotAllowedThoughGranted() {
        notificationsGranted(true)
        notificationSwitch(false)
        openPage()
        assertState(PermissionKind.NOTIFICATIONS, allowed = false)
    }

    /** The reading is given the older version, whose Android runtime the offline test run does not hold. */
    @Test
    fun beforeAndroid13TheSwitchAloneIsRead() {
        val sdk = SDK_WITHOUT_NOTIFICATION_PERMISSION
        assertTrue(readPermissionsAllowed(context, sdkInt = sdk).notifications)
        notificationSwitch(false)
        assertFalse(readPermissionsAllowed(context, sdkInt = sdk).notifications)
    }

    @Test
    fun comingBackReadsBothStatesAnew() {
        openPage()
        leaveAndComeBack {
            musicGranted(true)
            notificationsGranted(true)
        }
        assertState(PermissionKind.MUSIC, allowed = true)
        assertState(PermissionKind.NOTIFICATIONS, allowed = true)
        leaveAndComeBack { musicGranted(false) }
        assertState(PermissionKind.MUSIC, allowed = false)
    }

    @Test
    fun neverAskedMusicOpensThePromptAndShowsItsAnswer() {
        openPage()
        press(PermissionKind.MUSIC)
        assertEquals(musicPermission(), prompted())
        assertNull(opened())
        val request = shadowOf(composeTestRule.activity).lastRequestedPermission
        composeTestRule.runOnUiThread {
            musicGranted(true)
            composeTestRule.activity.onRequestPermissionsResult(
                request.requestCode,
                request.requestedPermissions,
                intArrayOf(PackageManager.PERMISSION_GRANTED),
            )
        }
        composeTestRule.waitForIdle()
        assertState(PermissionKind.MUSIC, allowed = true)
        assertTrue(SessionStore.loadAudioAccessRequested(context))
    }

    @Test
    fun musicRefusedOnceOpensThePromptAgain() {
        SessionStore.saveAudioAccessRequested(context, requested = true)
        rationale(musicPermission(), show = true)
        openPage()
        press(PermissionKind.MUSIC)
        assertEquals(musicPermission(), prompted())
    }

    @Test
    fun musicRefusedForGoodOpensTheAppPage() {
        SessionStore.saveAudioAccessRequested(context, requested = true)
        openPage()
        press(PermissionKind.MUSIC)
        assertNull(prompted())
        val intent = opened()
        assertEquals(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, intent?.action)
        assertEquals(context.packageName, intent?.data?.schemeSpecificPart)
    }

    @Test
    fun allowedMusicOpensTheAppPage() {
        musicGranted(true)
        openPage()
        press(PermissionKind.MUSIC)
        assertNull(prompted())
        assertEquals(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, opened()?.action)
    }

    @Test
    fun neverAskedNotificationsOpenThePromptAndCountAsTheOneAsk() {
        openPage()
        press(PermissionKind.NOTIFICATIONS)
        assertEquals(Manifest.permission.POST_NOTIFICATIONS, prompted())
        assertNull(opened())
        assertTrue(SessionStore.loadNotificationAccessRequested(context))
    }

    @Test
    fun notificationsRefusedOnceOpenThePromptAgain() {
        SessionStore.saveNotificationAccessRequested(context, requested = true)
        rationale(Manifest.permission.POST_NOTIFICATIONS, show = true)
        openPage()
        press(PermissionKind.NOTIFICATIONS)
        assertEquals(Manifest.permission.POST_NOTIFICATIONS, prompted())
    }

    @Test
    fun notificationsRefusedForGoodOpenTheNotificationPage() {
        SessionStore.saveNotificationAccessRequested(context, requested = true)
        openPage()
        press(PermissionKind.NOTIFICATIONS)
        assertNull(prompted())
        val intent = opened()
        assertEquals(Settings.ACTION_APP_NOTIFICATION_SETTINGS, intent?.action)
        assertEquals(context.packageName, intent?.getStringExtra(Settings.EXTRA_APP_PACKAGE))
    }

    @Test
    fun allowedNotificationsOpenTheNotificationPage() {
        notificationsGranted(true)
        openPage()
        press(PermissionKind.NOTIFICATIONS)
        assertNull(prompted())
        assertEquals(Settings.ACTION_APP_NOTIFICATION_SETTINGS, opened()?.action)
    }

    /** Presses Tab until [target] holds focus, failing when the walk never reaches it. */
    private fun tabTo(target: () -> SemanticsNodeInteraction) {
        repeat(MAX_TABS) {
            val focused = target().fetchSemanticsNode().config.getOrElse(SemanticsProperties.Focused) { false }
            if (focused) {
                return
            }
            composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
            composeTestRule.waitForIdle()
        }
        target().assertIsFocused()
    }

    @Test
    fun theKeyboardReachesTheRowAndEveryEntry() {
        openSettings()
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        tabTo(::permissionsRow)
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        tabTo { entry(PermissionKind.MUSIC) }
        tabTo { entry(PermissionKind.NOTIFICATIONS) }
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertEquals(Manifest.permission.POST_NOTIFICATIONS, prompted())
    }

    @Test
    fun eachControlSaysWhatItIsAndIsLargeEnoughToHit() {
        openPage()
        val button = SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Button)
        for (kind in PermissionKind.entries) {
            entry(kind).assert(button).assertHeightIsAtLeast(TOUCH_TARGET)
        }
        composeTestRule.onNodeWithContentDescription(PERMISSIONS_BACK_DESCRIPTION)
            .assert(button)
            .assertHeightIsAtLeast(TOUCH_TARGET)
            .assertWidthIsAtLeast(TOUCH_TARGET)
        composeTestRule.onNode(SemanticsMatcher.expectValue(SemanticsProperties.PaneTitle, PERMISSIONS_TITLE))
            .assertExists()
    }
}
