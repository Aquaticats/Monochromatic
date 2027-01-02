// What:     `package dev.monochromatic.musicplayer` places this host beside the screens and theme it answers from.
// Why:      generated screens live in the same app module and read the same fonts, theme, fold and system settings.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.foundation.isSystemInDarkTheme` reads the system's dark appearance.
// Why:      the generated standard Palette global's color-scheme must follow the system appearance.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isSystemInDarkTheme } from '@compose/foundation';
// ```
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography

// What:     `import androidx.compose.foundation.layout.WindowInsets` and `safeDrawing` read the window's
//           unobscured edges.
// Why:      generated popups and the host answers stay clear of the system bars, cutouts and the keyboard.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WindowInsets } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.safeDrawing

// What:     `import androidx.compose.runtime.Composable` marks the host that wraps a generated screen.
// Why:      the host reads Compose locals and platform state during composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.CompositionLocalProvider` supplies the host answers and font host to a
//           screen.
// Why:      generated screens read both through composition locals.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
// What:     `import androidx.compose.runtime.ProvidableCompositionLocal` and `compositionLocalOf` make a context value.
// Why:      a generated screen host tells a host inside it that the answers are already given.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createContext } from 'react';
// ```
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.compositionLocalOf

// What:     `import androidx.compose.runtime.remember` keeps one font host across recompositions.
// Why:      the host object must not be rebuilt on every frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useMemo } from 'react';
// ```
import androidx.compose.runtime.remember
// What:     `import androidx.compose.runtime.snapshots.Snapshot` is one consistent view of every value Compose watches.
// Why:      the theme is written while composing, without the writer reading it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Snapshot } from '@compose/runtime';
// ```
import androidx.compose.runtime.snapshots.Snapshot

// What:     `import androidx.compose.ui.text.TextStyle` reads each Material role's size and line height.
// Why:      the generated Theme's line-height factors come from those Material roles.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle

// What:     `import androidx.compose.ui.graphics.Color` is the accent colour the host reports.
// Why:      HostAnswers.accentColor is a Compose colour and transparent means no accent.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What:     `import androidx.compose.ui.input.InputMode` names keyboard input and `LocalInputModeManager` reads which
//           input mode the window last saw.
// Why:      the shared focus rings draw only while the last input was the keyboard, and Android reports that mode here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { InputMode, useInputMode } from '@compose/ui';
// ```
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.platform.LocalInputModeManager

// What:     `import androidx.compose.ui.platform.LocalDensity` reads pixels per dp and the system text scale.
// Why:      text sizes, lengths and the optical size axes follow the device's own text curve.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity

import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection

// What:     `import dev.monochromatic.musicplayer.generated.support.SlintTextScaleArea` is the shared text-scale host
//           area.
// Why:      the host sets the Sp table from Android's curve and provides font scale one to the generated screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SlintTextScaleArea } from './generated/support/SlintTextScale';
// ```
import dev.monochromatic.musicplayer.generated.support.SlintTextScaleArea

// What:     `import androidx.compose.ui.platform.LocalWindowInfo` reads the window's size in dp.
// Why:      popups and the host answers clamp against the window's real size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalWindowInfo } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalWindowInfo

// What:     `import dev.monochromatic.musicplayer.generated.support.slintSpAt` converts Sp base sizes by Android's
//           curve.
// Why:      the generated Sp table's `to` side takes the outer-scale length of each base size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { slintSpAt } from './generated/support/SlintTextScale';
// ```
import dev.monochromatic.musicplayer.generated.support.slintSpAt

// What:     `import androidx.compose.ui.text.font.FontFamily` is Compose's font family type.
// Why:      the font host returns the bundled Roboto Flex family with the requested axes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FontFamily } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.FontFamily

// What:     `import androidx.compose.ui.unit.Density` is the type of the device density and font scale.
// Why:      turning sp sizes and pixels into Slint's logical pixels takes the same density object.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Density } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density

// What:     `import androidx.compose.ui.unit.LayoutDirection` names left-to-right and right-to-left.
// Why:      the host compares the composition's reading direction with its right-to-left value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LayoutDirection } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.LayoutDirection

// What:     `import dev.monochromatic.musicplayer.core.CreaseState` carries the fold the screen is in.
// Why:      Slint's `Fold` global and the host's fold answers follow the same window layout report.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CreaseState } from './core/CreaseReading';
// ```
import dev.monochromatic.musicplayer.core.CreaseState

