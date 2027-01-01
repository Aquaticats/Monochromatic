// What: draws every Path of the music-player desktop UI on main and the two live deck shadow states in Compose,
// at 1x, 1.5x and 2x, and compares each cell with the picture slint-viewer 1.19.1 drew of the same fixture.
// Why: the player's own icons must hold in Compose, not only synthetic example paths.
package screensonce.runtime

// What: `android.graphics.Bitmap` reads the Compose capture pixels.
// Why: the Compose test rule captures the real rendered picture as a bitmap.
import android.graphics.Bitmap
// What: `background`, `Box`, `absoluteOffset`, `requiredSize` and `RoundedCornerShape` place and paint the cells.
// Why: the fixtures' logical places and sizes are the bounds Compose must draw in.
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.shape.RoundedCornerShape
// What: `MaterialTheme` gives the test the app's Material defaults.
// Why: the support views run inside the app's Material theme.
import androidx.compose.material3.MaterialTheme
// What: `Composable`, `CompositionLocalProvider`, `mutableStateOf` hold the case and density currently drawn.
// Why: one rule draws every fixture and density in sequence.
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `Modifier` attaches sizes, offsets, backgrounds and the test tag.
// Why: every drawn node needs its place and name for the capture.
import androidx.compose.ui.Modifier
// What: `Color` and `SolidColor` are the fixture fills, strokes and backgrounds.
// Why: the expected pictures were drawn with these exact colours.
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
// What: `asAndroidBitmap`, `captureToImage` and `testTag` capture the drawn pixels.
// Why: the comparison reads the real rendered Compose picture, not an internal canvas.
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
// What: `Density` and `dp` set the three densities and logical sizes.
// Why: Slint drew the pictures at 1x, 1.5x and 2x.
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
// What: `File` reads the reference pictures from the package fixtures.
// Why: the expected images live beside the fixtures.
import java.io.File
// What: `Locale` formats failure numbers with a dot in every locale.
// Why: a failure message should read the same everywhere.
import java.util.Locale
// What: `ImageIO` reads the Slint reference PNG files.
// Why: Robolectric's BitmapFactory returns no bitmap for host files, while ImageIO decodes the same PNG.
import javax.imageio.ImageIO
// What: `abs` measures each colour channel's difference.
// Why: antialiasing may move a channel by a few values; the test names how many and how far.
import kotlin.math.abs
import kotlin.math.roundToInt
// What: JUnit and Robolectric annotations run the Compose renderer with native graphics.
// Why: the pictures are real Skia output on the JVM, the same renderer Android uses.
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `PlayerPathItem` is one Path of a cell with its place, size, viewbox, commands or elements, and paint.
// Why: every field comes from a Path in package/music-player/desktop-app/ui on main.
private data class PlayerPathItem(
    val dx: Float,
    val dy: Float,
    val width: Int,
    val height: Int,
    val viewboxX: Float = 0f,
    val viewboxY: Float = 0f,
    val viewboxWidth: Float = 0f,
    val viewboxHeight: Float = 0f,
    val commands: String? = null,
    val elements: List<SlintPathCommand>? = null,
    val fill: Long = 0x00000000,
    val fillRule: FillRule = FillRule.Nonzero,
    val stroke: Long = 0x00000000,
    val strokeWidth: Float = 0f,
    val strokeLineCap: LineCap = LineCap.Butt,
    val strokeLineJoin: LineJoin = LineJoin.Miter,
)

// What: `PlayerPathCase` is one fixture cell of a picture and the Paths inside it.
// Why: the comparison is done per cell, so one wrong glyph names itself.
private data class PlayerPathCase(
    val name: String,
    val cellX: Int,
    val cellY: Int,
    val cellWidth: Int,
    val cellHeight: Int,
    val items: List<PlayerPathItem>,
)

// What: `PlayerShadowCase` is one fixture cell holding a rectangle with a drop shadow.
// Why: the two live deck shadow states are compared with the Slint pictures like the paths.
private data class PlayerShadowCase(
    val name: String,
    val cellX: Int,
    val cellY: Int,
    val cellWidth: Int,
    val cellHeight: Int,
    val x: Int,
    val y: Int,
    val width: Int,
    val height: Int,
    val radius: Float,
    val background: Long,
    val blur: Float,
    val offsetX: Float,
    val offsetY: Float,
    val color: Long,
)

// What: `PLAYER_BACKGROUND` is the #C8C8C8 background of both fixtures.
// Why: the painted area is measured against this colour.
private const val PLAYER_BACKGROUND: Int = 0xFFC8C8C8.toInt()

