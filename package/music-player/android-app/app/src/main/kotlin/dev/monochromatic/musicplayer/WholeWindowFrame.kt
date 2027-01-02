// What:     `package dev.monochromatic.musicplayer` places the window's open page and its first start beside the host that calls it.
// Why:      The host decides which page is open; the window draws it and asks for another.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts, the app's own models and the records the generated window reads.
// Why:      This part of the window turns the first two into the third.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import dev.monochromatic.musicplayer.core.LICENSES_TITLE
import dev.monochromatic.musicplayer.core.PERMISSIONS_TITLE
import dev.monochromatic.musicplayer.core.TEXT_SIZE_TITLE
import dev.monochromatic.musicplayer.core.TRACK_LEVEL_MEMORY_SETTING_TITLE

/** Number `app_window.slint` gives the player. */
private const val WINDOW_ROUTE_PLAYER: Int = 0

/** Number `app_window.slint` gives Search. */
private const val WINDOW_ROUTE_SEARCH: Int = 1

/** Number `app_window.slint` gives Settings. */
private const val WINDOW_ROUTE_SETTINGS: Int = 2

/** Number `app_window.slint` gives the template page of a narrow window. */
private const val WINDOW_ROUTE_TEMPLATE: Int = 3

/** Number `app_window.slint` gives Licenses. */
private const val WINDOW_ROUTE_LICENSES: Int = 4

/** Number `app_window.slint` gives Text size. */
private const val WINDOW_ROUTE_TEXT_SIZE: Int = 5

/** Number `app_window.slint` gives Memory for track levels. */
private const val WINDOW_ROUTE_MEMORY: Int = 6

/** Number `app_window.slint` gives Permissions. */
private const val WINDOW_ROUTE_PERMISSIONS: Int = 7

// What:     `private fun windowRouteOf(route, settingsIsWide)` answers the window's number for the host's page.
// Why:      A wide Settings page shows the template beside its list, so it stays on Settings.
//
// In TS you'd write (pseudocode):
// ```ts
// const windowRouteOf = (route: PlayerRoute, settingsIsWide: boolean): number => ...;
// ```
/** Answers the number `app_window.slint` gives [route]. */
private fun windowRouteOf(route: PlayerRoute, settingsIsWide: Boolean): Int = when (route) {
    PlayerRoute.Player -> WINDOW_ROUTE_PLAYER
    PlayerRoute.Search -> WINDOW_ROUTE_SEARCH
    PlayerRoute.Settings -> WINDOW_ROUTE_SETTINGS
    is PlayerRoute.TemplateEditor -> if (settingsIsWide) WINDOW_ROUTE_SETTINGS else WINDOW_ROUTE_TEMPLATE
    PlayerRoute.Licenses -> WINDOW_ROUTE_LICENSES
    PlayerRoute.TextSize -> WINDOW_ROUTE_TEXT_SIZE
    PlayerRoute.Memory -> WINDOW_ROUTE_MEMORY
    PlayerRoute.Permissions -> WINDOW_ROUTE_PERMISSIONS
}

// What:     `fun wholeWindowFrame(window, route, settingsIsWide, actions, onGo)` hands the open page over and takes the presses that open another.
// Why:      The host keeps the page in saved state and answers Android's Back, so the window only shows it.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowFrame(window, route, settingsIsWide, actions, onGo): void { useEffect(() => { /* write each property that differs */ }); }
// ```
/** Hands the open page to [window] and sends its page presses to the host. */
@Composable
internal fun wholeWindowFrame(
    // The generated window.
    window: WholeWindow,
    // The page the host has open.
    route: PlayerRoute,
    // Whether Settings shows its pages beside its list.
    settingsIsWide: Boolean,
    // What the host does for the player page's own buttons.
    actions: PlayerContentActions,
    // Opens another page.
    onGo: (PlayerRoute) -> Unit,
) {
    SideEffect {
        window.state.route.setIfChanged(windowRouteOf(route, settingsIsWide))
        window.state.openSettings.f = { actions.onSettings() }
        window.state.settingsBack.f = { onGo(PlayerRoute.Player) }
        window.state.openSearch.f = { actions.onSearch?.invoke() }
    }
}

// What:     `fun wholeWindowFirstStart(window, message)` hands over what stands in place of the songs while there are none.
// Why:      Without tracks the window shows one message with its button.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowFirstStart(window, message): void { useEffect(() => { /* write each property that differs */ }); }
// ```
/** Hands the message of a player without tracks to [window], or takes it away when [message] is null. */
@Composable
internal fun wholeWindowFirstStart(
    // The generated window.
    window: WholeWindow,
    // What the host says while it has no track, or null.
    message: TrackListMessage?,
) {
    SideEffect {
        window.state.firstRunState.setIfChanged(if (message == null) 0 else 1)
        if (message != null) {
            window.state.firstRunTitle.setIfChanged(message.copy.title)
            window.state.firstRunBody.setIfChanged(message.copy.body)
            window.state.firstRunPrimaryLabel.setIfChanged(message.copy.primaryAction)
        }
        window.state.firstRunPrimary.f = { message?.onPrimary?.invoke() }
    }
}

// What:     `wholeWindowPaneTitle(route)` names the page that stands open, or answers null where nothing is announced.
// Why:      TalkBack says a pane's title when it appears, so a person hears which page a press has opened.
//
// In TS you'd write (pseudocode):
// ```ts
// const wholeWindowPaneTitle = (route: PlayerRoute): string | null => titles[route.name] ?? null;
// ```
/** Returns the spoken title of the page at [route], for the pages that announce themselves. */
internal fun wholeWindowPaneTitle(route: PlayerRoute): String? = when (route) {
    PlayerRoute.Licenses -> LICENSES_TITLE
    PlayerRoute.TextSize -> TEXT_SIZE_TITLE
    PlayerRoute.Memory -> TRACK_LEVEL_MEMORY_SETTING_TITLE
    PlayerRoute.Permissions -> PERMISSIONS_TITLE
    else -> null
}