// What:     `import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX` is the least fold clearance in pixels.
// Why:      the generated fold band keeps the same physical floor the handwritten screens keep.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CREASE_FLOOR_WIDTH_PX } from './core/SettingsPaneSplit';
// ```
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX

// What:     `import dev.monochromatic.musicplayer.generated.Focus` is the generated `.slint` Focus global.
// Why:      the host tells the shared focus rings whether the last input was a keyboard.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Focus } from './generated/Focus';
// ```
import dev.monochromatic.musicplayer.generated.Focus

// What:     `import dev.monochromatic.musicplayer.generated.Fold` is the generated `.slint` Fold global.
// Why:      a generated screen reads the fold rectangle through this object.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Fold } from './generated/Fold';
// ```
import dev.monochromatic.musicplayer.generated.Fold

// What:     `import dev.monochromatic.musicplayer.generated.LastInput` is the generated `.slint` LastInput global.
// Why:      a generated scrollbar reads which kind of input the lists last saw from this object.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LastInput } from './generated/LastInput';
// ```
import dev.monochromatic.musicplayer.generated.LastInput

// What:     `import dev.monochromatic.musicplayer.generated.S_RoleSet` is the generated `.slint` RoleSet struct.
// Why:      the generated Theme global's dark and light roles use this type.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { S_RoleSet } from './generated/PermissionsPage';
// ```
import dev.monochromatic.musicplayer.generated.S_RoleSet

// What:     `import dev.monochromatic.musicplayer.generated.Sp` is the generated `.slint` Sp global.
// Why:      the host fills its `to` sizes from Android's own text size curve.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Sp } from './generated/Sp';
// ```
import dev.monochromatic.musicplayer.generated.Sp

// What:     `import dev.monochromatic.musicplayer.generated.Theme` is the generated `.slint` Theme global.
// Why:      a generated screen takes its colours from this object.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Theme } from './generated/Theme';
// ```
import dev.monochromatic.musicplayer.generated.Theme

// What:     `import dev.monochromatic.musicplayer.generated.support.HostAnswers` is the support's host answer
//           interface.
// Why:      the generated screen asks for text scale, motion, accent, window, insets and fold through these properties.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { HostAnswers } from './generated/support/Props';
// ```
import dev.monochromatic.musicplayer.generated.support.HostAnswers

// What:     `import dev.monochromatic.musicplayer.generated.support.LocalSlintContext` carries the host answers.
// Why:      a generated screen reads them from this composition local.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalSlintContext } from './generated/support/Props';
// ```
import dev.monochromatic.musicplayer.generated.support.LocalSlintContext

// What:     `import dev.monochromatic.musicplayer.generated.support.LocalSlintFontHost` carries the font host.
// Why:      a generated text asks this host for a family by name and axes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalSlintFontHost } from './generated/support/SlintFonts';
// ```
import dev.monochromatic.musicplayer.generated.support.LocalSlintFontHost

// What:     `import dev.monochromatic.musicplayer.generated.support.Prop` is one generated Slint property.
// Why:      a screen's own reduced-motion property is a generated Prop the host writes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Prop } from './generated/support/Props';
// ```
import dev.monochromatic.musicplayer.generated.support.Prop

// What:     `import dev.monochromatic.musicplayer.generated.support.SlintContext` is the value every generated screen
//           reads.
// Why:      the host supplies one context holding the platform answers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SlintContext } from './generated/support/Props';
// ```
import dev.monochromatic.musicplayer.generated.support.SlintContext

// What:     `import dev.monochromatic.musicplayer.generated.support.SlintFontHost` answers one font request.
// Why:      the app's Roboto Flex family replaces the generated screen's font request.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SlintFontHost } from './generated/support/SlintFonts';
// ```
import dev.monochromatic.musicplayer.generated.support.SlintFontHost

// What:     `import dev.monochromatic.musicplayer.generated.support.SlintFontRequest` names one family and its axes.
// Why:      the host translates each request into a Roboto Flex family with those axes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SlintFontRequest } from './generated/support/SlintFonts';
// ```
import dev.monochromatic.musicplayer.generated.support.SlintFontRequest

// What:     `import dev.monochromatic.musicplayer.generated.support.SlintPlatform` holds the standard Palette's answer.
// Why:      the generated Theme global reads the system's dark appearance from this support object.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SlintPlatform } from './generated/support/SlintPlatform';
// ```
import dev.monochromatic.musicplayer.generated.support.SlintPlatform