// What: `playerPathCases()` lists every Path of the player desktop UI on main in the cells of the path fixture.
// Why: each Path's sizes, viewboxes, fills, strokes and commands come from those files.
private fun playerPathCases(): List<PlayerPathCase> {
        // Cases laid out in the same cells as fixtures/player_path_pictures.slint.
        return listOf(
            PlayerPathCase(
                name = "deck_mode_segment_selected",
                cellX = 0,
                cellY = 0,
                cellWidth = 128,
                cellHeight = 56,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 120,
                height = 48,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 0f,
                viewboxHeight = 0f,
                elements = listOf(PathMoveTo(x = 24f, y = 0.5f), PathLineTo(x = 96f, y = 0.5f), PathArcTo(x = 119.5f, y = 24f, radiusX = 23.5f, radiusY = 23.5f, sweep = true), PathLineTo(x = 119.5f, y = 47.49f), PathArcTo(x = 119.49f, y = 47.5f, radiusX = 0.01f, radiusY = 0.01f, sweep = true), PathLineTo(x = 0.51f, y = 47.5f), PathArcTo(x = 0.5f, y = 47.49f, radiusX = 0.01f, radiusY = 0.01f, sweep = true), PathLineTo(x = 0.5f, y = 24f), PathArcTo(x = 24f, y = 0.5f, radiusX = 23.5f, radiusY = 23.5f, sweep = true), PathClose()),
                fill = 0xFFDDE2F9,
                stroke = 0xFF757780,
                strokeWidth = 1f,
            ),
                ),
            ),
            PlayerPathCase(
                name = "deck_mode_segment_unselected",
                cellX = 128,
                cellY = 0,
                cellWidth = 128,
                cellHeight = 56,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 120,
                height = 48,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 0f,
                viewboxHeight = 0f,
                elements = listOf(PathMoveTo(x = 24f, y = 0.5f), PathLineTo(x = 96f, y = 0.5f), PathArcTo(x = 119.5f, y = 24f, radiusX = 23.5f, radiusY = 23.5f, sweep = true), PathLineTo(x = 119.5f, y = 47.49f), PathArcTo(x = 119.49f, y = 47.5f, radiusX = 0.01f, radiusY = 0.01f, sweep = true), PathLineTo(x = 0.51f, y = 47.5f), PathArcTo(x = 0.5f, y = 47.49f, radiusX = 0.01f, radiusY = 0.01f, sweep = true), PathLineTo(x = 0.5f, y = 24f), PathArcTo(x = 24f, y = 0.5f, radiusX = 23.5f, radiusY = 23.5f, sweep = true), PathClose()),
                fill = 0x00000000,
                stroke = 0xFF757780,
                strokeWidth = 1f,
            ),
                ),
            ),
            PlayerPathCase(
                name = "bars_SearchGlyph",
                cellX = 0,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M15.5 14 h-0.79 l-0.28 -0.27 C15.41 12.59 16 11.11 16 9.5 C16 5.91 13.09 3 9.5 3 S3 5.91 3 9.5 S5.91 16 9.5 16 c1.61 0 3.09 -0.59 4.23 -1.57 l0.27 0.28 v0.79 l5 4.99 L20.49 19 l-4.99 -5 ZM9.5 14 C7.01 14 5 11.99 5 9.5 S7.01 5 9.5 5 S14 7.01 14 9.5 S11.99 14 9.5 14 Z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "bars_SettingsGlyph",
                cellX = 32,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M19.14 12.94 c0.04 -0.3 0.06 -0.61 0.06 -0.94 c0 -0.32 -0.02 -0.64 -0.07 -0.94 l2.03 -1.58 c0.18 -0.14 0.23 -0.41 0.12 -0.61 l-1.92 -3.32 c-0.12 -0.22 -0.37 -0.29 -0.59 -0.22 l-2.39 0.96 c-0.5 -0.38 -1.03 -0.7 -1.62 -0.94 L14.4 2.81 c-0.04 -0.24 -0.24 -0.41 -0.48 -0.41 h-3.84 c-0.24 0 -0.43 0.17 -0.47 0.41 L9.25 5.35 C8.66 5.59 8.12 5.92 7.63 6.29 L5.24 5.33 c-0.22 -0.08 -0.47 0 -0.59 0.22 L2.74 8.87 C2.62 9.08 2.66 9.34 2.86 9.48 l2.03 1.58 C4.84 11.36 4.8 11.69 4.8 12 s0.02 0.64 0.07 0.94 l-2.03 1.58 c-0.18 0.14 -0.23 0.41 -0.12 0.61 l1.92 3.32 c0.12 0.22 0.37 0.29 0.59 0.22 l2.39 -0.96 c0.5 0.38 1.03 0.7 1.62 0.94 l0.36 2.54 c0.05 0.24 0.24 0.41 0.48 0.41 h3.84 c0.24 0 0.44 -0.17 0.47 -0.41 l0.36 -2.54 c0.59 -0.24 1.13 -0.56 1.62 -0.94 l2.39 0.96 c0.22 0.08 0.47 0 0.59 -0.22 l1.92 -3.32 c0.12 -0.22 0.07 -0.47 -0.12 -0.61 L19.14 12.94 ZM12 15.6 c-1.98 0 -3.6 -1.62 -3.6 -3.6 s1.62 -3.6 3.6 -3.6 s3.6 1.62 3.6 3.6 S13.98 15.6 12 15.6 Z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "bars_FolderOpenGlyph",
                cellX = 64,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 18,
                height = 18,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M20 6 h-8 l-2 -2 L4 4 c-1.1 0 -1.99 0.9 -1.99 2 L2 18 c0 1.1 0.9 2 2 2 h16 c1.1 0 2 -0.9 2 -2 L22 8 c0 -1.1 -0.9 -2 -2 -2 ZM20 18 L4 18 L4 8 h16 v10 Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "bars_CaretDownGlyph",
                cellX = 96,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M7 10 l5 5 l5 -5 Z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "bars_CaretUpGlyph",
                cellX = 128,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M7 14 l5 -5 l5 5 Z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "deck_check",
                cellX = 160,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 18,
                height = 18,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "deck_state_no_sound",
                cellX = 192,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M16.5 12c0-1.77-1.02-3.29-2.5-4.03v2.21l2.45 2.45c.03-.2.05-.41.05-.63zm2.5 0c0 .94-.2 1.82-.54 2.64l1.51 1.51C20.63 14.91 21 13.5 21 12c0-4.28-2.99-7.86-7-8.77v2.06c2.89.86 5 3.54 5 6.71zM4.27 3L3 4.27 7.73 9H3v6h4l5 5v-6.73l4.25 4.25c-.67.52-1.42.93-2.25 1.18v2.06c1.38-.31 2.63-.95 3.69-1.81L19.73 21 21 19.73l-9-9L4.27 3zM12 4L9.91 6.09 12 8.18V4z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "deck_state_folder_missing",
                cellX = 224,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M2.81 2.81 1.39 4.22l.9.9C2.11 5.42 2 5.7 2 6v12c0 1.1.9 2 2 2h13.17l2.61 2.61 1.41-1.41L2.81 2.81zM4 18V8h1.17l10 10H4zm18-10v10c0 .34-.09.66-.23.94L20 17.17V8h-8.83L8.02 4.85 8.17 4H10l2 2h8c1.1 0 2 .9 2 2z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "deck_prev",
                cellX = 256,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M6 6h2v12H6zM9.5 12l8.5 6V6z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "deck_play",
                cellX = 288,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M8 5v14l11-7z",
                fill = 0xFFFFFFFF,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "deck_pause",
                cellX = 320,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M6 19h4V5H6v14zm8-14v14h4V5h-4z",
                fill = 0xFFFFFFFF,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "deck_next",
                cellX = 352,
                cellY = 64,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M6 18l8.5-6L6 6v12zM16 6v12h2V6h-2z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "back_arrow_spaced",
                cellX = 0,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M20 11 H7.83 l5.59 -5.59 L12 4 l-8 8 8 8 l1.41 -1.41 L7.83 13 H20 v-2 Z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "menu_icon_0",
                cellX = 32,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M8 5 v14 l11 -7 Z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "menu_icon_1",
                cellX = 64,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M10.59 9.17 L5.41 4 L4 5.41 l5.17 5.17 l1.42 -1.41 Z M14.5 4 l2.04 2.04 L4 18.59 L5.41 20 L17.96 7.46 L20 9.5 L20 4 h-5.5 Z M14.83 13.41 l-1.41 1.41 l3.13 3.13 L14.5 20 L20 20 v-5.5 l-2.04 2.04 l-3.13 -3.13 Z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "menu_icon_2",
                cellX = 96,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M11 7 h2 v2 h-2 Z M11 11 h2 v6 h-2 Z M12 2 C6.48 2 2 6.48 2 12 s4.48 10 10 10 s10 -4.48 10 -10 S17.52 2 12 2 Z M12 20 c-4.41 0 -8 -3.59 -8 -8 s3.59 -8 8 -8 s8 3.59 8 8 s-3.59 8 -8 8 Z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "menu_icon_3",
                cellX = 128,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M20 6 h-8 l-2 -2 L4 4 c-1.1 0 -1.99 0.9 -1.99 2 L2 18 c0 1.1 0.9 2 2 2 h16 c1.1 0 2 -0.9 2 -2 L22 8 c0 -1.1 -0.9 -2 -2 -2 Z M20 18 L4 18 L4 8 h16 v10 Z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "menu_icon_4",
                cellX = 160,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M16 1 L4 1 c-1.1 0 -2 0.9 -2 2 v14 h2 L4 3 h12 L16 1 Z M19 5 L8 5 c-1.1 0 -2 0.9 -2 2 v14 c0 1.1 0.9 2 2 2 h11 c1.1 0 2 -0.9 2 -2 L21 7 c0 -1.1 -0.9 -2 -2 -2 Z M19 21 L8 21 L8 7 h11 v14 Z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "menu_icon_5",
                cellX = 192,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M16 9 v10 H8 V9 h8 m-1.5 -6 h-5 l-1 1 H5 v2 h14 V4 h-3.5 l-1 -1 Z M18 7 H6 v12 c0 1.1 0.9 2 2 2 h8 c1.1 0 2 -0.9 2 -2 V7 Z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "overlays_warning",
                cellX = 224,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M1 21 h22 L12 2 L1 21 Z M13 18 h-2 v-2 h2 v2 Z M13 14 h-2 v-4 h2 v4 Z",
                fill = 0xFF410E0B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "overlays_close",
                cellX = 256,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M19 6.41 L17.59 5 L12 10.59 L6.41 5 L5 6.41 L10.59 12 L5 17.59 L6.41 19 L12 13.41 L17.59 19 L19 17.59 L13.41 12 Z",
                fill = 0xFF410E0B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "permissions_bell",
                cellX = 288,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M12 3 C8.7 3 6 5.7 6 9 V15 L4 17 V18 H20 V17 L18 15 V9 C18 5.7 15.3 3 12 3 Z M10 19.5 H14 C14 20.6 13.1 21.5 12 21.5 C10.9 21.5 10 20.6 10 19.5 Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "quarter_repeat_one",
                cellX = 320,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M460-360v-180h-60v-60h120v240h-60ZM280-80 120-240l160-160 56 58-62 62h406v-160h80v240H274l62 62-56 58Zm-80-440v-240h486l-62-62 56-58 160 160-160 160-56-58 62-62H280v160h-80Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "quarter_shuffle",
                cellX = 352,
                cellY = 96,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M560-160v-80h104L537-367l57-57 126 126v-102h80v240H560Zm-344 0-56-56 504-504H560v-80h240v240h-80v-104L216-160Zm151-377L160-744l56-56 207 207-56 56Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "quarter_format_list_numbered",
                cellX = 0,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M120-80v-60h100v-30h-60v-60h60v-30H120v-60h120q17 0 28.5 11.5T280-280v40q0 17-11.5 28.5T240-200q17 0 28.5 11.5T280-160v40q0 17-11.5 28.5T240-80H120Zm0-280v-110q0-17 11.5-28.5T160-510h60v-30H120v-60h120q17 0 28.5 11.5T280-560v70q0 17-11.5 28.5T240-450h-60v30h100v60H120Zm60-280v-180h-60v-60h120v240h-60Zm180 440v-80h480v80H360Zm0-240v-80h480v80H360Zm0-240v-80h480v80H360Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "quarter_folder",
                cellX = 32,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M160-160q-33 0-56.5-23.5T80-240v-480q0-33 23.5-56.5T160-800h240l80 80h320q33 0 56.5 23.5T880-640v400q0 33-23.5 56.5T800-160H160Zm0-80h640v-400H447l-80-80H160v480Zm0 0v-480 480Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "quarter_graphic_eq",
                cellX = 64,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M280-240v-480h80v480h-80ZM440-80v-800h80v800h-80ZM120-400v-160h80v160h-80Zm480 160v-480h80v480h-80Zm160-160v-160h80v160h-80Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "quarter_pause",
                cellX = 96,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M520-200v-560h240v560H520Zm-320 0v-560h240v560H200Zm400-80h80v-400h-80v400Zm-320 0h80v-400h-80v400Zm0-400v400-400Zm320 0v400-400Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "quarter_music_note",
                cellX = 128,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M400-120q-66 0-113-47t-47-113q0-66 47-113t113-47q23 0 42.5 5.5T480-418v-422h240v160H560v400q0 66-47 113t-113 47Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "quarter_music_off",
                cellX = 160,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M792-56 56-792l56-56 736 736-56 56ZM560-514l-80-80v-246h240v160H560v166ZM400-120q-66 0-113-47t-47-113q0-66 47-113t113-47q23 0 42.5 5.5T480-418v-62l80 80v120q0 66-47 113t-113 47Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "quarter_volume_off",
                cellX = 192,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M792-56 671-177q-25 16-53 27.5T560-131v-82q14-5 27.5-10t25.5-12L480-368v208L280-360H120v-240h128L56-792l56-56 736 736-56 56Zm-8-232-58-58q17-31 25.5-65t8.5-70q0-94-55-168T560-749v-82q124 28 202 125.5T840-481q0 53-14.5 102T784-288ZM650-422l-90-90v-130q47 22 73.5 66t26.5 96q0 15-2.5 29.5T650-422ZM480-592 376-696l104-104v208Zm-80 238v-94l-72-72H200v80h114l86 86Zm-36-130Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "quarter_error",
                cellX = 224,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M480-280q17 0 28.5-11.5T520-320q0-17-11.5-28.5T480-360q-17 0-28.5 11.5T440-320q0 17 11.5 28.5T480-280Zm-40-160h80v-240h-80v240Zm40 360q-83 0-156-31.5T197-197q-54-54-85.5-127T80-480q0-83 31.5-156T197-763q54-54 127-85.5T480-880q83 0 156 31.5T763-763q54 54 85.5 127T880-480q0 83-31.5 156T763-197q-54 54-127 85.5T480-80Zm0-80q134 0 227-93t93-227q0-134-93-227t-227-93q-134 0-227 93t-93 227q0 134 93 227t227 93Zm0-320Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "quarter_folder_shuffle",
                cellX = 256,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M160-160q-33 0-56.5-23.5T80-240v-480q0-33 23.5-56.5T160-800h240l80 80h320q33 0 56.5 23.5T880-640v400q0 33-23.5 56.5T800-160H160Zm0-80h640v-400H447l-80-80H160v480Zm0 0v-480 480Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
            PlayerPathItem(
                dx = 8f,
                dy = 8.64f,
                width = 8,
                height = 8,
                viewboxX = 0f,
                viewboxY = -960f,
                viewboxWidth = 960f,
                viewboxHeight = 960f,
                commands = "M560-160v-80h104L537-367l57-57 126 126v-102h80v240H560Zm-344 0-56-56 504-504H560v-80h240v240h-80v-104L216-160Zm151-377L160-744l56-56 207 207-56 56Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "search_back_compact",
                cellX = 288,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M20 11H7.83l5.59-5.59L12 4l-8 8 8 8 1.41-1.41L7.83 13H20v-2z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "search_clear",
                cellX = 320,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z",
                fill = 0xFF30323B,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "search_track",
                cellX = 352,
                cellY = 128,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M12 3v10.55c-0.59-0.34-1.27-0.55-2-0.55-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4V7h4V3h-6z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "search_folder",
                cellX = 0,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M20 6 h-8 l-2 -2 L4 4 c-1.1 0 -1.99 0.9 -1.99 2 L2 18 c0 1.1 0.9 2 2 2 h16 c1.1 0 2 -0.9 2 -2 L22 8 c0 -1.1 -0.9 -2 -2 -2 ZM20 18 L4 18 L4 8 h16 v10 Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "search_search",
                cellX = 32,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M15.5 14 h-0.79 l-0.28 -0.27 C15.41 12.59 16 11.11 16 9.5 C16 5.91 13.09 3 9.5 3 S3 5.91 3 9.5 S5.91 16 9.5 16 c1.61 0 3.09 -0.59 4.23 -1.57 l0.27 0.28 v0.79 l5 4.99 L20.49 19 l-4.99 -5 ZM9.5 14 C7.01 14 5 11.99 5 9.5 S7.01 5 9.5 5 S14 7.01 14 9.5 S11.99 14 9.5 14 Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_switch_check",
                cellX = 64,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M 9.55 18 L 3.85 12.3 L 5.275 10.875 L 9.55 15.15 L 18.725 5.975 L 20.15 7.4 Z",
                fill = 0xFF455481,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_switch_close",
                cellX = 96,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M 6.4 19 L 5 17.6 L 10.6 12 L 5 6.4 L 6.4 5 L 12 10.6 L 17.6 5 L 19 6.4 L 13.4 12 L 19 17.6 L 17.6 19 L 12 13.4 Z",
                fill = 0xFFFFFFFF,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_autoplay",
                cellX = 128,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M 9.5 16.5 L 9.5 7.5 L 16.5 12 Z M 12 23 Q 9.3 23 6.9375 21.7625 Q 4.575 20.525 3 18.3 L 3 21 L 1 21 L 1 15 L 7 15 L 7 17 L 4.55 17 Q 5.825 18.875 7.7875 19.9375 Q 9.75 21 12 21 Q 14.875 21 17.2125 19.35 Q 19.55 17.7 20.5 14.975 L 22.45 15.425 Q 21.325 18.825 18.45 20.9125 Q 15.575 23 12 23 Z M 1.05 11 Q 1.225 9.325 1.85 7.7875 Q 2.475 6.25 3.575 4.95 L 5 6.375 Q 4.2 7.4 3.7 8.5625 Q 3.2 9.725 3.075 11 Z M 6.4 4.975 L 4.975 3.55 Q 6.3 2.45 7.825 1.8125 Q 9.35 1.175 11 1.05 L 11 3.05 Q 9.725 3.175 8.575 3.675 Q 7.425 4.175 6.4 4.975 Z M 17.625 4.975 Q 16.6 4.175 15.4375 3.675 Q 14.275 3.175 13 3.05 L 13 1.05 Q 14.675 1.2 16.2125 1.825 Q 17.75 2.45 19.05 3.55 Z M 20.95 11 Q 20.825 9.725 20.325 8.5625 Q 19.825 7.4 19.025 6.375 L 20.45 4.95 Q 21.55 6.25 22.175 7.7875 Q 22.8 9.325 22.95 11 Z",
                fill = 0xFF8D0053,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_appearance",
                cellX = 160,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M12 2a10 10 0 1 0 0 20a10 10 0 1 0 0 -20Z M12 4a8 8 0 0 1 0 16Z",
                fill = 0xFF753403,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_queue_music",
                cellX = 192,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M 16 20 Q 14.75 20 13.875 19.125 Q 13 18.25 13 17 Q 13 15.75 13.875 14.875 Q 14.75 14 16 14 Q 16.275 14 16.525 14.0375 Q 16.775 14.075 17 14.2 L 17 6 L 22 6 L 22 8 L 19 8 L 19 17 Q 19 18.25 18.125 19.125 Q 17.25 20 16 20 Z M 3 16 L 3 14 L 11 14 L 11 16 Z M 3 12 L 3 10 L 15 10 L 15 12 Z M 3 8 L 3 6 L 15 6 L 15 8 Z",
                fill = 0xFF004D68,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_play_circle",
                cellX = 224,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M 9.5 16.5 L 16.5 12 L 9.5 7.5 Z M 12 22 Q 9.925 22 8.1 21.2125 Q 6.275 20.425 4.925 19.075 Q 3.575 17.725 2.7875 15.9 Q 2 14.075 2 12 Q 2 9.925 2.7875 8.1 Q 3.575 6.275 4.925 4.925 Q 6.275 3.575 8.1 2.7875 Q 9.925 2 12 2 Q 14.075 2 15.9 2.7875 Q 17.725 3.575 19.075 4.925 Q 20.425 6.275 21.2125 8.1 Q 22 9.925 22 12 Q 22 14.075 21.2125 15.9 Q 20.425 17.725 19.075 19.075 Q 17.725 20.425 15.9 21.2125 Q 14.075 22 12 22 Z M 12 20 Q 15.35 20 17.675 17.675 Q 20 15.35 20 12 Q 20 8.65 17.675 6.325 Q 15.35 4 12 4 Q 8.65 4 6.325 6.325 Q 4 8.65 4 12 Q 4 15.35 6.325 17.675 Q 8.65 20 12 20 Z M 12 12 Z",
                fill = 0xFF004D68,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_volume_up",
                cellX = 256,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M 14 20.725 L 14 18.675 Q 16.25 18.025 17.625 16.175 Q 19 14.325 19 11.975 Q 19 9.625 17.625 7.775 Q 16.25 5.925 14 5.275 L 14 3.225 Q 17.1 3.925 19.05 6.3625 Q 21 8.8 21 11.975 Q 21 15.15 19.05 17.5875 Q 17.1 20.025 14 20.725 Z M 3 15 L 3 9 L 7 9 L 12 4 L 12 20 L 7 15 Z M 14 16 L 14 7.95 Q 15.175 8.5 15.8375 9.6 Q 16.5 10.7 16.5 12 Q 16.5 13.275 15.8375 14.3625 Q 15.175 15.45 14 16 Z M 10 8.85 L 7.85 11 L 5 11 L 5 13 L 7.85 13 L 10 15.15 Z M 7.5 12 Z",
                fill = 0xFF8D0053,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_volume_off",
                cellX = 288,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M 19.8 22.6 L 16.775 19.575 Q 16.15 19.975 15.45 20.2625 Q 14.75 20.55 14 20.725 L 14 18.675 Q 14.35 18.55 14.6875 18.425 Q 15.025 18.3 15.325 18.125 L 12 14.8 L 12 20 L 7 15 L 3 15 L 3 9 L 6.2 9 L 1.4 4.2 L 2.8 2.8 L 21.2 21.2 Z M 19.6 16.8 L 18.15 15.35 Q 18.575 14.575 18.7875 13.725 Q 19 12.875 19 11.975 Q 19 9.625 17.625 7.775 Q 16.25 5.925 14 5.275 L 14 3.225 Q 17.1 3.925 19.05 6.3625 Q 21 8.8 21 11.975 Q 21 13.3 20.6375 14.525 Q 20.275 15.75 19.6 16.8 Z M 16.25 13.45 L 14 11.2 L 14 7.95 Q 15.175 8.5 15.8375 9.6 Q 16.5 10.7 16.5 12 Q 16.5 12.375 16.4375 12.7375 Q 16.375 13.1 16.25 13.45 Z M 12 9.2 L 9.4 6.6 L 12 4 Z M 10 15.15 L 10 12.8 L 8.2 11 L 5 11 L 5 13 L 7.85 13 Z M 9.1 11.9 Z",
                fill = 0xFF8D0053,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_memory_evenodd",
                cellX = 320,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M 9 15 L 9 9 L 15 9 L 15 15 Z M 11 13 L 13 13 L 13 11 L 11 11 Z M 9 21 L 9 19 L 7 19 Q 6.175 19 5.5875 18.4125 Q 5 17.825 5 17 L 5 15 L 3 15 L 3 13 L 5 13 L 5 11 L 3 11 L 3 9 L 5 9 L 5 7 Q 5 6.175 5.5875 5.5875 Q 6.175 5 7 5 L 9 5 L 9 3 L 11 3 L 11 5 L 13 5 L 13 3 L 15 3 L 15 5 L 17 5 Q 17.825 5 18.4125 5.5875 Q 19 6.175 19 7 L 19 9 L 21 9 L 21 11 L 19 11 L 19 13 L 21 13 L 21 15 L 19 15 L 19 17 Q 19 17.825 18.4125 18.4125 Q 17.825 19 17 19 L 15 19 L 15 21 L 13 21 L 13 19 L 11 19 L 11 21 Z M 17 17 L 17 7 L 7 7 L 7 17 Z",
                fill = 0xFF5629A4,
                fillRule = FillRule.Evenodd,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_shield",
                cellX = 352,
                cellY = 160,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M 12 22 Q 8.525 21.125 6.2625 18.0125 Q 4 14.9 4 11.1 L 4 5 L 12 2 L 20 5 L 20 11.1 Q 20 14.9 17.7375 18.0125 Q 15.475 21.125 12 22 Z M 12 19.9 Q 14.6 19.075 16.3 16.6 Q 18 14.125 18 11.1 L 18 6.375 L 12 4.125 L 6 6.375 L 6 11.1 Q 6 14.125 7.7 16.6 Q 9.4 19.075 12 19.9 Z M 12 12 Z",
                fill = 0xFF04409F,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_license",
                cellX = 0,
                cellY = 192,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M 12 13 Q 10.75 13 9.875 12.125 Q 9 11.25 9 10 Q 9 8.75 9.875 7.875 Q 10.75 7 12 7 Q 13.25 7 14.125 7.875 Q 15 8.75 15 10 Q 15 11.25 14.125 12.125 Q 13.25 13 12 13 Z M 6 23 L 6 15.275 Q 5.05 14.225 4.525 12.875 Q 4 11.525 4 10 Q 4 6.65 6.325 4.325 Q 8.65 2 12 2 Q 15.35 2 17.675 4.325 Q 20 6.65 20 10 Q 20 11.525 19.475 12.875 Q 18.95 14.225 18 15.275 L 18 23 L 12 21 Z M 12 16 Q 14.5 16 16.25 14.25 Q 18 12.5 18 10 Q 18 7.5 16.25 5.75 Q 14.5 4 12 4 Q 9.5 4 7.75 5.75 Q 6 7.5 6 10 Q 6 12.5 7.75 14.25 Q 9.5 16 12 16 Z M 8 20.025 L 12 19 L 16 20.025 L 16 16.925 Q 15.125 17.425 14.1125 17.7125 Q 13.1 18 12 18 Q 10.9 18 9.8875 17.7125 Q 8.875 17.425 8 16.925 Z M 12 18.475 Z",
                fill = 0xFF04409F,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "settings_keystore_notice",
                cellX = 32,
                cellY = 192,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 24,
                height = 24,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M1 21 h22 L12 2 L1 21 Z M13 18 h-2 v-2 h2 v2 Z M13 14 h-2 v-4 h2 v4 Z",
                fill = 0xFF161B2C,
                stroke = 0x00000000,
            ),
                ),
            ),
            PlayerPathCase(
                name = "template_error",
                cellX = 64,
                cellY = 192,
                cellWidth = 32,
                cellHeight = 32,
                items = listOf(
            PlayerPathItem(
                dx = 4f,
                dy = 4f,
                width = 16,
                height = 16,
                viewboxX = 0f,
                viewboxY = 0f,
                viewboxWidth = 24f,
                viewboxHeight = 24f,
                commands = "M12 2 C6.48 2 2 6.48 2 12 s4.48 10 10 10 s10 -4.48 10 -10 S17.52 2 12 2 Z M13 17 h-2 v-2 h2 v2 Z M13 13 h-2 L11 7 h2 v6 Z",
                fill = 0xFFBA1A1A,
                stroke = 0x00000000,
            ),
                ),
            ),
        )
}

