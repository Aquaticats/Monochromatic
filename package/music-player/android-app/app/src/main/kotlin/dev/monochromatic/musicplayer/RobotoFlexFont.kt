// One place for the app's Compose font: Roboto Flex from package/font/roboto-flex, with its optical size following
// each text style's own size and each weight through the weight axis, no letter spacing and fractional letter
// positions like the desktop. The material type ramp and the list names ask here, so every text draws with the same
// file (D218).

// What:     `package` places this file beside the theme that hands the typography to Compose.
// Why:      The theme and the list names both build Roboto Flex families, and they belong in the app module.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.material3.Typography` reads Material 3's fifteen text roles.
// Why:      The app's theme passes one typography whose roles each name Roboto Flex at their own size.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Typography } from "material3";
// ```
import androidx.compose.material3.Typography

// What:     `import androidx.compose.ui.text.TextStyle` is the type carrying a role's size, weight and family.
// Why:      Each role keeps its sizes and line heights and only swaps its font family for Roboto Flex.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextStyle } from "compose/ui/text";
// ```
import androidx.compose.ui.text.TextStyle

// What:     `import androidx.compose.ui.text.font.Font` is Compose's description of one font file and its axes.
// Why:      A variable font's weight, grade and optical size are set on its Font entries.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Font } from "compose/ui/text/font";
// ```
import androidx.compose.ui.text.font.Font

// What:     `import androidx.compose.ui.text.font.FontFamily` groups Font entries Compose selects between by weight.
// Why:      A text style asks for a weight, and the family holds one entry per weight the app uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FontFamily } from "compose/ui/text/font";
// ```
import androidx.compose.ui.text.font.FontFamily

// What:     `import androidx.compose.ui.text.font.FontStyle` names normal and italic faces.
// Why:      Roboto Flex stands upright here; the app asks for no italic face.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontStyle } from "compose/ui/text/font";
// ```
import androidx.compose.ui.text.font.FontStyle

// What:     `import androidx.compose.ui.text.font.FontVariation` builds the axis settings a variable font takes.
// Why:      Weight, optical size and grade are axes of the one Roboto Flex file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontVariation } from "compose/ui/text/font";
// ```
import androidx.compose.ui.text.font.FontVariation

// What:     `import androidx.compose.ui.text.font.FontWeight` names the weights the app asks for.
// Why:      Each family entry is selected by its weight and sets the same weight on the variable font.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FontWeight } from "compose/ui/text/font";
// ```
import androidx.compose.ui.text.font.FontWeight

// What:     `import androidx.compose.ui.text.style.TextMotion` selects how Compose places letters: `Static` snaps
//           them to whole pixels and `Animated` keeps fractional positions so they move smoothly.
// Why:      Slint draws fractional advances, so `TextMotion.Animated` makes the same words equally wide here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextMotion } from "compose/ui/text/style";
// ```
import androidx.compose.ui.text.style.TextMotion

// What:     `import androidx.compose.ui.unit.Density` is the density a text size resolves to its drawn size with.
// Why:      the optical size axis must carry the resolved drawn size so Compose's font cache separates text sizes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Density } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.Density

// What:     `import androidx.compose.ui.unit.TextUnit` is the size unit a text style carries.
// Why:      The optical size axis takes the role's text size in sp, as Compose states its roles.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextUnit } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.TextUnit

// What:     `import androidx.compose.ui.unit.sp` builds a text size or spacing in scaled pixels; `dp`, `em` and
//           `rem` are its unit siblings.
// Why:      Zero letter spacing is spelled `0.sp`; without it Material's roles add their own tracking.
//
// In TS you'd write (pseudocode):
// ```ts
// // Compose's sp constant is a number-with-unit helper, like `em(0)` in CSS-in-JS.
// ```
import androidx.compose.ui.unit.sp

// What:     `ROBOTO_FLEX_WEIGHTS` lists every weight the app's styles ask of Material roles and list names.
// Why:      Each weight needs an entry whose declared weight matches the request, so Compose never fakes bold.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROBOTO_FLEX_WEIGHTS = [400, 500, 600, 700];
// ```
/** The text weights the app asks for, each with its own entry in a Roboto Flex family. */
private val ROBOTO_FLEX_WEIGHTS: List<FontWeight> = listOf(
    FontWeight.Normal,
    FontWeight.Medium,
    FontWeight.SemiBold,
    FontWeight.Bold,
)

