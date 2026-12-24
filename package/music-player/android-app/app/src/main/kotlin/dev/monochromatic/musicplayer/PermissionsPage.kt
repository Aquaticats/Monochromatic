// The Permissions page of Settings (D152): the Settings header, then one entry for each permission, drawn with the
// Settings link row, with its purpose and its state in words.

// What:     `package` places the page beside the other Settings pages.
// Why:      `settingsHeader` and `settingsLinkRow` are reused without imports.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.foundation.background` brings in the modifier that fills behind an element.
// Why:      The page draws the player's canvas colour.
//
// In TS you'd write (pseudocode):
// ```ts
// style={{ background }}
// ```
import androidx.compose.foundation.background

// What:     `import androidx.compose.foundation.layout.Arrangement` brings in the rules for spacing children.
// Why:      The two rows keep the group gap.
//
// In TS you'd write (pseudocode):
// ```ts
// gap: 2
// ```
import androidx.compose.foundation.layout.Arrangement

// What:     `import androidx.compose.foundation.layout.Box` brings in a container that stacks its children.
// Why:      It carries the status-bar height and the row offsets.
//
// In TS you'd write (pseudocode):
// ```ts
// <div>
// ```
import androidx.compose.foundation.layout.Box

// What:     `import androidx.compose.foundation.layout.Column` brings in a container that lays children downwards.
// Why:      Header and entries stack.
//
// In TS you'd write (pseudocode):
// ```ts
// <div style={{ flexDirection: "column" }}>
// ```
import androidx.compose.foundation.layout.Column

// What:     `import androidx.compose.foundation.layout.WindowInsets` brings in the areas the system draws over.
// Why:      The page keeps clear of the bars.
//
// In TS you'd write (pseudocode):
// ```ts
// env(safe-area-inset-top)
// ```
import androidx.compose.foundation.layout.WindowInsets

// What:     `import androidx.compose.foundation.layout.fillMaxSize` brings in the modifier that takes all space.
// Why:      The page fills its pane.
//
// In TS you'd write (pseudocode):
// ```ts
// height: "100%", width: "100%"
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.foundation.layout.fillMaxWidth` brings in the modifier that takes all width.
// Why:      Containers span the pane.
//
// In TS you'd write (pseudocode):
// ```ts
// width: "100%"
// ```
import androidx.compose.foundation.layout.fillMaxWidth

// What:     `import androidx.compose.foundation.layout.navigationBars` brings in the inset of the navigation bar.
// Why:      The last entry stays above it.
//
// In TS you'd write (pseudocode):
// ```ts
// env(safe-area-inset-bottom)
// ```
import androidx.compose.foundation.layout.navigationBars

// What:     `import androidx.compose.foundation.layout.padding` brings in the modifier that adds inner space.
// Why:      The group keeps the Settings margin.
//
// In TS you'd write (pseudocode):
// ```ts
// padding
// ```
import androidx.compose.foundation.layout.padding

// What:     `import androidx.compose.foundation.layout.statusBars` brings in the inset of the status bar.
// Why:      The header starts below it.
//
// In TS you'd write (pseudocode):
// ```ts
// env(safe-area-inset-top)
// ```
import androidx.compose.foundation.layout.statusBars

// What:     `import androidx.compose.foundation.layout.windowInsetsPadding` brings in padding taken from an inset.
// Why:      It applies the navigation inset.
//
// In TS you'd write (pseudocode):
// ```ts
// paddingBottom: inset
// ```
import androidx.compose.foundation.layout.windowInsetsPadding

// What:     `import androidx.compose.foundation.layout.windowInsetsTopHeight` brings in a height taken from an inset.
// Why:      The spacer above the header is as tall as the status bar.
//
// In TS you'd write (pseudocode):
// ```ts
// height: inset
// ```
import androidx.compose.foundation.layout.windowInsetsTopHeight

// What:     `import androidx.compose.foundation.rememberScrollState` brings in the kept scroll position.
// Why:      Large text makes the page taller than the window.
//
// In TS you'd write (pseudocode):
// ```ts
// useRef(scrollTop)
// ```
import androidx.compose.foundation.rememberScrollState

// What:     `import androidx.compose.foundation.verticalScroll` brings in the modifier that scrolls downwards.
// Why:      Every entry stays reachable.
//
// In TS you'd write (pseudocode):
// ```ts
// overflowY: "auto"
// ```
import androidx.compose.foundation.verticalScroll

// What:     `import androidx.compose.material3.MaterialTheme` brings in the colours and text sizes in use.
// Why:      The page takes no colour or size of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// useTheme()
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.runtime.Composable` brings in the annotation that marks a UI function.
// Why:      The page is one.
//
// In TS you'd write (pseudocode):
// ```ts
// // a React component
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.SideEffect` brings in a block run after each successful draw.
// Why:      The hinge bookkeeping forgets rows that are gone.
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(fn)
// ```
import androidx.compose.runtime.SideEffect

