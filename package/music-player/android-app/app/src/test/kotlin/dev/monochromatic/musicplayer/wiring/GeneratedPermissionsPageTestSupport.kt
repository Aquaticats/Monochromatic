// What:     `package ...wiring` places these helpers beside the Robolectric wiring tests that use them.
// Why:      the generated Permissions page tests share one page setup, one accent-bearing context and one pixel reader.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `import android.content.Context` gives the context wrapper its base.
// Why:      the wrapper intercepts only the system accent colour resource.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from 'android/content';
// ```
import android.content.Context

// What:     `import android.content.ContextWrapper` lets the test replace one context answer.
// Why:      the accent root comes from `Context.getColor` of the system accent resource.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ContextWrapper } from 'android/content';
// ```
import android.content.ContextWrapper

// What:     `import android.content.res.Resources` is the resource table the accent override sits in.
// Why:      `Context.getColor` is final and reads the resource table, so the test wraps the table.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Resources } from 'android/content/res';
// ```
import android.content.res.Resources

// What:     `import androidx.compose.material3.Text` draws a host answer probe as ordinary text.
// Why:      the test reads drawn text, not the function that produced it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text } from '@compose/material3';
// ```
import androidx.compose.material3.Text

// What:     `import androidx.compose.runtime.Composable` marks the probe composable.
// Why:      it reads the host answers from the composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.getValue` and `setValue` drive Compose state in the test fixtures.
// Why:      window size and density changes must recompose the screen while it stands.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation for Compose state
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.Modifier` attaches the probe's test tag.
// Why:      the test finds the drawn probe by one tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.graphics.toArgb` compares a captured pixel with an expected ARGB colour.
// Why:      the tests check the drawn screen's colours.
//
// In TS you'd write (pseudocode):
// ```ts
// // Pixel colour readback.
// ```
import androidx.compose.ui.graphics.toArgb

// What:     `import androidx.compose.ui.graphics.toPixelMap` reads captured pixels.
// Why:      a drawn colour is read from the rendered image.
//
// In TS you'd write (pseudocode):
// ```ts
// // image.toPixelMap() reads pixels.
// ```
import androidx.compose.ui.graphics.toPixelMap

// What:     `import androidx.compose.ui.platform.WindowInfo` is the interface the window size fixture implements.
// Why:      a test can change the reported window size while the screen stands.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WindowInfo } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.WindowInfo

// What:     `import androidx.compose.ui.platform.testTag` names the probe node.
// Why:      `onNodeWithTag` finds the drawn probe.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.testTag

// What:     `import androidx.compose.ui.test.captureToImage` renders a tagged node to an image.
// Why:      the tests read the page's drawn pixels and text bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.captureToImage

// What:     `import androidx.compose.ui.test.junit4.ComposeContentTestRule` types the pixel helper.
// Why:      the helper runs on the Compose test fixture.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ComposeContentTestRule } from '@compose/ui/test/junit4';
// ```
import androidx.compose.ui.test.junit4.ComposeContentTestRule

// What:     `import androidx.compose.ui.test.onNodeWithTag` finds a generated element by its written id.
// Why:      every `.slint` element id becomes a Compose test tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.onNodeWithTag

// What:     `import androidx.compose.ui.unit.DpSize` and `dp` build the window size fixture.
// Why:      `WindowInfo.containerDpSize` is a DpSize in logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DpSize, dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp

// What:     `import dev.monochromatic.musicplayer.core.PERMISSION_ALLOWED_TEXT` is the state word the page shows.
// Why:      the generated row shows the same status words as the handwritten page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PERMISSION_ALLOWED_TEXT } from '../core/PermissionsModel';
// ```
import dev.monochromatic.musicplayer.core.PERMISSION_ALLOWED_TEXT

// What:     `import dev.monochromatic.musicplayer.core.PermissionKind` carries the notification explanation words.
// Why:      the generated row must say what the handwritten row says.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionKind } from '../core/PermissionsModel';
// ```
import dev.monochromatic.musicplayer.core.PermissionKind

// What:     `import dev.monochromatic.musicplayer.core.CreaseSource` and `CreaseState` name the no-fold window report.
// Why:      tests that do not exercise the fold pass one fixed report instead of reading the platform tracker.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CreaseState } from '../core/CreaseReading';
// ```
import dev.monochromatic.musicplayer.core.CreaseSource
import dev.monochromatic.musicplayer.core.CreaseState

// What:     `import dev.monochromatic.musicplayer.generated.PermissionsPageState` is the generated page's state.
// Why:      each test sets the notification row and status the Android page shows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionsPageState } from '../generated/PermissionsPage';
// ```
import dev.monochromatic.musicplayer.generated.PermissionsPageState