// What:     `import dev.monochromatic.musicplayer.theme.RoleSet` is one scheme's derived colour roles.
// Why:      the generated `Theme` global takes its two schemes from the shared palette.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RoleSet } from './theme/RoleSet';
// ```
import dev.monochromatic.musicplayer.theme.RoleSet

// What:     `import dev.monochromatic.musicplayer.theme.ThemePalette` types the shared dark and light role sets.
// Why:      the helper before generated screen state takes the palette the host reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ThemePalette } from './theme/ThemePalette';
// ```
import dev.monochromatic.musicplayer.theme.ThemePalette

// What: `private data class SlintFoldValues` holds the fold rectangle and flags written into the generated Fold global.
// Why: the fold calculation and the host's fold answers read the same one set of values.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintFoldValues = { known: boolean; left: number; top: number; right: number; bottom: number;
//   upright: boolean; separating: boolean; occluding: boolean };
// ```
/** The fold rectangle and flags in Slint's logical pixels. */
private data class SlintFoldValues(
    /** Whether a fold rectangle is known for this window. */
    val known: Boolean = false,
    /** Left edge of the fold in logical pixels. */
    val left: Float = 0f,
    /** Top edge of the fold in logical pixels. */
    val top: Float = 0f,
    /** Right edge of the fold in logical pixels. */
    val right: Float = 0f,
    /** Bottom edge of the fold in logical pixels. */
    val bottom: Float = 0f,
    /** True for an upright fold, false for a lying one. */
    val upright: Boolean = true,
    /** True when the fold separates the window into two areas. */
    val separating: Boolean = false,
    /** True when the fold hides pixels under it. */
    val occluding: Boolean = false,
)

/**
 * Roboto Flex's ascent plus descent divided by its units per em, from the bundled font's hhea metrics.
 *
 * The hhea table gives ascent 1900 and descent -500 over 2048 units
 * (`package/font/roboto-flex/android-res/font/roboto_flex.ttf`).
 */
private const val ROBOTO_FLEX_NATURAL_LINE_HEIGHT_RATIO: Float = 2400f / 2048f

/**
 * Returns the factor that turns Roboto Flex's natural line height into the line height of [style].
 *
 * A generated screen keeps Android's line spacing while the desktop keeps the font's own.
 */
internal fun lineHeightFactor(style: TextStyle): Float {
    /** The role's size in sp at 100 percent. */
    val size = style.fontSize.value
    /** The role's line height in sp at 100 percent. */
    val line = style.lineHeight.value
    // A role without a usable line height keeps the font's natural line height.
    if (size <= 0f || line <= 0f || !line.isFinite()) {
        return 1f
    }
    return (line / size) / ROBOTO_FLEX_NATURAL_LINE_HEIGHT_RATIO
}

/** Writes the line-height factor of each role of [typography] into the generated Theme, where it differs. */
internal fun applyGeneratedLineHeightFactors(typography: Typography) {
    /** The body large role's line-height factor. */
    val bodyLargeLineFactor = lineHeightFactor(typography.bodyLarge)
    if (Theme.bodyLargeLineFactor.value != bodyLargeLineFactor) {
        Theme.bodyLargeLineFactor.value = bodyLargeLineFactor
    }
    /** The body medium role's line-height factor. */
    val bodyMediumLineFactor = lineHeightFactor(typography.bodyMedium)
    if (Theme.bodyMediumLineFactor.value != bodyMediumLineFactor) {
        Theme.bodyMediumLineFactor.value = bodyMediumLineFactor
    }
    /** The body small role's line-height factor. */
    val bodySmallLineFactor = lineHeightFactor(typography.bodySmall)
    if (Theme.bodySmallLineFactor.value != bodySmallLineFactor) {
        Theme.bodySmallLineFactor.value = bodySmallLineFactor
    }
    /** The title large role's line-height factor. */
    val titleLargeLineFactor = lineHeightFactor(typography.titleLarge)
    if (Theme.titleLargeLineFactor.value != titleLargeLineFactor) {
        Theme.titleLargeLineFactor.value = titleLargeLineFactor
    }
    /** The title medium role's line-height factor. */
    val titleMediumLineFactor = lineHeightFactor(typography.titleMedium)
    if (Theme.titleMediumLineFactor.value != titleMediumLineFactor) {
        Theme.titleMediumLineFactor.value = titleMediumLineFactor
    }
    /** The label large role's line-height factor. */
    val labelLargeLineFactor = lineHeightFactor(typography.labelLarge)
    if (Theme.labelLargeLineFactor.value != labelLargeLineFactor) {
        Theme.labelLargeLineFactor.value = labelLargeLineFactor
    }
}