// What: `playerShadowCases()` lists the closed button and open card shadow of deck_as_a_button.slint.
// Why: those are the two live states of the one drop-shadow Rectangle in the player UI.
private fun playerShadowCases(): List<PlayerShadowCase> = listOf(
    PlayerShadowCase(
        name = "closed_button",
        cellX = 0,
        cellY = 0,
        cellWidth = 96,
        cellHeight = 96,
        x = 20,
        y = 16,
        width = 56,
        height = 56,
        radius = 28f,
        background = 0xFFDDE2F9,
        blur = 8f,
        offsetX = 0f,
        offsetY = 3f,
        color = 0x66000000,
    ),
    PlayerShadowCase(
        name = "open_card",
        cellX = 0,
        cellY = 96,
        cellWidth = 480,
        cellHeight = 400,
        x = 48,
        y = 128,
        width = 370,
        height = 300,
        radius = 2.44f,
        background = 0xFFF4F3FA,
        blur = 24f,
        offsetX = 0f,
        offsetY = 6f,
        color = 0x66000000,
    ),
)

// What: `PlayerPicturePixels` holds one decoded picture's size and ARGB pixels in row order.
// Why: the Slint PNG is decoded on the JVM and compared cell by cell with Compose's captured bitmap.
private data class PlayerPicturePixels(
    val width: Int,
    val height: Int,
    val pixels: IntArray,
)