// What:     `import dev.monochromatic.musicplayer.generated.support.HostAnswers` is the answer interface the probe reads.
// Why:      the probe shows one host answer's drawn value.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { HostAnswers } from '../generated/support/Props';
// ```
import dev.monochromatic.musicplayer.generated.support.HostAnswers

// What:     `import dev.monochromatic.musicplayer.generated.support.LocalSlintContext` carries the host answers.
// Why:      the probe reads the answers the host supplied under the composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalSlintContext } from '../generated/support/Props';
// ```
import dev.monochromatic.musicplayer.generated.support.LocalSlintContext

// What:     `internal const val GENERATED_PAGE_TAG` names the box around a generated page.
// Why:      captureToImage finds the page by its tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const GENERATED_PAGE_TAG = 'generated-permissions-page';
// ```
/** Test tag of the box that holds a generated page. */
internal const val GENERATED_PAGE_TAG: String = "generated-permissions-page"

// What:     `internal const val HANDWRITTEN_PAGE_TAG` names the box around a handwritten page.
// Why:      the picture test captures the handwritten page beside the generated one.
//
// In TS you'd write (pseudocode):
// ```ts
// const HANDWRITTEN_PAGE_TAG = 'handwritten-permissions-page';
// ```
/** Test tag of the box that holds a handwritten page. */
internal const val HANDWRITTEN_PAGE_TAG: String = "handwritten-permissions-page"

// What:     `internal const val HOST_PROBE_TAG` names the text node that shows host answers.
// Why:      the host answer tests read the drawn text by tag.
//
// In TS you'd write (pseudocode):
// ```ts
// const HOST_PROBE_TAG = 'host-answer-probe';
// ```
/** Test tag of the text node showing host answers. */
internal const val HOST_PROBE_TAG: String = "host-answer-probe"

// What:     `internal const val INVERT_THEME_TAG` names the control that toggles the theme inversion.
// Why:      a real click on it changes the inverted theme while the page is open.
//
// In TS you'd write (pseudocode):
// ```ts
// const INVERT_THEME_TAG = 'toggle-invert-theme';
// ```
/** Test tag of the visible control that toggles the inverted theme. */
internal const val INVERT_THEME_TAG: String = "toggle-invert-theme"

// What:     `internal class AccentContext` serves a mutable system accent to the theme root.
// Why:      the test changes the system accent while the generated page stands.
//
// In TS you'd write (pseudocode):
// ```ts
// class AccentContext extends ContextWrapper { getResources() { return this.resources; } }
// ```
/** A context whose system accent colour resource the test changes while the screen stands. */
internal class AccentContext(
    // The application context every other resource comes from.
    base: Context,
    // The starting opaque ARGB system accent colour.
    initialAccent: Int,
) : ContextWrapper(base) {
    // What: `accentResources` is the resource table that serves the mutable accent colour.
    // Why: `Context.getColor` is final and asks `getResources().getColor` for the system accent.
    /** The resources wrapper that carries the mutable system accent colour. */
    val accentResources: AccentResources = AccentResources(base.resources, initialAccent)

    // What: `var accent` is the opaque ARGB colour served for the system accent resource.
    // Why: updating it and the configuration recomputes the theme palette.
    /** The opaque ARGB colour returned for the system accent resource. */
    var accent: Int
        get() = accentResources.accent
        set(value) {
            accentResources.accent = value
        }

    // What: `override fun getResources()` returns the accent-aware resource table.
    // Why: the final `Context.getColor` reads the system accent resource through this table.
    /** Returns the resource table that serves the mutable system accent. */
    override fun getResources(): Resources = accentResources
}

// What:     `internal class AccentResources` overrides the system accent colour resource.
// Why:      the theme root reads `android.R.color.system_accent1_500` from the resource table.
//
// In TS you'd write (pseudocode):
// ```ts
// class AccentResources extends Resources { getColor(id, theme) { return id === ACCENT ? this.accent : super.getColor(id, theme); } }
// ```
/** A resource table whose system accent colour resource is mutable. */
internal class AccentResources(
    // The base resources supplying every other value.
    base: Resources,
    // The starting opaque ARGB system accent colour.
    initialAccent: Int,
) : Resources(base.assets, base.displayMetrics, base.configuration) {
    // What: `var accent` is the opaque ARGB colour served for the system accent resource.
    // Why: changing it while the screen stands changes the derived theme palette.
    /** The opaque ARGB colour returned for the system accent resource. */
    var accent: Int = initialAccent

    // What: `override fun getColor(id, theme)` replaces only the system accent resource.
    // Why: the theme reads `android.R.color.system_accent1_500` as its root colour.
    /** Returns the mutable accent for the system accent resource and every other colour from the base table. */
    override fun getColor(id: Int, theme: Resources.Theme?): Int {
        if (id == android.R.color.system_accent1_500) {
            return accent
        }
        return super.getColor(id, theme)
    }

    // What: `override fun getColor(id)` replaces only the system accent resource for callers without a theme.
    // Why: the resource table's older colour getter must agree with the themed one.
    /** Returns the mutable accent for the system accent resource and every other colour from the base table. */
    override fun getColor(id: Int): Int {
        if (id == android.R.color.system_accent1_500) {
            return accent
        }
        return super.getColor(id)
    }
}

