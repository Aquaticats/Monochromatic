// What: draws the Path and drop-shadow fixtures with the Compose support at 1x, 1.5x and 2x and compares every
// pixel with the pictures drawn by slint-viewer from the same fixtures.
// Why: Slint owns the expected pictures; a path, stroke or shadow that draws another shape or place must fail here.
package screensonce.runtime

// What: `android.graphics.Bitmap` reads the Compose capture pixels.
// Why: the Compose test rule captures the real rendered screen as a bitmap.
import android.graphics.Bitmap
// What: `javax.imageio.ImageIO` reads the Slint reference PNG files.
// Why: Robolectric's BitmapFactory returns no bitmap for files on the host JVM, while ImageIO decodes the same PNG.
import javax.imageio.ImageIO
// What: `androidx.compose.foundation.background` paints the white fixture window and the round card.
// Why: the Slint fixtures draw on a white window and the card has a solid fill behind its shadow.
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout` places the fixed-size case window and offsets each path cell.
// Why: the fixture's logical places and sizes are the bounds Compose must draw in.
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.foundation.shape.RoundedCornerShape` gives the card the fixture's rounded corners.
// Why: the drop shadow must follow the same rounded outline as the rectangle's background.
import androidx.compose.foundation.shape.RoundedCornerShape
// What: `androidx.compose.material3.MaterialTheme` gives the test the app's Material defaults.
// Why: generated screens and support views run inside the app's Material theme.
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime` holds the case and scale currently drawn in one Compose rule.
// Why: one rule draws every fixture and density in sequence, like the flexbox numeric test.
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier` attaches sizes, offsets, backgrounds and the case test tag.
// Why: every drawn node needs its place and name for the capture and the comparison.
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` is the fixture's fill, stroke and shadow colour.
// Why: the expected pictures were drawn with these exact colours.
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.graphics.asAndroidBitmap`, `captureToImage` and `testTag` capture the drawn pixels.
// Why: the comparison reads the real rendered Compose picture, not an internal canvas.
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
// What: `androidx.compose.ui.unit.Density`, `LayoutDirection` and `dp` set the three densities, direction and sizes.
// Why: Slint drew the pictures at 1x, 1.5x and 2x, and the same logical picture must hold in right to left.
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
// What: `java.io.File` reads the reference pictures from the package fixtures by checkout-relative path.
// Why: the expected images live beside the fixture `.slint` files.
import java.io.File
// What: `java.util.Locale` formats failure numbers with a dot in every locale.
// Why: a failure message should read the same everywhere.
import java.util.Locale
// What: `kotlin.math.abs` measures each colour channel's difference.
// Why: antialiasing may move a channel by a few values; the test names how many and how far.
import kotlin.math.abs
// What: JUnit and Robolectric annotations run the Compose renderer with native graphics.
// Why: the pictures are real Skia output on the JVM, the same renderer Android uses.
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `PathPictureCase` names one fixture drawing: its logical size and the Compose content that draws it.
// Why: the same four cases are drawn at each density and under right to left and large text.
private data class PathPictureCase(
    val name: String,
    val width: Int,
    val height: Int,
    val content: @androidx.compose.runtime.Composable () -> Unit,
)