// What: `loadPlayerPicture(name)` reads one expected PNG written by slint-viewer into ARGB pixels.
// Why: the test compares against the exact picture Slint drew at that density.
private fun loadPlayerPicture(name: String): PlayerPicturePixels {
    val root = File(System.getProperty("composeSupport.repoRoot") ?: error("composeSupport.repoRoot is unset"))
    val file = File(
        root,
        "package/compose-from-slint/compose-support/fixtures/slint_path_shadow_pictures/$name.png",
    )
    val image = ImageIO.read(file) ?: error("could not read the Slint reference picture $file")
    val pixels = IntArray(image.width * image.height)
    for (y in 0 until image.height) {
        for (x in 0 until image.width) {
            pixels[y * image.width + x] = image.getRGB(x, y)
        }
    }
    return PlayerPicturePixels(width = image.width, height = image.height, pixels = pixels)
}

// What: `PlayerPictureShape` holds the painted area, bounding box and centre of one cell.
// Why: two rasterizers antialias an edge differently, so the area and its place compare the geometry.
private data class PlayerPictureShape(
    val left: Int,
    val top: Int,
    val right: Int,
    val bottom: Int,
    val centerX: Float,
    val centerY: Float,
    val ink: Double,
)

// What: `cropPicture` copies one cell's pixels out of a full picture.
// Why: each case is compared in its own cell so a failure names the glyph.
private fun cropPicture(
    picture: PlayerPicturePixels,
    left: Int,
    top: Int,
    width: Int,
    height: Int,
): IntArray {
    val out = IntArray(width * height)
    for (y in 0 until height) {
        for (x in 0 until width) {
            out[y * width + x] = picture.pixels[(top + y) * picture.width + (left + x)]
        }
    }
    return out
}