// What:     `robotoFlexFamily(fontSize, density, grade)` builds the Roboto Flex family for one text size and grade.
// Why:      Compose cannot set the optical size axis per text style, so each size gets the family whose axis equals its
//           drawn size; a grade above zero draws emphasis without moving any letter's width.
//
// In TS you'd write (pseudocode):
// ```ts
// function robotoFlexFamily(fontSize: TextUnit, density: Density, grade: number = 0): FontFamily {
//   return FontFamily(ROBOTO_FLEX_WEIGHTS.map((weight) => new Font(R.font.roboto_flex, weight, normal, {
//     axes: { wght: weight, opsz: density.toDp(fontSize), GRAD: grade },
//   })));
// }
// ```
/**
 * Returns the shared Roboto Flex family for text of [fontSize] drawn at [density], with [grade] applied to every
 * weight.
 *
 * @param fontSize text size in sp, resolved through [density] to the optical size axis
 * @param density device density and text scale that resolve the optical size axis
 * @param grade grade axis value, zero for plain text and 150 for emphasis (D218)
 */
internal fun robotoFlexFamily(fontSize: TextUnit, density: Density, grade: Int = 0): FontFamily {
    // What:     `opticalSize` is the drawn size of [fontSize] in logical pixels at [density].
    // Why:      Compose's font cache is keyed by the font's axis values before density resolves them, so a bald sp
    //           value would reuse a typeface made at another text scale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opticalSize: number = density.toDp(fontSize);
    // ```
    /** The drawn logical size of [fontSize] at [density]. */
    val opticalSize: Float = with(density) { fontSize.toDp().value }
    // What:     `FontFamily(...)` holds one [Font] per weight with the resolved optical size and [grade].
    // Why:      each weight selects its own entry and passes the axis settings to the bundled variable font.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return FontFamily(ROBOTO_FLEX_WEIGHTS.map((weight) =>
    //   new Font(..., { wght: weight, opsz: opticalSize, GRAD: grade })));
    // ```
    return FontFamily(
        ROBOTO_FLEX_WEIGHTS.map { weight ->
            Font(
                resId = R.font.roboto_flex,
                weight = weight,
                style = FontStyle.Normal,
                variationSettings = FontVariation.Settings(
                    FontVariation.weight(weight.weight),
                    FontVariation.Setting("opsz", opticalSize),
                    FontVariation.grade(grade),
                ),
            )
        },
    )
}

// What:     `robotoFlexFamily(axes)` builds the Roboto Flex family from a generated screen's requested axes.
// Why:      generated Slint texts name an optical size and a grade as axis values, not a Compose text size, so the
//           host applies those values directly to the bundled variable font.
//
// In TS you'd write (pseudocode):
// ```ts
// function robotoFlexFamily(axes: [string, number][]): FontFamily {
//   const hasWeight = axes.some(([tag]) => tag.toLowerCase() === 'wght');
//   return FontFamily(ROBOTO_FLEX_WEIGHTS.map((weight) => new Font(R.font.roboto_flex, weight, normal, {
//     axes: { ...(hasWeight ? {} : { wght: weight }), ...Object.fromEntries(axes) },
//   })));
// }
// ```
/**
 * Returns the bundled Roboto Flex family for the requested OpenType [axes].
 *
 * @param axes axis tags and values, such as `opsz` already resolved to logical pixels and `GRAD` 150
 */
internal fun robotoFlexFamily(axes: List<Pair<String, Float>>): FontFamily {
    // Whether the request names its own weight instead of the family entries' declared weights.
    /** Whether the axes include a weight axis of their own. */
    val hasWeight = axes.any { axis -> axis.first.equals("wght", ignoreCase = true) }
    return FontFamily(
        ROBOTO_FLEX_WEIGHTS.map { weight ->
            // Variation settings of this weight entry, starting with its own weight unless overridden.
            /** The variation settings of this weight entry. */
            val settings = ArrayList<FontVariation.Setting>()
            if (!hasWeight) {
                settings.add(FontVariation.weight(weight.weight))
            }
            for ((tag, value) in axes) {
                when (tag.lowercase()) {
                    // Weight selects the same axis as the entry's weight.
                    "wght" -> settings.add(FontVariation.weight(value.toInt()))
                    // Optical size is already a logical pixel value from the support's resolution.
                    "opsz" -> settings.add(FontVariation.Setting("opsz", value))
                    // Grade adds stroke weight without moving glyph widths.
                    "grad" -> settings.add(FontVariation.grade(value.toInt()))
                    // Any other four-letter axis passes through unchanged.
                    else -> settings.add(FontVariation.Setting(tag, value))
                }
            }
            Font(
                resId = R.font.roboto_flex,
                weight = weight,
                style = FontStyle.Normal,
                variationSettings = FontVariation.Settings(*settings.toTypedArray()),
            )
        },
    )
}