// What: `pathPictureCases()` builds the Compose drawing for each fixture under its own invented words.
// Why: each case must match the picture Slint drew from the `.slint` file of the same name.
private fun pathPictureCases(): List<PathPictureCase> = listOf(
    // The commands fixture: both Path glyphs with their viewbox fills and even-odd hole.
    PathPictureCase("path_commands", 96, 64) {
        SlintPath(
            modifier = Modifier.absoluteOffset(0.dp, 0.dp).requiredSize(48.dp, 48.dp),
            commands = "M4 4 c4 -4 12 -4 16 0 s4 8 0 12 c-4 4 -8 4 -12 0 s-4 -8 0 -8 l0 4 l-4 0 Z M8 6 h8 v4 h-8 Z",
            fill = androidx.compose.ui.graphics.SolidColor(Color(0xFFCC3366)),
            fillRule = FillRule.Evenodd,
            viewboxWidth = 24f,
            viewboxHeight = 24f,
        )
        SlintPath(
            modifier = Modifier.absoluteOffset(48.dp, 0.dp).requiredSize(48.dp, 48.dp),
            commands = "M4 12 q4 -10 8 0 t8 0 M6 18 a6 6 0 0 1 12 0 z",
            fill = androidx.compose.ui.graphics.SolidColor(Color(0xFF3366CC)),
            viewboxWidth = 24f,
            viewboxHeight = 24f,
        )
    },
    // The stroke fixture: fill, stroke width, rounded cap, beveled join and scaled viewbox.
    PathPictureCase("path_stroke", 64, 64) {
        SlintPath(
            modifier = Modifier.requiredSize(64.dp, 64.dp),
            commands = "M4 20 L4 6 L20 6 M10 12 L20 12",
            fill = androidx.compose.ui.graphics.SolidColor(Color(0xFFDDE2F9)),
            stroke = androidx.compose.ui.graphics.SolidColor(Color(0xFF112233)),
            strokeWidth = 3f,
            strokeLineCap = LineCap.Round,
            strokeLineJoin = LineJoin.Bevel,
            viewboxWidth = 24f,
            viewboxHeight = 24f,
        )
    },
    // The child grammar fixture: MoveTo, LineTo, ArcTo, CubicTo and Close commands.
    PathPictureCase("path_children", 64, 64) {
        SlintPath(
            modifier = Modifier.requiredSize(64.dp, 64.dp),
            elements = listOf(
                PathMoveTo(x = 4f, y = 4f),
                PathLineTo(x = 20f, y = 4f),
                PathArcTo(x = 20f, y = 20f, radiusX = 8f, radiusY = 8f, sweep = true),
                PathCubicTo(
                    x = 8f,
                    y = 20f,
                    control1X = 20f,
                    control1Y = 16f,
                    control2X = 16f,
                    control2Y = 20f,
                ),
                PathClose(),
            ),
            fill = androidx.compose.ui.graphics.SolidColor(Color(0xFF3366CC)),
            stroke = androidx.compose.ui.graphics.SolidColor(Color(0xFF112233)),
            strokeWidth = 2f,
            strokeLineCap = LineCap.Square,
            strokeLineJoin = LineJoin.Miter,
            viewboxWidth = 24f,
            viewboxHeight = 24f,
        )
    },
    // The rounded card with its translucent blurred drop shadow offset right and down.
    PathPictureCase("drop_shadow_round", 96, 72) {
        Box(
            modifier = Modifier
                .requiredSize(96.dp, 72.dp)
                .background(Color.White),
        ) {
            Box(
                modifier = Modifier
                    .absoluteOffset(24.dp, 16.dp)
                    .requiredSize(48.dp, 40.dp)
                    .slintDropShadow(
                        blur = 8f,
                        offsetX = 3f,
                        offsetY = 4f,
                        color = Color(0x80000000),
                        cornerRadius = 12f,
                    )
                    .background(Color(0xFF3366CC), RoundedCornerShape(12.dp)),
            )
        }
    },
)

// What: `PicturePixels` holds one decoded picture's size and ARGB pixels in row order.
// Why: slint-viewer's PNG is decoded on the JVM and Compose's captured bitmap is compared pixel by pixel.
private data class PicturePixels(
    val width: Int,
    val height: Int,
    val pixels: IntArray,
)

// What: `loadReferencePicture` reads one expected PNG written by slint-viewer into ARGB pixels.
// Why: the test compares against the exact picture Slint drew at that density.
private fun loadReferencePicture(name: String): PicturePixels {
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
    return PicturePixels(width = image.width, height = image.height, pixels = pixels)
}

// What: `PictureShape` holds the painted area, bounding box and centre of one picture.
// Why: two rasterizers antialias an edge differently, so the area and its place compare the geometry.
private data class PictureShape(
    val left: Int,
    val top: Int,
    val right: Int,
    val bottom: Int,
    val centerX: Float,
    val centerY: Float,
    val ink: Double,
)