// What:     `import androidx.compose.runtime.derivedStateOf` brings in a value recomputed only when its inputs change.
// Why:      Scrolling redraws only when the hinge strip changes.
//
// In TS you'd write (pseudocode):
// ```ts
// computed(() => ...)
// ```
import androidx.compose.runtime.derivedStateOf

// What:     `import androidx.compose.runtime.getValue` brings in the reader that lets `by` unwrap a state.
// Why:      The hinge strip is read plainly.
//
// In TS you'd write (pseudocode):
// ```ts
// const [value] = state;
// ```
import androidx.compose.runtime.getValue

// What:     `import androidx.compose.runtime.remember` brings in keeps a value across redraws.
// Why:      The hinge bookkeeping is kept.
//
// In TS you'd write (pseudocode):
// ```ts
// useRef
// ```
import androidx.compose.runtime.remember

// What:     `import androidx.compose.ui.Modifier` brings in the chain of layout and drawing changes.
// Why:      The wide pane pads the page.
//
// In TS you'd write (pseudocode):
// ```ts
// style?: CSSProperties
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.semantics.paneTitle` brings in the spoken name of a region.
// Why:      TalkBack announces the page when it appears.
//
// In TS you'd write (pseudocode):
// ```ts
// aria-label
// ```
import androidx.compose.ui.semantics.paneTitle

// What:     `import androidx.compose.ui.semantics.semantics` brings in the modifier that sets what accessibility reads.
// Why:      It carries the pane title.
//
// In TS you'd write (pseudocode):
// ```ts
// aria-*
// ```
import androidx.compose.ui.semantics.semantics

// What:     `import androidx.compose.ui.unit.dp` brings in the density-independent length unit.
// Why:      Lengths are given in it.
//
// In TS you'd write (pseudocode):
// ```ts
// px
// ```
import androidx.compose.ui.unit.dp

// What:     `import dev.monochromatic.musicplayer.core.PERMISSIONS_BACK_DESCRIPTION` brings in the Back button's
//           words, from this project.
// Why:      The header needs them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ... } from "./core/PermissionsModel";
// ```
import dev.monochromatic.musicplayer.core.PERMISSIONS_BACK_DESCRIPTION

// What:     `import dev.monochromatic.musicplayer.core.PERMISSIONS_TITLE` brings in the page title.
// Why:      Header and pane title show it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ... } from "./core/PermissionsModel";
// ```
import dev.monochromatic.musicplayer.core.PERMISSIONS_TITLE

// What:     `import dev.monochromatic.musicplayer.core.PERMISSION_ALLOWED_TEXT` brings in the words for a held
//           permission.
// Why:      An entry says its state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ... } from "./core/PermissionsModel";
// ```
import dev.monochromatic.musicplayer.core.PERMISSION_ALLOWED_TEXT

// What:     `import dev.monochromatic.musicplayer.core.PERMISSION_NOT_ALLOWED_TEXT` brings in the words for a
//           permission not held.
// Why:      An entry says its state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ... } from "./core/PermissionsModel";
// ```
import dev.monochromatic.musicplayer.core.PERMISSION_NOT_ALLOWED_TEXT

// What:     `import dev.monochromatic.musicplayer.core.PermissionKind` brings in the two entries.
// Why:      The page draws one row each.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionKind } from "./core/PermissionsModel";
// ```
import dev.monochromatic.musicplayer.core.PermissionKind

// What:     `import dev.monochromatic.musicplayer.core.SETTINGS_PAGE_MARGIN_DP` brings in the Settings page margin.
// Why:      The group lines up with Settings.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ... } from "./core/SettingsLayout";
// ```
import dev.monochromatic.musicplayer.core.SETTINGS_PAGE_MARGIN_DP

// What:     `import dev.monochromatic.musicplayer.core.SETTINGS_ROW_GAP_DP` brings in the gap between rows of a group.
// Why:      The two entries are one group.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ... } from "./core/SettingsLayout";
// ```
import dev.monochromatic.musicplayer.core.SETTINGS_ROW_GAP_DP

// What:     `import dev.monochromatic.musicplayer.core.TabletopBand` brings in the hinge strip of a half-opened phone.
// Why:      No entry's text may lie on it (E3).
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TabletopBand } from "./core/Tabletop";
// ```
import dev.monochromatic.musicplayer.core.TabletopBand

// What:     `import dev.monochromatic.musicplayer.core.TabletopRowHop` brings in the strip a form opens at the band.
// Why:      Rows below it move down (E3).
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TabletopRowHop } from "./core/TabletopRowHop";
// ```
import dev.monochromatic.musicplayer.core.TabletopRowHop