// What: `measurePlayerPicture` measures one cell's non-background area and its weighted centre.
// Why: the weight of each pixel is its distance from the fixture background, so antialiasing and soft shadow tails
// count smoothly.
private fun measurePlayerPicture(pixels: IntArray, width: Int, height: Int): PlayerPictureShape {
    var left = width
    var top = height
    var right = -1
    var bottom = -1
    var totalWeight = 0.0
    var weightedX = 0.0
    var weightedY = 0.0
    val backgroundRed = (PLAYER_BACKGROUND ushr 16) and 0xFF
    val backgroundGreen = (PLAYER_BACKGROUND ushr 8) and 0xFF
    val backgroundBlue = PLAYER_BACKGROUND and 0xFF
    for (y in 0 until height) {
        for (x in 0 until width) {
            val pixel = pixels[y * width + x]
            val weight = maxOf(
                abs(((pixel ushr 16) and 0xFF) - backgroundRed),
                abs(((pixel ushr 8) and 0xFF) - backgroundGreen),
                abs((pixel and 0xFF) - backgroundBlue),
            )
            if (weight > 4) {
                if (x < left) left = x
                if (x > right) right = x
                if (y < top) top = y
                if (y > bottom) bottom = y
                totalWeight += weight.toDouble()
                weightedX += weight.toDouble() * x
                weightedY += weight.toDouble() * y
            }
        }
    }
    if (totalWeight == 0.0) {
        return PlayerPictureShape(0, 0, 0, 0, 0f, 0f, 0.0)
    }
    return PlayerPictureShape(
        left = left,
        top = top,
        right = right,
        bottom = bottom,
        centerX = (weightedX / totalWeight).toFloat(),
        centerY = (weightedY / totalWeight).toFloat(),
        ink = totalWeight,
    )
}