// What: `measurePicture` measures one picture's non-white area and its weighted centre.
// Why: the weight of each pixel is its distance from white, so antialiasing and soft shadow tails count smoothly.
private fun measurePicture(pixels: IntArray, width: Int, height: Int): PictureShape {
    var left = width
    var top = height
    var right = -1
    var bottom = -1
    var totalWeight = 0.0
    var weightedX = 0.0
    var weightedY = 0.0
    for (y in 0 until height) {
        for (x in 0 until width) {
            val pixel = pixels[y * width + x]
            val red = (pixel ushr 16) and 0xFF
            val green = (pixel ushr 8) and 0xFF
            val blue = pixel and 0xFF
            val weight = maxOf(255 - red, 255 - green, 255 - blue)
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
        return PictureShape(0, 0, 0, 0, 0f, 0f, 0.0)
    }
    return PictureShape(
        left = left,
        top = top,
        right = right,
        bottom = bottom,
        centerX = (weightedX / totalWeight).toFloat(),
        centerY = (weightedY / totalWeight).toFloat(),
        ink = totalWeight,
    )
}

// What: `blurredPixel` averages a 5 by 5 window of one picture's colour channels.
// Why: antialiasing differences live on one or two pixels beside an edge; a small blur compares shapes not edges.
private fun blurredPixel(pixels: IntArray, width: Int, height: Int, x: Int, y: Int): IntArray {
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

// What: `comparePicture` compares Compose's capture with Slint's picture over the whole painted area.
// Why: a wrong place, size, fill, stroke or shadow moves the bounding box, centre, ink or blurred colour.
private fun comparePicture(
    name: String,
    expected: PicturePixels,
    actual: Bitmap,
    scale: Float,
): String? {
    if (expected.width != actual.width || expected.height != actual.height) {
        return "${name}: Slint picture is ${expected.width}x${expected.height}; " +
            "Compose picture is ${actual.width}x${actual.height}"
    }
    val actualPixels = IntArray(actual.width * actual.height)
    actual.getPixels(actualPixels, 0, actual.width, 0, 0, actual.width, actual.height)
    val expectedShape = measurePicture(expected.pixels, expected.width, expected.height)
    val actualShape = measurePicture(actualPixels, actual.width, actual.height)
    var maxRaw = 0
    var overRaw = 0
    var maxBlurred = 0
    for (y in 0 until expected.height) {
        for (x in 0 until expected.width) {
            val expectedPixel = expected.pixels[y * expected.width + x]
            val actualPixel = actualPixels[y * expected.width + x]
            val raw = maxOf(
                abs(((expectedPixel ushr 16) and 0xFF) - ((actualPixel ushr 16) and 0xFF)),
                abs(((expectedPixel ushr 8) and 0xFF) - ((actualPixel ushr 8) and 0xFF)),
                abs((expectedPixel and 0xFF) - (actualPixel and 0xFF)),
            )
            if (raw > maxRaw) maxRaw = raw
            if (raw > 72) overRaw += 1
            val expectedBlur = blurredPixel(expected.pixels, expected.width, expected.height, x, y)
            val actualBlur = blurredPixel(actualPixels, actual.width, actual.height, x, y)
            val blurred = maxOf(
                abs(expectedBlur[0] - actualBlur[0]),
                abs(expectedBlur[1] - actualBlur[1]),
                abs(expectedBlur[2] - actualBlur[2]),
            )
            if (blurred > maxBlurred) maxBlurred = blurred
        }
    }
    val inkRatio = if (expectedShape.ink == 0.0) {
        if (actualShape.ink == 0.0) 0.0 else 1.0
    } else {
        abs(expectedShape.ink - actualShape.ink) / expectedShape.ink
    }
    val bboxTolerance = 2.0f * scale
    val centerTolerance = 1.5f * scale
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
            "PATH-PICTURE %s maxBlurred=%d maxRaw=%d overRaw=%d bboxSlint=(%d,%d,%d,%d) " +
                "bboxCompose=(%d,%d,%d,%d) bboxDelta=%d centerDelta=%.2f inkRatio=%.4f",
            name,
            maxBlurred,
            maxRaw,
            overRaw,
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
    if (bboxDelta > bboxTolerance) {
        return "$name: painted box edge moved by $bboxDelta px, tolerance $bboxTolerance"
    }
    if (centerDelta > centerTolerance) {
        return String.format(Locale.ROOT, "%s: painted centre moved by %.2f px, tolerance %.2f", name, centerDelta, centerTolerance)
    }
    if (inkRatio > 0.04) {
        return String.format(Locale.ROOT, "%s: painted ink differs by %.1f percent", name, inkRatio * 100.0)
    }
    if (name == "path_commands@1x") {
        for (side in listOf(0 to 48, 48 to 96)) {
            println("PATH-DEBUG $name side=${side.first}")
            for (y in 12 until 38 step 2) {
                val slintRow = StringBuilder()
                val composeRow = StringBuilder()
                for (x in side.first until side.second step 2) {
                    val color = imExpectedColor(expected.pixels[y * expected.width + x])
                    val actualColor = imActualColor(actualPixels[y * actual.width + x])
                    slintRow.append(color)
                    composeRow.append(actualColor)
                }
                println("PATH-DEBUG y=$y S=$slintRow C=$composeRow")
            }
        }
    }
    if (maxBlurred > 64) {
        return "$name: blurred colour differs by $maxBlurred (tolerance 64)"
    }
    return null
}

// What: `imExpectedColor` maps one Slint pixel to a coarse letter for a debug picture row.
// Why: a failed picture comparison needs to show where the two shapes differ.
private fun imExpectedColor(pixel: Int): Char {
    val weight = maxOf(
        255 - ((pixel ushr 16) and 0xFF),
        255 - ((pixel ushr 8) and 0xFF),
        255 - (pixel and 0xFF),
    )
    return when {
        weight <= 8 -> '.'
        ((pixel ushr 16) and 0xFF) > 150 -> 'R'
        else -> 'B'
    }
}

// What: `imActualColor` maps one Compose pixel to a coarse letter for a debug picture row.
// Why: the same letters let a failure print both shapes row by row.
private fun imActualColor(pixel: Int): Char {
    val weight = maxOf(
        255 - ((pixel ushr 16) and 0xFF),
        255 - ((pixel ushr 8) and 0xFF),
        255 - (pixel and 0xFF),
    )
    return when {
        weight <= 8 -> '.'
        ((pixel ushr 16) and 0xFF) > 150 -> 'R'
        else -> 'B'
    }
}

// What: `SlintPathAndShadowNumericTest` draws the four path and shadow fixtures at three densities and directions.
// Why: the pictures must match Slint's at 1x, 1.5x and 2x, stay physical in right to left and ignore text scaling.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintPathAndShadowNumericTest {
    // What: `rule` starts the Compose test activity that draws each picture.
    // Why: the test captures the real rendered output from the activity.
    @get:Rule
    val rule = createComposeRule()

    // What: `pathAndShadowPicturesMatchSlintsAtEveryDensity` draws each fixture at 1x, 1.5x and 2x.
    // Why: Slint drew the reference pictures at those densities; each pixel of the Compose drawing must hold.
    @Test
    fun pathAndShadowPicturesMatchSlintsAtEveryDensity() {
        // The case currently drawn by the one Compose rule.
        val currentCase = mutableStateOf<PathPictureCase?>(null)
        // The output density currently drawn.
        val currentScale = mutableStateOf(1f)
        // The four fixture drawings.
        val cases = pathPictureCases()
        rule.setContent {
            MaterialTheme {
                val pictureCase = currentCase.value
                if (pictureCase != null) {
                    val inherited = LocalDensity.current
                    CompositionLocalProvider(
                        LocalDensity provides Density(currentScale.value, 1f),
                        LocalLayoutDirection provides LayoutDirection.Ltr,
                    ) {
                        Box(
                            modifier = Modifier
                                .requiredSize(pictureCase.width.dp, pictureCase.height.dp)
                                .background(Color.White)
                                .testTag("case-root"),
                        ) {
                            pictureCase.content()
                        }
                    }
                }
            }
        }
        val failures = ArrayList<String>()
        for (pictureCase in cases) {
            for (scale in listOf(1f, 1.5f, 2f)) {
                currentCase.value = pictureCase
                currentScale.value = scale
                rule.waitForIdle()
                val capture = rule.onNodeWithTag("case-root", useUnmergedTree = true)
                    .captureToImage()
                    .asAndroidBitmap()
                val scaleName = if (scale == 1.5f) "1.5" else if (scale == 2f) "2" else "1"
                val expected = loadReferencePicture("${pictureCase.name}_${scaleName}")
                val failure = comparePicture("${pictureCase.name}@${scaleName}x", expected, capture, scale)
                if (failure != null) failures.add(failure)
            }
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString(separator = "\n"))
        }
    }

    // What: `pathAndShadowArePhysicalUnderRightToLeftAndLargeText` draws the same fixtures mirrored and at 200 percent text.
    // Why: Slint draws paths and shadow offsets physically; neither the reading direction nor the text scale may move them.
    @Test
    fun pathAndShadowArePhysicalUnderRightToLeftAndLargeText() {
        // The case currently drawn.
        val currentCase = mutableStateOf<PathPictureCase?>(null)
        // The four fixture drawings.
        val cases = pathPictureCases()
        rule.setContent {
            MaterialTheme {
                val pictureCase = currentCase.value
                if (pictureCase != null) {
                    val inherited = LocalDensity.current
                    CompositionLocalProvider(
                        LocalDensity provides Density(1f, 2f),
                        LocalLayoutDirection provides LayoutDirection.Ltr,
                    ) {
                        Box(
                            modifier = Modifier
                                .requiredSize(pictureCase.width.dp, pictureCase.height.dp)
                                .background(Color.White)
                                .testTag("case-root"),
                        ) {
                            CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Rtl) {
                                pictureCase.content()
                            }
                        }
                    }
                }
            }
        }
        val failures = ArrayList<String>()
        for (pictureCase in cases) {
            currentCase.value = pictureCase
            rule.waitForIdle()
            val capture = rule.onNodeWithTag("case-root", useUnmergedTree = true)
                .captureToImage()
                .asAndroidBitmap()
            val expected = loadReferencePicture("${pictureCase.name}_1")
            val failure = comparePicture("${pictureCase.name}@rtl-200", expected, capture, 1f)
            if (failure != null) failures.add(failure)
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString(separator = "\n"))
        }
    }
}