// What:     `import dev.monochromatic.musicplayer.core.settingsRowRadii` brings in the corner radii of a row in a
//           group.
// Why:      The entries round like Settings rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { settingsRowRadii } from "./core/SettingsLayout";
// ```
import dev.monochromatic.musicplayer.core.settingsRowRadii

// What:     `@Composable internal fun permissionsPage(...)` draws the page from plain values. `internal` means
//           visible inside this Gradle module. `(PermissionKind) -> Unit` is a callback taking the pressed entry.
// Why:      A stateless page draws the same in the narrow form and in the right pane.
//
// In TS you'd write (pseudocode):
// ```ts
// function PermissionsPage({ allowed, onPress, onBack }) {
//   return <Page title="Permissions">{KINDS.map((k) => <LinkRow onClick={() => onPress(k)} />)}</Page>;
// }
// ```
/** Draws the Permissions page; [onBack] is null in the two-pane form, which has the list's own Back button. */
@Composable
internal fun permissionsPage(
    allowed: PermissionsAllowed,
    onPress: (PermissionKind) -> Unit,
    onBack: (() -> Unit)?,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier = modifier.fillMaxSize().background(canvasColor(dark = isPlayerInDarkTheme()))
            .semantics { paneTitle = PERMISSIONS_TITLE },
    ) {
        Box(modifier = Modifier.fillMaxWidth().windowInsetsTopHeight(WindowInsets.statusBars))
        if (onBack == null) {
            destinationHeader(
                title = PERMISSIONS_TITLE,
                backDescription = PERMISSIONS_BACK_DESCRIPTION,
                onBack = null,
                height = SETTINGS_HEADER_HEIGHT,
                startInset = 0.dp,
            )
        } else {
            settingsHeader(title = PERMISSIONS_TITLE, backDescription = PERMISSIONS_BACK_DESCRIPTION, onBack = onBack)
        }
        Column(
            modifier = Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState())
                .windowInsetsPadding(WindowInsets.navigationBars)
                .padding(horizontal = SETTINGS_PAGE_MARGIN_DP.dp),
            verticalArrangement = Arrangement.spacedBy(SETTINGS_ROW_GAP_DP.dp),
        ) {
            // What:     The same hinge bookkeeping as the Settings form, over these two rows (E3).
            // Why:      In tabletop posture a row whose text would lie on the hinge moves below it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const hop = computed(() => textHop.hop(band));
            // ```
            /** Hinge band of tabletop posture, or null when the window is not half-opened. */
            val tabletopBand: TabletopBand? = LocalTabletopBand.current
            /** Where the rows' texts laid out. */
            val textHop = remember { TabletopChildHop() }
            /** The strip this page opens at the band. */
            val hop: TabletopRowHop by remember(textHop, tabletopBand) {
                derivedStateOf { textHop.hop(band = tabletopBand) }
            }
            SideEffect {
                textHop.retain(children = PermissionKind.entries.indices.toSet())
            }
            // What:     `forEachIndexed` loops with the position; `{ index, kind -> ... }` is the loop body.
            // Why:      The position picks the corner radii and numbers the row for the hinge.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // KINDS.forEach((kind, index) => ...)
            // ```
            PermissionKind.entries.forEachIndexed { index, kind ->
                /** Whether this entry's permission is allowed now. */
                val held: Boolean = when (kind) {
                    PermissionKind.MUSIC -> allowed.music
                    PermissionKind.NOTIFICATIONS -> allowed.notifications
                }
                Box(modifier = Modifier.tabletopRowOffset(child = index, hop = hop)) {
                    settingsLinkRow(
                        icon = when (kind) {
                            PermissionKind.MUSIC -> SETTINGS_MUSIC_ACCESS_ICON
                            PermissionKind.NOTIFICATIONS -> SETTINGS_NOTIFICATIONS_ICON
                        },
                        title = kind.title,
                        supportingText = kind.explanation,
                        statusText = if (held) PERMISSION_ALLOWED_TEXT else PERMISSION_NOT_ALLOWED_TEXT,
                        // What:     `Int.MAX_VALUE` is the largest 32-bit integer.
                        // Why:      The explanation is never cut, at any text size.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // maxLines: Number.MAX_SAFE_INTEGER
                        // ```
                        textLines = Int.MAX_VALUE,
                        radii = settingsRowRadii(index = index, count = PermissionKind.entries.size),
                        selected = null,
                        textEndExtra = 0.dp,
                        textBounds = Modifier.tabletopChildBounds(child = index, hop = textHop, drawnUnder = hop),
                        onClick = { onPress(kind) },
                    )
                }
            }
        }
    }
}
