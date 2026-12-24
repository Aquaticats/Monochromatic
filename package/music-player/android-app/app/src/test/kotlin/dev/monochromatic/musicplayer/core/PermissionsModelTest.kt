// Cases of the pure rules of the Permissions page (D152): when notifications count as allowed, and where a press leads.

package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.PlayerRoute
import dev.monochromatic.musicplayer.PlayerRouteRules
import org.junit.Assert.assertEquals
import org.junit.Test

/** Android 13, the first version with the notification permission. */
private const val WITH_PROMPT: Int = NOTIFICATION_PERMISSION_MIN_SDK

/** The version before it. */
private const val BEFORE_PROMPT: Int = NOTIFICATION_PERMISSION_MIN_SDK - 1

/** Every pair of truth values. */
private val PAIRS: List<Pair<Boolean, Boolean>> =
    listOf(false to false, false to true, true to false, true to true)

/** Checks the rules through their return values. */
class PermissionsModelTest {
    @Test
    fun fromAndroid13NotificationsNeedThePermissionAndTheSwitch() {
        for ((granted, switchOn) in PAIRS) {
            assertEquals(granted && switchOn, notificationsAllowed(WITH_PROMPT, granted, switchOn))
        }
    }

    @Test
    fun beforeAndroid13OnlyTheSwitchCounts() {
        for ((granted, switchOn) in PAIRS) {
            assertEquals(switchOn, notificationsAllowed(BEFORE_PROMPT, granted, switchOn))
        }
    }

    /** Where a press leads for one entry and one set of facts. */
    private fun press(kind: PermissionKind, sdk: Int, granted: Boolean, asked: Boolean, rationale: Boolean) =
        permissionPress(kind, sdk, granted, asked, rationale)

    @Test
    fun musicPromptsWhileAndroidStillShowsItsPrompt() {
        for (sdk in listOf(BEFORE_PROMPT, WITH_PROMPT)) {
            assertEquals(PermissionPress.PROMPT, press(PermissionKind.MUSIC, sdk, false, false, false))
            assertEquals(PermissionPress.PROMPT, press(PermissionKind.MUSIC, sdk, false, true, true))
            assertEquals(PermissionPress.APP_SETTINGS, press(PermissionKind.MUSIC, sdk, false, true, false))
        }
    }

    @Test
    fun aHeldPermissionLeadsToTheSettings() {
        for ((asked, rationale) in PAIRS) {
            assertEquals(PermissionPress.APP_SETTINGS, press(PermissionKind.MUSIC, WITH_PROMPT, true, asked, rationale))
            assertEquals(
                PermissionPress.NOTIFICATION_SETTINGS,
                press(PermissionKind.NOTIFICATIONS, WITH_PROMPT, true, asked, rationale),
            )
        }
    }

    @Test
    fun notificationsPromptWhileAndroidStillShowsItsPrompt() {
        assertEquals(PermissionPress.PROMPT, press(PermissionKind.NOTIFICATIONS, WITH_PROMPT, false, false, false))
        assertEquals(PermissionPress.PROMPT, press(PermissionKind.NOTIFICATIONS, WITH_PROMPT, false, true, true))
        assertEquals(
            PermissionPress.NOTIFICATION_SETTINGS,
            press(PermissionKind.NOTIFICATIONS, WITH_PROMPT, false, true, false),
        )
    }

    @Test
    fun beforeAndroid13NotificationsNeverPrompt() {
        assertEquals(
            PermissionPress.NOTIFICATION_SETTINGS,
            press(PermissionKind.NOTIFICATIONS, BEFORE_PROMPT, false, false, false),
        )
    }

    @Test
    fun thePageRouteIsSavedAndLeadsBackToSettings() {
        assertEquals(
            PlayerRoute.Permissions,
            PlayerRouteRules.decode(PlayerRouteRules.encode(PlayerRoute.Permissions)),
        )
        assertEquals(PlayerRoute.Settings, PlayerRouteRules.backFrom(PlayerRoute.Permissions))
        assertEquals(PlayerRoute.Player, PlayerRouteRules.backFromHost(PlayerRoute.Permissions, settingsIsWide = true))
    }
}