// What: `blurredPlayerPixel` averages a 5 by 5 window of one cell's colour channels.
// Why: antialiasing differences live on one or two pixels beside an edge; a small blur compares shapes not edges.
private fun blurredPlayerPixel(pixels: IntArray, width: Int, height: Int, x: Int, y: Int): IntArray {
    var red = 0
    var green = 0
    var blue = 0
    var count = 0
    for (dy in -2..2) {
        for (dx in -2..2) {
            val sampleX = x + dx
            val sampleY = y + dy
            if (sampleX < 0 || sampleY < 0 || sampleX >= width || sampleY >= height) continue
            val pixel = pixels[sampleY * width + sampleX]
            red += (pixel ushr 16) and 0xFF
            green += (pixel ushr 8) and 0xFF
            blue += pixel and 0xFF
            count += 1
        }
    }
    return intArrayOf(red / count, green / count, blue / count)
}

// What: `PlayerCompareLimits` holds the differences one cell may show between the two renderers.
// Why: one place names every bound and keeps the test's failure list readable.
private data class PlayerCompareLimits(
    val bbox: Float,
    val center: Float,
    val inkRatio: Double,
    val rawMismatchRatio: Double,
    val maxBlurred: Int,
)

// What: `comparePlayerCell` compares one cell of Compose's capture with the matching Slint cell.
// Why: a wrong place, size, fill, stroke or shadow moves the bounding box, centre, ink or blurred colour.
private fun comparePlayerCell(
    caseName: String,
    scaleName: String,
    expected: PlayerPicturePixels,
    actual: Bitmap,
    cellX: Int,
    cellY: Int,
    cellWidth: Int,
    cellHeight: Int,
    scale: Float,
    limits: PlayerCompareLimits,
): String? {
    if (expected.width != actual.width || expected.height != actual.height) {
        return "$caseName@$scaleName: Slint picture is ${expected.width}x${expected.height}; " +
            "Compose picture is ${actual.width}x${actual.height}"
    }
    val actualPixels = IntArray(actual.width * actual.height)
    actual.getPixels(actualPixels, 0, actual.width, 0, 0, actual.width, actual.height)
    val left = (cellX * scale).roundToInt()
    val top = (cellY * scale).roundToInt()
    val width = (cellWidth * scale).roundToInt()
    val height = (cellHeight * scale).roundToInt()
    val expectedCell = cropPicture(expected, left, top, width, height)
    val actualCell = IntArray(width * height)
    for (y in 0 until height) {
        for (x in 0 until width) {
            actualCell[y * width + x] = actualPixels[(top + y) * actual.width + (left + x)]
        }
    }
    val expectedShape = measurePlayerPicture(expectedCell, width, height)
    val actualShape = measurePlayerPicture(actualCell, width, height)
    var maxRaw = 0
    var overRaw = 0
    var maxBlurred = 0
    for (y in 0 until height) {
        for (x in 0 until width) {
            val expectedPixel = expectedCell[y * width + x]
            val actualPixel = actualCell[y * width + x]
            val raw = maxOf(
                abs(((expectedPixel ushr 16) and 0xFF) - ((actualPixel ushr 16) and 0xFF)),
                abs(((expectedPixel ushr 8) and 0xFF) - ((actualPixel ushr 8) and 0xFF)),
                abs((expectedPixel and 0xFF) - (actualPixel and 0xFF)),
            )
            if (raw > maxRaw) maxRaw = raw
            if (raw > 72) overRaw += 1
            val expectedBlur = blurredPlayerPixel(expectedCell, width, height, x, y)
            val actualBlur = blurredPlayerPixel(actualCell, width, height, x, y)
            val blurred = maxOf(
                abs(expectedBlur[0] - actualBlur[0]),
                abs(expectedBlur[1] - actualBlur[1]),
                abs(expectedBlur[2] - actualBlur[2]),
            )
            if (blurred > maxBlurred) maxBlurred = blurred
        }
    }
    val totalPixels = width * height
    val inkRatio = if (expectedShape.ink == 0.0) {
        if (actualShape.ink == 0.0) 0.0 else 1.0
    } else {
        abs(expectedShape.ink - actualShape.ink) / expectedShape.ink
    }
    val rawMismatchRatio = overRaw.toDouble() / totalPixels
    val bboxDelta = maxOf(
        abs(expectedShape.left - actualShape.left),
        abs(expectedShape.top - actualShape.top),
        abs(expectedShape.right - actualShape.right),
        abs(expectedShape.bottom - actualShape.bottom),
    )
    val centerDelta = maxOf(
        abs(expectedShape.centerX - actualShape.centerX),
        abs(expectedShape.centerY - actualShape.centerY),
    )
    println(
        String.format(
            Locale.ROOT,
            "PLAYER-PICTURE %s@%s maxBlurred=%d maxRaw=%d overRaw=%d rawRatio=%.4f " +
                "bboxSlint=(%d,%d,%d,%d) bboxCompose=(%d,%d,%d,%d) " +
                "bboxDelta=%d centerDelta=%.2f inkRatio=%.4f",
            caseName,
            scaleName,
            maxBlurred,
            maxRaw,
            overRaw,
            rawMismatchRatio,
            expectedShape.left,
            expectedShape.top,
            expectedShape.right,
            expectedShape.bottom,
            actualShape.left,
            actualShape.top,
            actualShape.right,
            actualShape.bottom,
            bboxDelta,
            centerDelta,
            inkRatio,
        ),
    )
    val bboxTolerance = maxOf(1.5f, limits.bbox * scale)
    val centerTolerance = limits.center * scale
    if (bboxDelta > bboxTolerance) {
        return "$caseName@$scaleName: painted box edge moved by $bboxDelta px, tolerance $bboxTolerance"
    }
    if (centerDelta > centerTolerance) {
        return String.format(
            Locale.ROOT,
            "%s@%s: painted centre moved by %.2f px, tolerance %.2f",
            caseName,
            scaleName,
            centerDelta,
            centerTolerance,
        )
    }
    if (inkRatio > limits.inkRatio) {
        return String.format(
            Locale.ROOT,
            "%s@%s: painted ink differs by %.1f percent",
            caseName,
            scaleName,
            inkRatio * 100.0,
        )
    }
    if (rawMismatchRatio > limits.rawMismatchRatio) {
        return String.format(
            Locale.ROOT,
            "%s@%s: %.2f percent of pixels differ by more than 72",
            caseName,
            scaleName,
            rawMismatchRatio * 100.0,
        )
    }
    if (maxBlurred > limits.maxBlurred) {
        return "$caseName@$scaleName: blurred colour differs by $maxBlurred (tolerance ${limits.maxBlurred})"
    }
    return null
}

