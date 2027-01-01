// Draws generated screens in the same Roboto Flex file and with the same variation axes the Slint side draws,
// so the bench compares what the generator draws instead of a difference between two fonts.
package dev.monochromatic.conformance

import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import java.io.File

// What: `benchFontFile` is the Roboto Flex file the case list names.
// Why: the generated screen's host asks for a family by name and axes, and the bench answers with this one file.
internal var benchFontFile: File? = null

// What: `benchRobotoFlex` builds the family for one generated font request's axes.
// Why: Slint shapes each player text with its own optical size and grade, so the Compose side must set the same axes.
internal fun benchRobotoFlex(axes: List<Pair<String, Float>>): FontFamily {
    val file = benchFontFile ?: error("benchFontFile is unset")
    val weights = listOf(FontWeight.Normal, FontWeight.Medium, FontWeight.SemiBold, FontWeight.Bold)
    return FontFamily(
        weights.map { weight ->
            val settings = ArrayList<FontVariation.Setting>()
            if (axes.none { axis -> axis.first.equals("wght", ignoreCase = true) }) {
                settings.add(FontVariation.weight(weight.weight))
            }
            for (axis in axes) {
                when (axis.first.lowercase()) {
                    "opsz" -> settings.add(FontVariation.Setting("opsz", axis.second))
                    "grad" -> settings.add(FontVariation.grade(axis.second.toInt()))
                    "wght" -> settings.add(FontVariation.weight(axis.second.toInt()))
                    else -> settings.add(FontVariation.Setting(axis.first, axis.second))
                }
            }
            Font(
                file = file,
                weight = weight,
                style = FontStyle.Normal,
                variationSettings = FontVariation.Settings(*settings.toTypedArray()),
            )
        },
    )
}