// What:     `drawInRobotoFlex(density)` copies one text style with its role's size used as the optical size axis, no
//           letter spacing and fractional letter positions.
// Why:      Every Material role keeps its own size, line height and weight, draws with Roboto Flex, and drops the
//           tracking Material adds so the text is as wide as the desktop's.
//
// In TS you'd write (pseudocode):
// ```ts
// const drawInRobotoFlex = (style: TextStyle, density: Density): TextStyle =>
//   ({ ...style, fontFamily: robotoFlexFamily(style.fontSize, density), letterSpacing: 0, textMotion: "Animated" });
// ```
/** Returns [this] style with Roboto Flex at [density], zero letter spacing and fractional letter positions. */
private fun TextStyle.drawInRobotoFlex(density: Density): TextStyle =
    copy(
        fontFamily = robotoFlexFamily(fontSize, density),
        letterSpacing = 0.sp,
        textMotion = TextMotion.Animated,
    )

// What:     `playerTypography(density)` is the Material type ramp with every role drawing in Roboto Flex.
// Why:      Material 3's own roles name the platform font; replacing their families in one place makes every
//           component that reads MaterialTheme.typography draw the bundled font at the current text scale.
//
// In TS you'd write (pseudocode):
// ```ts
// const playerTypography = (density: Density) => Object.fromEntries(
//   Object.entries(new Typography()).map(([role, style]) => [role, drawInRobotoFlex(style, density)]),
// );
// ```
/** Material 3's text roles, each drawn in Roboto Flex at the optical size of its own text size. */
internal fun playerTypography(density: Density): Typography = Typography().let { plain ->
    plain.copy(
        displayLarge = plain.displayLarge.drawInRobotoFlex(density),
        displayMedium = plain.displayMedium.drawInRobotoFlex(density),
        displaySmall = plain.displaySmall.drawInRobotoFlex(density),
        headlineLarge = plain.headlineLarge.drawInRobotoFlex(density),
        headlineMedium = plain.headlineMedium.drawInRobotoFlex(density),
        headlineSmall = plain.headlineSmall.drawInRobotoFlex(density),
        titleLarge = plain.titleLarge.drawInRobotoFlex(density),
        titleMedium = plain.titleMedium.drawInRobotoFlex(density),
        titleSmall = plain.titleSmall.drawInRobotoFlex(density),
        bodyLarge = plain.bodyLarge.drawInRobotoFlex(density),
        bodyMedium = plain.bodyMedium.drawInRobotoFlex(density),
        bodySmall = plain.bodySmall.drawInRobotoFlex(density),
        labelLarge = plain.labelLarge.drawInRobotoFlex(density),
        labelMedium = plain.labelMedium.drawInRobotoFlex(density),
        labelSmall = plain.labelSmall.drawInRobotoFlex(density),
        displayLargeEmphasized = plain.displayLargeEmphasized.drawInRobotoFlex(density),
        displayMediumEmphasized = plain.displayMediumEmphasized.drawInRobotoFlex(density),
        displaySmallEmphasized = plain.displaySmallEmphasized.drawInRobotoFlex(density),
        headlineLargeEmphasized = plain.headlineLargeEmphasized.drawInRobotoFlex(density),
        headlineMediumEmphasized = plain.headlineMediumEmphasized.drawInRobotoFlex(density),
        headlineSmallEmphasized = plain.headlineSmallEmphasized.drawInRobotoFlex(density),
        titleLargeEmphasized = plain.titleLargeEmphasized.drawInRobotoFlex(density),
        titleMediumEmphasized = plain.titleMediumEmphasized.drawInRobotoFlex(density),
        titleSmallEmphasized = plain.titleSmallEmphasized.drawInRobotoFlex(density),
        bodyLargeEmphasized = plain.bodyLargeEmphasized.drawInRobotoFlex(density),
        bodyMediumEmphasized = plain.bodyMediumEmphasized.drawInRobotoFlex(density),
        bodySmallEmphasized = plain.bodySmallEmphasized.drawInRobotoFlex(density),
        labelLargeEmphasized = plain.labelLargeEmphasized.drawInRobotoFlex(density),
        labelMediumEmphasized = plain.labelMediumEmphasized.drawInRobotoFlex(density),
        labelSmallEmphasized = plain.labelSmallEmphasized.drawInRobotoFlex(density),
    )
}