// What: `private class RobotoFlexHost` answers every generated font request with the bundled Roboto Flex.
// Why: the player has one bundled font, and each requested optical size and grade selects its family axes.
//
// In TS you'd write (pseudocode):
// ```ts
// class RobotoFlexHost implements SlintFontHost { familyFor(request) { return robotoFlexFamily(axes); } }
// ```
/** Answers each generated font request with the bundled Roboto Flex at the requested axes. */
private class RobotoFlexHost : SlintFontHost {
    // What: `override fun familyFor(request)` builds the family for the request's axes.
    // Why: generated texts name sizes and axes but not the app's font resource.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // familyFor(request: SlintFontRequest): FontFamily { return robotoFlexFamily(axes); }
    // ```
    /** Returns Roboto Flex at the requested OpenType axis values. */
    override fun familyFor(request: SlintFontRequest): FontFamily =
        robotoFlexFamily(request.axes.map { axis -> axis.tag to axis.value })
}

// What: `internal data class GeneratedHostAnswers` carries one composition's answers to a generated screen.
// Why: HostAnswers is a plain interface, so the host holds the Compose values in one immutable record.
//
// In TS you'd write (pseudocode):
// ```ts
// class GeneratedHostAnswers implements HostAnswers { constructor(readonly ...); }
// ```
/** The host answers one composition of a generated screen reads. */
internal data class GeneratedHostAnswers(
    /** System text scale factor, 1 at 100 percent. */
    override val textScale: Float,
    /** True when the device reads right to left. */
    override val rightToLeft: Boolean,
    /** True only when the system's animator animations are switched off. */
    override val reducedMotion: Boolean,
    /** The system accent colour, transparent where the system has none. */
    override val accentColor: Color,
    /** Window width in logical pixels. */
    override val windowWidth: Float,
    /** Window height in logical pixels. */
    override val windowHeight: Float,
    /** Left unobscured edge inset in logical pixels. */
    override val insetLeft: Float,
    /** Right unobscured edge inset in logical pixels. */
    override val insetRight: Float,
    /** Top unobscured edge inset in logical pixels. */
    override val insetTop: Float,
    /** Bottom unobscured edge or keyboard inset in logical pixels. */
    override val insetBottom: Float,
    /** Left edge of an upright fold in logical pixels, or NaN when none. */
    override val foldLeft: Float,
    /** Right edge of an upright fold in logical pixels, or NaN when none. */
    override val foldRight: Float,
    /** Top edge of a lying fold in logical pixels, or NaN when none. */
    override val foldTop: Float,
    /** Bottom edge of a lying fold in logical pixels, or NaN when none. */
    override val foldBottom: Float,
) : HostAnswers

// What: `private fun slintFoldValues(...)` turns the window's crease report into Slint's Fold global values.
// Why: the handwritten screens read the same vertical fold bounds and tabletop band from one report.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintFoldValues(fold: CreaseState, densityValue: number, width: number, height: number): SlintFoldValues {
//   ...
// }
// ```
/** Returns the fold rectangle and flags for one window report in logical pixels. */
private fun slintFoldValues(
    fold: CreaseState,
    densityValue: Float,
    windowWidth: Float,
    windowHeight: Float,
): SlintFoldValues {
    /** The vertical fold the layout reported, when there is one. */
    val vertical = fold.fold
    if (vertical != null) {
        return SlintFoldValues(
            known = true,
            left = vertical.leftPx / densityValue,
            top = vertical.topPx / densityValue,
            right = vertical.rightPx / densityValue,
            bottom = vertical.bottomPx / densityValue,
            upright = true,
            separating = vertical.separating,
            occluding = vertical.occluding,
        )
    }
    /** The horizontal fold that makes tabletop posture, when it separates the window. */
    val horizontal = fold.horizontalFold
    if (horizontal != null && horizontal.separating) {
        return SlintFoldValues(
            known = true,
            left = horizontal.leftPx / densityValue,
            top = horizontal.topPx / densityValue,
            right = horizontal.rightPx / densityValue,
            bottom = horizontal.bottomPx / densityValue,
            upright = false,
            separating = true,
            occluding = horizontal.occluding,
        )
    }
    // Before the first layout report a hinge sensor says only that an upright crease crosses the middle.
    if (fold.present) {
        /** Middle of the window, where the hinge-sensor fallback places the crease. */
        val centre = windowWidth / 2f
        return SlintFoldValues(
            known = true,
            left = centre,
            right = centre,
            bottom = windowHeight,
            upright = true,
        )
    }
    return SlintFoldValues()
}