// What:     `internal class MutableWindowInfo` reports a window size the test changes.
// Why:      the host answers follow `WindowInfo.containerDpSize` while the screen stands.
//
// In TS you'd write (pseudocode):
// ```ts
// class MutableWindowInfo implements WindowInfo { size = new DpSize(411, 891); }
// ```
/** A window info whose reported size changes while a screen is composed. */
internal class MutableWindowInfo(
    // The starting window size in dp.
    initial: DpSize = DpSize(411.dp, 891.dp),
) : WindowInfo {
    // What: `var size` is the window size in dp read by the composition.
    // Why: it is Compose state so a change recomposes readers.
    /** Window size in dp as last set. */
    var size: DpSize by mutableStateOf(initial)

    // What: `override val containerDpSize` answers the current window size in dp.
    // Why: the host reads `LocalWindowInfo.current.containerDpSize` for windowWidth and windowHeight.
    /** The current window size in dp. */
    override val containerDpSize: DpSize
        get() = size

    // What: `override val isWindowFocused` says the test window stays focused.
    // Why: the interface requires the answer and no case checks focus.
    /** Whether the test window is focused. */
    override val isWindowFocused: Boolean
        get() = true
}

// What:     `internal fun generatedPermissionsState()` builds the page state the Android page shows.
// Why:      every test starts from the notification row, its allowed status and the Android explanation.
//
// In TS you'd write (pseudocode):
// ```ts
// function generatedPermissionsState(): PermissionsPageState { ... }
// ```
/** Returns a generated page state with the notification row on and Android's status and explanation words. */
internal fun generatedPermissionsState(): PermissionsPageState = PermissionsPageState().apply {
    // Show the notification row, as the Android page does.
    notificationsRow.value = true
    // Show the allowed status word the handwritten page shows.
    notificationsStatus.value = PERMISSION_ALLOWED_TEXT
    // Say what the Android notification permission explains.
    notificationsExplanation.value = PermissionKind.NOTIFICATIONS.explanation
}

// What:     `internal fun HostProbe(read)` draws one host answer inside the host's composition.
// Why:      the tests read host answers as drawn text, so a listener would see a changed answer.
//
// In TS you'd write (pseudocode):
// ```ts
// function HostProbe({ read }) { const host = useContext(SlintContext).host; return <Text>{read(host)}</Text>; }
// ```
/** Draws the text [read] builds from the host answers in force. */
@Composable
internal fun HostProbe(read: (HostAnswers) -> String) {
    /** The host answers supplied by the enclosing generated screen host. */
    val host = LocalSlintContext.current.host
    Text(text = read(host), modifier = Modifier.testTag(HOST_PROBE_TAG))
}

// What:     `internal fun ComposeContentTestRule.pixelAt(tag, x, y)` reads one drawn pixel of a tagged node.
// Why:      the tests check colours a listener sees from the rendered screen.
//
// In TS you'd write (pseudocode):
// ```ts
// function pixelAt(rule, tag, x, y): number { return rule.onNodeWithTag(tag).captureToImage().toPixelMap()[x, y].toArgb(); }
// ```
/** Returns the ARGB colour of pixel ([x], [y]) of the node tagged [tag]. */
internal fun ComposeContentTestRule.pixelAt(
    tag: String,
    x: Int,
    y: Int,
): Int = onNodeWithTag(tag, useUnmergedTree = true)
    .captureToImage()
    .toPixelMap()[x, y]
    .toArgb()

// What:     `internal fun flatCrease()` builds the no-fold report the host starts with.
// Why:      tests that do not exercise the fold keep the platform tracker out of their scene.
//
// In TS you'd write (pseudocode):
// ```ts
// function flatCrease(): CreaseState { return { present: false, fold: null, tabletopBand: null, ... }; }
// ```
/** Returns a window report with no fold. */
internal fun flatCrease(): CreaseState = CreaseState(
    present = false,
    reportedWidthPx = 0f,
    fold = null,
    source = CreaseSource.FOLDING_FEATURE,
    tabletopBand = null,
    horizontalFold = null,
)
