// Wiring cases of the Permissions row and page (D152), rendered through the real host under Robolectric: opening and
// leaving the page, what each entry says in every state, what a press does, the reading after coming back, keyboard
// reach, spoken labels and hit areas.

package dev.monochromatic.musicplayer.wiring

import android.Manifest
import android.app.NotificationManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Rect as AndroidRect
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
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
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.test.core.app.ApplicationProvider
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.PERMISSIONS_BACK_DESCRIPTION
import dev.monochromatic.musicplayer.core.PERMISSIONS_ROW_SUPPORTING_TEXT
import dev.monochromatic.musicplayer.core.PERMISSIONS_TITLE
import dev.monochromatic.musicplayer.core.PERMISSION_ALLOWED_TEXT
import dev.monochromatic.musicplayer.core.PERMISSION_NOT_ALLOWED_TEXT
import dev.monochromatic.musicplayer.core.PermissionKind
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.readPermissionsAllowed
import kotlin.math.ceil
import kotlin.math.floor
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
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

/** Android 12L, the last version without the notification permission. */
private const val SDK_WITHOUT_NOTIFICATION_PERMISSION: Int = 32

/** Smallest side of a touch target. */
private val TOUCH_TARGET = 48.dp

/** Bound on a Tab walk from the top of a page to a row. */
private const val MAX_TABS: Int = 30