// What: `private fun RoleSet.toSlintRoleSet()` maps the shared crate's roles onto the generated RoleSet struct.
// Why: generated `.slint` files and handwritten Compose screens draw from the same derived roles (D219).
//
// In TS you'd write (pseudocode):
// ```ts
// function toSlintRoleSet(roles: RoleSet): S_RoleSet {
//   return new S_RoleSet({ canvas: roles.canvas.toComposeColor(), ... });
// }
// ```
/** Returns the generated role record whose fields carry the shared palette's colours. */
private fun RoleSet.toSlintRoleSet(): S_RoleSet = S_RoleSet(
    canvas = canvas.toComposeColor(),
    currentRow = currentRow.toComposeColor(),
    deck = deck.toComposeColor(),
    error = error.toComposeColor(),
    errorContainer = errorContainer.toComposeColor(),
    matchFill = matchFill.toComposeColor(),
    onErrorContainer = onErrorContainer.toComposeColor(),
    onPrimary = onPrimary.toComposeColor(),
    onSecondaryContainer = onSecondaryContainer.toComposeColor(),
    onSurface = onSurface.toComposeColor(),
    onSurfaceVariant = onSurfaceVariant.toComposeColor(),
    outline = outline.toComposeColor(),
    outlineVariant = outlineVariant.toComposeColor(),
    primary = primary.toComposeColor(),
    secondaryContainer = secondaryContainer.toComposeColor(),
    secondaryContainerHovered = secondaryContainerHovered.toComposeColor(),
    secondaryContainerPressed = secondaryContainerPressed.toComposeColor(),
    surfaceHigh = surfaceHigh.toComposeColor(),
)

// What: `private fun writeGeneratedFold(...)` fills Slint's Fold global from the window report.
// Why: generated screens read `Fold.band-top` and `Fold.split-x` from the same window report the handwritten
//      screens use, and the crease floor must be the same physical clearance.
//
// In TS you'd write (pseudocode):
// ```ts
// function writeGeneratedFold(fold, densityValue, width, height) {
//   const values = slintFoldValues(fold, densityValue, width, height);
//   Fold.known.value = values.known; ...; Fold.creaseFloor.value = CREASE_FLOOR_WIDTH_PX / densityValue;
// }
// ```
// What: `private fun ColorScheme.toSlintRoleSet()` reads the generated row roles a Material theme carries.
// Why: a list drawn under a caller's own Material scheme keeps that scheme's colours as its hand-written rows did.
//
// In TS you'd write (pseudocode):
// ```ts
// function toSlintRoleSet(scheme: ColorScheme): S_RoleSet {
//   return new S_RoleSet({ canvas: scheme.background, currentRow: scheme.surfaceContainerLow, ... });
// }
// ```
/** Returns the generated role record whose fields carry [this] Material scheme's colours. */
private fun androidx.compose.material3.ColorScheme.toSlintRoleSet(): S_RoleSet = S_RoleSet(
    canvas = background,
    currentRow = surfaceContainerLow,
    deck = surfaceVariant,
    error = error,
    errorContainer = errorContainer,
    matchFill = primaryContainer,
    onErrorContainer = onErrorContainer,
    onPrimary = onPrimary,
    onSecondaryContainer = onSecondaryContainer,
    onSurface = onSurface,
    onSurfaceVariant = onSurfaceVariant,
    outline = outline,
    outlineVariant = outlineVariant,
    primary = primary,
    secondaryContainer = secondaryContainer,
    secondaryContainerHovered = secondaryContainer,
    secondaryContainerPressed = secondaryContainer,
    surfaceHigh = surfaceContainer,
)