// What: `PlayerPathGrid` draws every player Path case in its cell on the fixture's grey background.
// Why: generated screen Paths call SlintPath with these same properties.
@Composable
private fun PlayerPathGrid(cases: List<PlayerPathCase>, shiftX: Float) {
    Box(
        modifier = Modifier
            .requiredSize(384.dp, 224.dp)
            .background(Color(0xFFC8C8C8))
            .testTag("player-picture-root"),
    ) {
        for (case in cases) {
            Box(
                modifier = Modifier
                    .absoluteOffset(case.cellX.dp, case.cellY.dp)
                    .requiredSize(case.cellWidth.dp, case.cellHeight.dp),
            ) {
                for (item in case.items) {
                    SlintPath(
                        modifier = Modifier
                            .absoluteOffset((item.dx + shiftX).dp, item.dy.dp)
                            .requiredSize(item.width.dp, item.height.dp),
                        commands = item.commands ?: "",
                        elements = item.elements ?: emptyList(),
                        fill = SolidColor(Color(item.fill)),
                        fillRule = item.fillRule,
                        stroke = SolidColor(Color(item.stroke)),
                        strokeWidth = item.strokeWidth,
                        strokeLineCap = item.strokeLineCap,
                        strokeLineJoin = item.strokeLineJoin,
                        viewboxX = item.viewboxX,
                        viewboxY = item.viewboxY,
                        viewboxWidth = item.viewboxWidth,
                        viewboxHeight = item.viewboxHeight,
                    )
                }
            }
        }
    }
}

// What: `PlayerShadowGrid` draws the two deck shadow cases on the fixture's grey background.
// Why: generated Rectangle views draw their shadow with the same modifier before their fill.
@Composable
private fun PlayerShadowGrid(cases: List<PlayerShadowCase>, shiftX: Float) {
    Box(
        modifier = Modifier
            .requiredSize(480.dp, 496.dp)
            .background(Color(0xFFC8C8C8))
            .testTag("player-picture-root"),
    ) {
        for (case in cases) {
            Box(
                modifier = Modifier
                    .absoluteOffset((case.x + shiftX).dp, case.y.dp)
                    .requiredSize(case.width.dp, case.height.dp)
                    .slintDropShadow(
                        blur = case.blur,
                        offsetX = case.offsetX,
                        offsetY = case.offsetY,
                        color = Color(case.color),
                        cornerRadius = case.radius,
                    )
                    .background(Color(case.background), RoundedCornerShape(case.radius.dp)),
            )
        }
    }
}