/** Renders the real host and checks the Permissions page through what the screen and Android show. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = COVER_LIGHT)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class PermissionsWiringTest {
    /** Hosts the content in an activity whose lifecycle the cases move. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Application context that permissions and preferences belong to. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Controller over a fake engine. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Reading direction of the composition, changed by the wide edge case. */
    private val pageDirection = mutableStateOf(LayoutDirection.Ltr)

    /** System text scale of the composition, changed by the wide edge case. */
    private val pageFontScale = mutableStateOf(1f)

    /** Input mode switch of the composition. */
    private lateinit var inputModes: InputModeManager

    /** A press on the notifications entry leaves the question waiting, which later cases must not see (D170). */
    @After
    fun endTheQuestion() {
        NotificationQuestion.answered()
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        WindowInfoTracker.reset()
    }

    /** A fresh install: nothing granted, nothing asked, notifications switched on. */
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

    /** Shows the host and opens Settings, at [direction] and [fontScale]. */
    private fun openSettings(
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: Float = 1f,
    ) {
        pageDirection.value = direction
        pageFontScale.value = fontScale
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            val inherited = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, pageFontScale.value),
                LocalLayoutDirection provides pageDirection.value,
            ) {
                playerTheme {
                    playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.openSettings()
    }

    /** The Permissions row of the Settings list. */
    private fun permissionsRow(): SemanticsNodeInteraction = composeTestRule.onNode(
        hasContentDescription(PERMISSIONS_TITLE) and hasClickAction(),
    )

    /** Opens Settings and then the page, at [direction] and [fontScale]. */
    private fun openPage(
        direction: LayoutDirection = LayoutDirection.Ltr,
        fontScale: Float = 1f,
    ) {
        openSettings(direction = direction, fontScale = fontScale)
        permissionsRow().performScrollTo().performClick()
        composeTestRule.waitForIdle()
    }

    /** The one node of an entry: a button whose spoken name, explanation and state TalkBack reads. */
    private fun entry(kind: PermissionKind): SemanticsNodeInteraction = composeTestRule.onNode(
        hasContentDescription(kind.title) and
            hasContentDescription(kind.explanation, substring = true) and
            hasClickAction(),
    )

    /** Checks that an entry says the given state and not the other. */
    private fun assertState(kind: PermissionKind, allowed: Boolean) {
        val status = if (allowed) PERMISSION_ALLOWED_TEXT else PERMISSION_NOT_ALLOWED_TEXT
        entry(kind).assert(hasContentDescription("${kind.explanation} $status"))
    }

    /** Bounds in root pixels of one generated text box with the given test tag. */
    private fun textBounds(tag: String) = composeTestRule
        .onNodeWithTag(tag, useUnmergedTree = true)
        .getUnclippedBoundsInRoot()

    /** Makes the window report [reports] from the platform layout tracker. */
    private fun reportFolds(reports: MutableStateFlow<WindowLayoutInfo>) {
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = reports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = reports
            }
        })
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

    /** The Notifications entry is the page's last row: at double text it stands whole in view after scrolling. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theLastRowStaysWholeInViewAtDoubleText() {
        openPage(fontScale = 2f)
        entry(PermissionKind.NOTIFICATIONS).performScrollTo()
        assertWholeInView(entry(PermissionKind.NOTIFICATIONS))
    }

    /** The same last row, whole in view beside the Settings list in the wide layout. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = INNER_PANEL)
    fun theLastRowStaysWholeInViewBesideTheListAtDoubleText() {
        openPage(fontScale = 2f)
        entry(PermissionKind.NOTIFICATIONS).performScrollTo()
        assertWholeInView(entry(PermissionKind.NOTIFICATIONS))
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
    @Config(qualifiers = INNER_PANEL)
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
    @Config(qualifiers = INNER_PANEL)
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

    /** Opening Settings leaves the generated page unbuilt until its row is pressed. */
    @Test
    fun theGeneratedPageIsBuiltOnlyWhenOpened() {
        openSettings()
        composeTestRule.onNodeWithTag("music-touch", useUnmergedTree = true).assertDoesNotExist()
        permissionsRow().performScrollTo().performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("music-touch", useUnmergedTree = true).assertExists()
    }

    /** A lying fold moves every entry's words below its band while the page stays open. */
    @Test
    fun aLyingFoldMovesEveryEntryOffItsBand() {
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        reportFolds(reports)
        openPage()
        /** The drawn box of the music row's explanation before any fold. */
        val placed = textBounds("music-explanation-text")
        /** Pixels per logical pixel of this window. */
        val density = composeTestRule.density.density
        /** Middle of the drawn explanation in root pixels, where the reported fold crosses it. */
        val middlePx = ((placed.top + placed.bottom) / 2f).value * density
        /** Top edge in root pixels of the horizontal fold across the middle of the music row. */
        val foldTopPx = (middlePx - 12f).toInt()
        /** Bottom edge in root pixels of that fold. */
        val foldBottomPx = (middlePx + 12f).toInt()
        /** The horizontal fold the platform reports across the middle of the music row. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, foldTopPx, 2000, foldBottomPx)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        reports.value = WindowLayoutInfo(listOf(fold))
        composeTestRule.waitForIdle()
        /** Middle of the reported fold in logical pixels. */
        val centreDp = (foldTopPx + foldBottomPx) / 2f / density
        /** The physical crease floor in logical pixels. */
        val floorDp = CREASE_FLOOR_WIDTH_PX / density
        /** Half of the taller of the physical floor and the reported fold band in logical pixels. */
        val halfDp = maxOf(floorDp, (foldBottomPx - foldTopPx) / density) / 2f
        /** Top of the widened band in logical pixels, rounded as the Fold global rounds it. */
        val topDp = floor(centreDp - halfDp)
        /** Bottom of the widened band in logical pixels, rounded as the Fold global rounds it. */
        val bottomDp = ceil(centreDp + halfDp)
        for (tag in listOf(
            "music-title-text",
            "music-explanation-text",
            "music-status-text",
            "title-text",
            "explanation-text",
            "status-text",
        )) {
            /** Bounds in logical pixels of one text box after the fold arrived. */
            val bounds = textBounds(tag)
            assertTrue(
                "$tag at $bounds lies on the fold band $topDp..$bottomDp",
                bounds.bottom.value <= topDp + 0.5f || bounds.top.value >= bottomDp - 0.5f,
            )
        }
    }

    /** An upright fold keeps the embedded page's words clear of the crease on both sides. */
    @Test
    @Config(qualifiers = INNER_PANEL)
    fun anUprightFoldKeepsThePageTextClearOfTheCrease() {
        /** Width of the unfolded inner display in pixels. */
        val widthPx = (851 * PIXELS_PER_DP).toInt()
        /** Middle of the unfolded inner display in pixels. */
        val centrePx = widthPx / 2
        /** Width of one reported vertical crease in pixels. */
        val creasePx = 12
        /** The vertical fold the platform reports at the middle of the window. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect =
                AndroidRect(centrePx - creasePx / 2, 0, centrePx + creasePx / 2, 2100)
            override val isSeparating: Boolean = false
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.NONE
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.VERTICAL
            override val state: FoldingFeature.State = FoldingFeature.State.FLAT
        }
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(listOf(fold)))
        reportFolds(reports)
        openPage()
        /** Pixels per logical pixel of this window. */
        val density = composeTestRule.density.density
        /** Half the total clearance the crease keeps between the panes' text, in pixels. */
        val clearancePx = maxOf(CREASE_FLOOR_WIDTH_PX, creasePx.toFloat()) / 2f
        /** Left edge of the music entry's icon disc, in root pixels: the row box may reach the pane edge, its content may not cross the crease. */
        val musicLeft = composeTestRule.onNodeWithTag("music-disc", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot.left
        assertTrue(
            "music entry content starts at $musicLeft, inside the crease clearance ${centrePx + clearancePx}",
            musicLeft >= centrePx + clearancePx - 1f,
        )
        /** The page title standing in the right pane beside the Settings list. */
        val title = composeTestRule.onAllNodes(hasText(PERMISSIONS_TITLE)).fetchSemanticsNodes()
            .firstOrNull { node -> node.boundsInRoot.left > centrePx }
        assertTrue("the embedded page title exists right of the crease", title != null)
        assertTrue(
            "page title starts at ${title!!.boundsInRoot.left}, inside the crease clearance ${centrePx + clearancePx}",
            title.boundsInRoot.left >= centrePx + clearancePx - 1f,
        )
    }

    /** In right-to-left reading the rows mirror and a press still leads to the prompt. */
    @Test
    fun rightToLeftMirrorsTheRowsAndPresses() {
        openPage(direction = LayoutDirection.Rtl)
        /** Pixels per logical pixel of this window. */
        val density = composeTestRule.density.density
        /** Full width of the window in root pixels. */
        val width = composeTestRule.onRoot().fetchSemanticsNode().boundsInRoot.width
        /** The music row's disc, which sits at the start edge in left-to-right reading. */
        val disc = composeTestRule.onNodeWithTag("music-disc", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        /** Distance from the disc's end edge to the window's end edge in logical pixels. */
        val distanceFromEnd = (width - disc.right) / density
        assertEquals(32.0, distanceFromEnd.toDouble(), 1.0)
        assertTrue("the disc mirrors to the end side", disc.left > width / 2f)
        assertState(PermissionKind.MUSIC, allowed = false)
        press(PermissionKind.NOTIFICATIONS)
        assertEquals(Manifest.permission.POST_NOTIFICATIONS, prompted())
    }

    /** With animator animations switched off the pressed row keeps its colour and the press still works. */
    @Test
    fun reducedMotionPressesWithoutAnAnimatedRow() {
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 0f)
        openPage()
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.onNodeWithTag("notifications-touch", useUnmergedTree = true)
            .performTouchInput { down(center) }
        // The layer of a pressed control is composed only now, so Compose first has to notice the press; no time passes here.
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeByFrame()
        /** The pressed row's colour right after the touch. */
        val immediate = composeTestRule.pixelAt("notifications", 6, 6)
        composeTestRule.mainClock.advanceTimeBy(200)
        /** The pressed row's colour once an animation would have finished. */
        val settled = composeTestRule.pixelAt("notifications", 6, 6)
        assertEquals("no jump when reduced motion is on", settled, immediate)
        composeTestRule.mainClock.autoAdvance = true
    }

    /** At 200 percent text the rows grow and both entries stay readable and pressable. */
    @Test
    fun thePageShowsAndPressesAtTwoHundredPercentText() {
        openPage(fontScale = 2f)
        assertState(PermissionKind.MUSIC, allowed = false)
        assertState(PermissionKind.NOTIFICATIONS, allowed = false)
        /** Height of the music entry in logical pixels. */
        val musicHeight = entry(PermissionKind.MUSIC).fetchSemanticsNode().boundsInRoot.height /
            composeTestRule.density.density
        assertTrue("the music row grows with the text: $musicHeight", musicHeight > 72f)
        press(PermissionKind.NOTIFICATIONS)
        assertEquals(Manifest.permission.POST_NOTIFICATIONS, prompted())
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
        val list = composeTestRule.onNode(hasContentDescription("Settings"))
        list.requestFocus()
        composeTestRule.waitForIdle()
        list.performKeyInput { pressKey(Key.MoveHome) }
        composeTestRule.waitForIdle()
        repeat(7) {
            list.performKeyInput { pressKey(Key.Tab) }
            composeTestRule.waitForIdle()
        }
        list.performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        tabTo { entry(PermissionKind.MUSIC) }
        tabTo { entry(PermissionKind.NOTIFICATIONS) }
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        assertEquals(Manifest.permission.POST_NOTIFICATIONS, prompted())
    }

    /** In the wide layout the page title and the page icons start at one edge at both text sizes and directions. */
    @Test
    @Config(qualifiers = INNER_PANEL)
    fun theWidePageTextStartsAtItsHeadingEdgeAtBothTextSizesAndDirections() {
        openPage()
        for (direction in listOf(LayoutDirection.Ltr, LayoutDirection.Rtl)) {
            for (scale in listOf(1f, 2f)) {
                pageDirection.value = direction
                pageFontScale.value = scale
                composeTestRule.waitForIdle()
                /** Bounds in dp of the page title. */
                val heading = composeTestRule.onAllNodes(
                    hasText(PERMISSIONS_TITLE) and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
                    useUnmergedTree = true,
                )[0].getUnclippedBoundsInRoot()
                /** Start edge in dp of the page title. */
                val headingStart = startEdge(heading, direction)
                for (tag in listOf("music-disc", "bell-disc")) {
                    /** Bounds in dp of one row's icon disc. */
                    val disc = composeTestRule.onNodeWithTag(tag, useUnmergedTree = true).getUnclippedBoundsInRoot()
                    assertEquals(
                        "$tag at $direction and $scale scale",
                        headingStart,
                        startEdge(disc, direction),
                        PAGE_EDGE_SLACK_DP,
                    )
                }
            }
        }
    }

    /** The page title is a heading, so TalkBack's heading navigation stops on it. */
    @Test
    fun thePageTitleIsAHeading() {
        openPage()
        composeTestRule.onNode(
            hasText(PERMISSIONS_TITLE) and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
        ).assertExists()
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