/** Writes the window's fold rectangle, flags and physical crease floor into the generated Fold global. */
private fun writeGeneratedFold(
    fold: CreaseState,
    densityValue: Float,
    windowWidth: Float,
    windowHeight: Float,
) {
    /** The fold values both the generated global and the host's answers share. */
    val values = slintFoldValues(
        fold = fold,
        densityValue = densityValue,
        windowWidth = windowWidth,
        windowHeight = windowHeight,
    )
    if (Fold.known.value != values.known) Fold.known.value = values.known
    if (Fold.left.value != values.left) Fold.left.value = values.left
    if (Fold.top.value != values.top) Fold.top.value = values.top
    if (Fold.right.value != values.right) Fold.right.value = values.right
    if (Fold.bottom.value != values.bottom) Fold.bottom.value = values.bottom
    if (Fold.upright.value != values.upright) Fold.upright.value = values.upright
    if (Fold.separating.value != values.separating) Fold.separating.value = values.separating
    if (Fold.occluding.value != values.occluding) Fold.occluding.value = values.occluding
    /** The physical crease floor in logical pixels. */
    val floor = CREASE_FLOOR_WIDTH_PX / densityValue
    if (Fold.creaseFloor.value != floor) Fold.creaseFloor.value = floor
}

// What: `private val LocalStandingHostDensity` holds the density outside the generated screen that stands around a
//       place.
// Why: the whole window holds lists the app draws itself, and those draw generated rows again. A host inside a host
//      would
//      write the generated globals a second time, from a density whose text scale is already taken out.
//
// In TS you'd write (pseudocode):
// ```ts
// const StandingHostDensity = createContext<Density | null>(null);
// ```
/** Density with the system's text scale outside the generated screen around a place, or null outside every one. */
private val LocalStandingHostDensity: ProvidableCompositionLocal<Density?> = compositionLocalOf { null }

// What: `@Composable internal fun appDrawnInsideGenerated(content)` draws a part of the app's own inside a generated
//       screen.
// Why: a generated screen draws at text scale one because its lengths are scaled already; the app's own code measures
//      with the system's text scale.
//
// In TS you'd write (pseudocode):
// ```ts
// function AppDrawnInsideGenerated({ children }) {
// return <LocalDensity.Provider value={useContext(StandingHostDensity) ??
// useContext(LocalDensity)}>{children}</LocalDensity.Provider>;
// }
// ```
/** Draws [content], a part the app draws itself inside a generated screen, at the system's own text scale. */
@Composable
internal fun appDrawnInsideGenerated(
    // The part the app draws itself.
    content: @Composable () -> Unit,
) {
    CompositionLocalProvider(LocalDensity provides (LocalStandingHostDensity.current ?: LocalDensity.current)) {
        content()
    }
}

// What: `@Composable internal fun applyGeneratedThemeBeforeContent(...)` sets the generated theme's colors before a
//       screen
//       is built.
// Why: an animated fill starts from the color it finds, so it must find the right scheme. The values are written only
//      when
// one of them changed, and without the caller becoming a reader of them: a generated property also counts its writes,
//      and a caller that read the count would compose without end.
//
// In TS you'd write (pseudocode):
// ```ts
// function useGeneratedTheme({ palette, systemDark, inversionEnabled, materialRoles }) {
//   useMemo(() => writeTheme(...), [palette, systemDark, inversionEnabled, materialRoles]);
// }
// ```
/** Sets the generated theme's colors for a screen built after this call. */
@Composable
internal fun applyGeneratedThemeBeforeContent(
    // The shared palette's dark and light roles.
    palette: ThemePalette,
    // Whether the system appearance is dark.
    systemDark: Boolean,
    // Whether the player inverts the system appearance.
    inversionEnabled: Boolean,
    // The Material scheme's roles for a generated row inside a hand-written screen, or null for the palette's.
    materialRoles: S_RoleSet? = null,
) {
    /** The roles of the dark scheme. */
    val darkRoles: S_RoleSet = materialRoles ?: palette.dark.toSlintRoleSet()
    /** The roles of the light scheme. */
    val lightRoles: S_RoleSet = materialRoles ?: palette.light.toSlintRoleSet()
    remember(darkRoles, lightRoles, systemDark, inversionEnabled) {
        Snapshot.withoutReadObservation {
            if (SlintPlatform.systemDark != systemDark) SlintPlatform.systemDark = systemDark
            if (Theme.darkRoles.value != darkRoles) Theme.darkRoles.value = darkRoles
            if (Theme.lightRoles.value != lightRoles) Theme.lightRoles.value = lightRoles
            if (Theme.invertTheme.value != inversionEnabled) Theme.invertTheme.value = inversionEnabled
        }
        darkRoles
    }
}