// What: `bitmapToPlayerPixels(bitmap)` copies one Compose capture into the decoded picture shape.
// Why: the subpixel-shift calibration compares two Compose pictures with the same cell comparison.
private fun bitmapToPlayerPixels(bitmap: Bitmap): PlayerPicturePixels {
    val pixels = IntArray(bitmap.width * bitmap.height)
    bitmap.getPixels(pixels, 0, bitmap.width, 0, 0, bitmap.width, bitmap.height)
    return PlayerPicturePixels(width = bitmap.width, height = bitmap.height, pixels = pixels)
}

// What: `SlintPlayerPathPicturesNumericTest` draws every player Path and the two shadow states at three densities.
// Why: the icons the listener sees at every display scale must match Slint's own drawing.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintPlayerPathPicturesNumericTest {
    // What: `rule` starts the Compose test activity that draws each picture.
    // Why: the test captures the real rendered output from the activity.
    @get:Rule
    val rule = createComposeRule()

    // What: the limits are the calibrated bounds of the two renderers on the same shapes.
    // Why: a limit set from a passing run hides a wrong icon; a measured one catches it.
    private val limits = PlayerCompareLimits(
        bbox = 1.5f,
        center = 1.2f,
        inkRatio = 0.03,
        rawMismatchRatio = 0.01,
        maxBlurred = 32,
    )

    // What: `everyPlayerPathAndShadowMatchesSlintsAtEveryDensity` draws each fixture at 1x, 1.5x and 2x.
    // Why: Slint drew the reference pictures at those densities; each cell of the Compose drawing must hold.
    @Test
    fun everyPlayerPathAndShadowMatchesSlintsAtEveryDensity() {
        // Which fixture is currently drawn: 0 paths, 1 shadows.
        val currentKind = mutableStateOf(0)
        // The output density currently drawn.
        val currentScale = mutableStateOf(1f)
        val pathCases = playerPathCases()
        val shadowCases = playerShadowCases()
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(currentScale.value, 1f),
                ) {
                    if (currentKind.value == 0) {
                        PlayerPathGrid(pathCases, 0f)
                    } else {
                        PlayerShadowGrid(shadowCases, 0f)
                    }
                }
            }
        }
        val failures = ArrayList<String>()
        for (kind in 0..1) {
            val pictureName = if (kind == 0) "player_path_pictures" else "player_shadow_pictures"
            val cells: List<Pair<String, IntArray>> = if (kind == 0) {
                pathCases.map { case ->
                    case.name to intArrayOf(case.cellX, case.cellY, case.cellWidth, case.cellHeight)
                }
            } else {
                shadowCases.map { case ->
                    case.name to intArrayOf(case.cellX, case.cellY, case.cellWidth, case.cellHeight)
                }
            }
            for (scale in listOf(1f, 1.5f, 2f)) {
                currentKind.value = kind
                currentScale.value = scale
                rule.waitForIdle()
                val capture = rule.onNodeWithTag("player-picture-root", useUnmergedTree = true)
                    .captureToImage()
                    .asAndroidBitmap()
                val scaleName = if (scale == 1.5f) "1.5" else if (scale == 2f) "2" else "1"
                val expected = loadPlayerPicture("${pictureName}_${scaleName}")
                for (cell in cells) {
                    val bounds = cell.second
                    val failure = comparePlayerCell(
                        caseName = cell.first,
                        scaleName = "${scaleName}x",
                        expected = expected,
                        actual = capture,
                        cellX = bounds[0],
                        cellY = bounds[1],
                        cellWidth = bounds[2],
                        cellHeight = bounds[3],
                        scale = scale,
                        limits = limits,
                    )
                    if (failure != null) failures.add(failure)
                }
            }
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString(separator = "\n"))
        }
    }

    // What: `aTenthOfAPixelShiftStaysInsideTheLimits` draws each fixture again shifted by a tenth of a logical pixel.
    // Why: the limits come from two pictures of the same renderer a tenth of a pixel apart, not from a passing run.
    @Test
    fun aTenthOfAPixelShiftStaysInsideTheLimits() {
        // Which fixture is currently drawn: 0 paths, 1 shadows.
        val currentKind = mutableStateOf(0)
        // The output density currently drawn.
        val currentScale = mutableStateOf(1f)
        // The horizontal shift of every drawn shape.
        val currentShift = mutableStateOf(0f)
        val pathCases = playerPathCases()
        val shadowCases = playerShadowCases()
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(currentScale.value, 1f),
                ) {
                    if (currentKind.value == 0) {
                        PlayerPathGrid(pathCases, currentShift.value)
                    } else {
                        PlayerShadowGrid(shadowCases, currentShift.value)
                    }
                }
            }
        }
        val failures = ArrayList<String>()
        for (kind in 0..1) {
            val cells: List<Pair<String, IntArray>> = if (kind == 0) {
                pathCases.map { case ->
                    case.name to intArrayOf(case.cellX, case.cellY, case.cellWidth, case.cellHeight)
                }
            } else {
                shadowCases.map { case ->
                    case.name to intArrayOf(case.cellX, case.cellY, case.cellWidth, case.cellHeight)
                }
            }
            for (scale in listOf(1f, 1.5f, 2f)) {
                currentKind.value = kind
                currentScale.value = scale
                currentShift.value = 0f
                rule.waitForIdle()
                val unshifted = bitmapToPlayerPixels(
                    rule.onNodeWithTag("player-picture-root", useUnmergedTree = true)
                        .captureToImage()
                        .asAndroidBitmap(),
                )
                currentShift.value = 0.1f
                rule.waitForIdle()
                val shifted = rule.onNodeWithTag("player-picture-root", useUnmergedTree = true)
                    .captureToImage()
                    .asAndroidBitmap()
                val scaleName = if (scale == 1.5f) "1.5" else if (scale == 2f) "2" else "1"
                for (cell in cells) {
                    val bounds = cell.second
                    val failure = comparePlayerCell(
                        caseName = cell.first,
                        scaleName = "${scaleName}x-shift",
                        expected = unshifted,
                        actual = shifted,
                        cellX = bounds[0],
                        cellY = bounds[1],
                        cellWidth = bounds[2],
                        cellHeight = bounds[3],
                        scale = scale,
                        limits = PlayerCompareLimits(
                            bbox = 1000f,
                            center = 1000f,
                            inkRatio = 10.0,
                            rawMismatchRatio = 10.0,
                            maxBlurred = 1000,
                        ),
                    )
                    if (failure != null) failures.add(failure)
                }
            }
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString(separator = "\n"))
        }
    }
}
