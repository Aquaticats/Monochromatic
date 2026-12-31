// Temporary host measurement of the first theme-role derivation: the Kotlin implementation being
// replaced beside the shared crate called through UniFFI's generated bindings.

package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.Srgb8 as KotlinSrgb8
import dev.monochromatic.musicplayer.core.deriveRoles as kotlinDeriveRoles
import dev.monochromatic.musicplayer.theme.Srgb8 as SharedSrgb8
import dev.monochromatic.musicplayer.theme.deriveRoles as sharedDeriveRoles
import java.nio.charset.StandardCharsets
import java.nio.file.Files
import java.nio.file.Paths
import java.nio.file.StandardOpenOption
import org.junit.Assume.assumeTrue
import org.junit.Test

/** Environment variable enabling the measurement. */
private const val MEASURE_ENABLED_ENV: String = "MUSIC_PLAYER_THEME_MEASURE"

/** Environment variable naming the output file. */
private const val MEASURE_OUTPUT_ENV: String = "MUSIC_PLAYER_THEME_MEASURE_OUT"

/** Environment variable choosing `cold` or `preloaded`. */
private const val MEASURE_MODE_ENV: String = "MUSIC_PLAYER_THEME_MEASURE_MODE"

/** Environment variable labelling this process. */
private const val MEASURE_LABEL_ENV: String = "MUSIC_PLAYER_THEME_MEASURE_LABEL"

/** Representative system accent root used for the timing. */
private const val MEASURE_ROOT_RGB: Int = 0x6060C0

/** Number of warm calls whose median is reported. */
private const val WARM_CALLS: Int = 100

/** Median of [values], sorted ascending. */
private fun median(values: List<Long>): Double {
    val sorted = values.sorted()
    val middle = sorted.size / 2
    return if (sorted.size % 2 == 1) {
        sorted[middle].toDouble()
    } else {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    }
}

/** Measures the first call and warm calls in the mode named by the environment. */
class ThemeRolesStartupMeasurementTest {
    /** Runs one measurement and appends its lines to the output file. */
    @Test(timeout = 60_000)
    fun measure() {
        assumeTrue(System.getenv(MEASURE_ENABLED_ENV) == "1")
        val mode: String = System.getenv(MEASURE_MODE_ENV) ?: "cold"
        val label: String = System.getenv(MEASURE_LABEL_ENV) ?: mode
        val outputPath = Paths.get(System.getenv(MEASURE_OUTPUT_ENV) ?: error("$MEASURE_OUTPUT_ENV is unset"))
        val lines = ArrayList<String>()
        val oldRoot = KotlinSrgb8.fromRgbInt(MEASURE_ROOT_RGB)
        val newRoot = SharedSrgb8(
            red = ((MEASURE_ROOT_RGB shr 16) and 0xFF).toUByte(),
            green = ((MEASURE_ROOT_RGB shr 8) and 0xFF).toUByte(),
            blue = (MEASURE_ROOT_RGB and 0xFF).toUByte(),
        )
        if (mode == "preloaded") {
            val loadStarted = System.nanoTime()
            loadPlayerLibrary()
            val loadNanos = System.nanoTime() - loadStarted
            val newStarted = System.nanoTime()
            val newPalette = sharedDeriveRoles(newRoot)
            val newFirstNanos = System.nanoTime() - newStarted
            val warmNew = ArrayList<Long>()
            repeat(WARM_CALLS) {
                val started = System.nanoTime()
                val checksum = sharedDeriveRoles(newRoot).light.primary.blue.toInt()
                warmNew.add(System.nanoTime() - started)
                check(checksum == newPalette.light.primary.blue.toInt())
            }
            lines.add(
                "$label mode=preloaded library_load_ns=$loadNanos shared_first_ns=$newFirstNanos " +
                    "shared_warm_median_ns=${median(warmNew)}",
            )
        } else {
            val oldStarted = System.nanoTime()
            val oldPalette = kotlinDeriveRoles(oldRoot)
            val oldFirstNanos = System.nanoTime() - oldStarted
            val warmOld = ArrayList<Long>()
            repeat(WARM_CALLS) {
                val started = System.nanoTime()
                val checksum = kotlinDeriveRoles(oldRoot).light.primary.blue
                warmOld.add(System.nanoTime() - started)
                check(checksum == oldPalette.light.primary.blue)
            }
            val newStarted = System.nanoTime()
            val newPalette = sharedDeriveRoles(newRoot)
            val newFirstNanos = System.nanoTime() - newStarted
            val warmNew = ArrayList<Long>()
            repeat(WARM_CALLS) {
                val started = System.nanoTime()
                val checksum = sharedDeriveRoles(newRoot).light.primary.blue.toInt()
                warmNew.add(System.nanoTime() - started)
                check(checksum == newPalette.light.primary.blue.toInt())
            }
            lines.add(
                "$label mode=cold kotlin_first_ns=$oldFirstNanos shared_first_ns=$newFirstNanos " +
                    "kotlin_warm_median_ns=${median(warmOld)} shared_warm_median_ns=${median(warmNew)}",
            )
        }
        Files.write(
            outputPath,
            lines.joinToString(separator = "\n", postfix = "\n").toByteArray(StandardCharsets.UTF_8),
            StandardOpenOption.CREATE,
            StandardOpenOption.APPEND,
        )
    }
}