// What: `@Composable internal fun generatedScreenHost(...)` gives a generated screen every answer its host asks for.
// Why: every generated screen call wraps itself in this one place, so it draws in the app's font, theme, text
//      curve, fold, window size, insets and motion answers and follows changes while it is open.
//
// In TS you'd write (pseudocode):
// ```ts
// function generatedScreenHost({ fold, reducedMotionProperty, children }) {
//   syncGlobals(fold, ...);
//   return <HostContext.Provider value={answers}>
//     <FontHost.Provider value={font}>{children}</FontHost.Provider>
//   </HostContext.Provider>;
// }
// ```
/**
 * Runs [content], a generated screen, under the Android app's answers to every host question it asks.
 *
 * @param fold the window's fold report, read from the platform unless a test supplies one
 * @param reducedMotionProperty the screen's own `reduced-motion` property, when it has one
 * @param fromMaterialScheme true when the generated colours should come from the current Material theme
 * @param content the generated screen to draw
 */
@Composable
internal fun generatedScreenHost(
    // The window's fold report; the platform detector reads it unless a test supplies one.
    fold: CreaseState = rememberCrease(),
    // The generated screen's own `reduced-motion` property, when it has one.
    reducedMotionProperty: Prop<Boolean>? = null,
    // True when a generated row inside a hand-written screen takes the current Material scheme's roles.
    fromMaterialScheme: Boolean = false,
    // The generated screen drawn under these answers.
    content: @Composable () -> Unit,
) {
    /** Density outside the generated screen this one stands in, or null when this is the outer one. */
    val standing: Density? = LocalStandingHostDensity.current
    if (standing != null) {
        // The outer host gave every answer; only its text scale of one is set again for the generated part, and a
        // nested screen's own reduced-motion property still follows the system's motion scales.
        /** Whether big movements move in this window, as BigMotion.kt reads the three system scales. */
        val bigMotion: Boolean = rememberBigMotion().value
        remember(reducedMotionProperty, bigMotion) {
            if (reducedMotionProperty != null) {
                Snapshot.withoutReadObservation {
                    if (reducedMotionProperty.value != !bigMotion) {
                        reducedMotionProperty.value = !bigMotion
                    }
                }
            }
            bigMotion
        }
        CompositionLocalProvider(LocalDensity provides remember(standing) { Density(standing.density, 1f) }) {
            content()
        }
        return
    }
    /** Device density and system text scale of this window. */
    val density: Density = LocalDensity.current
    /** Material text roles drawn in Roboto Flex at the size each is drawn in. */
    val typography = remember(density) { playerTypography(density) }
    /** Reading direction of this window. */
    val direction: LayoutDirection = LocalLayoutDirection.current
    /** Kind of input the lists last saw, touch unless a keyboard or mouse drove them. */
    val inputMode: InputMode = LocalInputModeManager.current.inputMode
    /** Size of this window in dp, which Slint calls logical pixels. */
    val windowInfo = LocalWindowInfo.current
    /** The shared crate's derived roles for both schemes. */
    val palette = LocalThemePalette.current
    /** Roles of the current Material scheme for a generated row inside a hand-written screen, or null. */
    val materialSchemeRoles: S_RoleSet? = if (fromMaterialScheme) {
        MaterialTheme.colorScheme.toSlintRoleSet()
    } else {
        null
    }
    /** The system accent colour, transparent when the system has none. */
    val accentColor: Color = LocalThemeAccentColor.current
    /** Whether the player currently inverts the system appearance. */
    val inversion = LocalThemeInversion.current
    /** Whether the system appearance is dark. */
    val systemDark: Boolean = isSystemInDarkTheme()
    /** Whether the last input in this window was the keyboard, which shows the shared focus rings. */
    val keyboardInput: Boolean = LocalInputModeManager.current.inputMode == InputMode.Keyboard
    /** Whether big movements move, as BigMotion.kt reads the three system scales. */
    val bigMotion: Boolean = rememberBigMotion().value
    /** Whether the animator animations are off, which is Slint's reduced-motion answer. */
    val animatorOff: Boolean = rememberReducedMotion().value
    /** Window width in logical pixels. */
    val windowWidth: Float = windowInfo.containerDpSize.width.value
    /** Window height in logical pixels. */
    val windowHeight: Float = windowInfo.containerDpSize.height.value
    /** Unobscured edges of the window in physical pixels. */
    val safeDrawing = WindowInsets.safeDrawing
    /** Unobscured left edge in logical pixels. */
    val insetLeft: Float = safeDrawing.getLeft(density, direction) / density.density
    /** Unobscured right edge in logical pixels. */
    val insetRight: Float = safeDrawing.getRight(density, direction) / density.density
    /** Unobscured top edge in logical pixels. */
    val insetTop: Float = safeDrawing.getTop(density) / density.density
    /** Unobscured bottom edge or keyboard in logical pixels. */
    val insetBottom: Float = safeDrawing.getBottom(density) / density.density
    /** Fold values of this window in logical pixels. */
    val foldValues: SlintFoldValues = slintFoldValues(
        fold = fold,
        densityValue = density.density,
        windowWidth = windowWidth,
        windowHeight = windowHeight,
    )
    applyGeneratedThemeBeforeContent(
        palette = palette,
        systemDark = systemDark,
        inversionEnabled = inversion.enabled,
        materialRoles = materialSchemeRoles,
    )
    // The theme's line-height factors are the same at every density, so they are written once for each screen, before
    // its content and without observing the reads, as SlintTextScaleArea does for its table.
    remember {
        Snapshot.withoutReadObservation { applyGeneratedLineHeightFactors(typography) }
        typography
    }
    // The screen's own reduced-motion property follows what BigMotion.kt knows, when it has one. Written before
    // content, and only when the value changes, so the first layout already has it and a standing screen comes to rest.
    remember(reducedMotionProperty, bigMotion) {
        if (reducedMotionProperty != null) {
            Snapshot.withoutReadObservation {
                if (reducedMotionProperty.value != !bigMotion) {
                    reducedMotionProperty.value = !bigMotion
                }
            }
        }
        bigMotion
    }
    // The generated Fold global from the window's own fold report. Written before content and only when its inputs
    // change, so the first layout already has it and a standing screen comes to rest.
    remember(fold, density.density, windowWidth, windowHeight) {
        Snapshot.withoutReadObservation {
            writeGeneratedFold(
                fold = fold,
                densityValue = density.density,
                windowWidth = windowWidth,
                windowHeight = windowHeight,
            )
        }
        fold
    }
    // The generated LastInput global from the window's last input kind, so a scrollbar fades under a finger.
    /** Whether the last input was a finger on the touch screen. */
    val touchInput: Boolean = inputMode == InputMode.Touch
    remember(touchInput) {
        Snapshot.withoutReadObservation {
            if (LastInput.touch.value != touchInput) LastInput.touch.value = touchInput
        }
        touchInput
    }
    // The shared focus rings follow the window's input mode: keyboard focus shows them, a pointer hides them.
    remember(keyboardInput) {
        Snapshot.withoutReadObservation {
            if (Focus.ringVisible.value != keyboardInput) Focus.ringVisible.value = keyboardInput
        }
        keyboardInput
    }
    /** The host answers read by generated screens and their support. */
    val answers: HostAnswers = GeneratedHostAnswers(
        textScale = density.fontScale,
        rightToLeft = direction == LayoutDirection.Rtl,
        reducedMotion = animatorOff,
        accentColor = accentColor,
        windowWidth = windowWidth,
        windowHeight = windowHeight,
        insetLeft = insetLeft,
        insetRight = insetRight,
        insetTop = insetTop,
        insetBottom = insetBottom,
        foldLeft = if (foldValues.known && foldValues.upright) foldValues.left else Float.NaN,
        foldRight = if (foldValues.known && foldValues.upright) foldValues.right else Float.NaN,
        foldTop = if (foldValues.known && !foldValues.upright) foldValues.top else Float.NaN,
        foldBottom = if (foldValues.known && !foldValues.upright) foldValues.bottom else Float.NaN,
    )
    /** The one font host every generated text below asks for a family by name and axes. */
    val fontHost: SlintFontHost = remember { RobotoFlexHost() }
    CompositionLocalProvider(
        LocalSlintContext provides SlintContext(answers),
        LocalSlintFontHost provides fontHost,
        LocalStandingHostDensity provides density,
    ) {
        // The generated Sp table holds outer-scale lengths and the screen draws with font scale one.
        /** The lengths Android's own text curve makes of the base sizes at this scale. */
        val spTo: List<Float> = slintSpAt(density, Sp.from.value)
        SlintTextScaleArea(
            density = density,
            table = spTo,
            applyTable = { table -> Sp.to.value = table },
        ) {
            content()
        }
    }
}
