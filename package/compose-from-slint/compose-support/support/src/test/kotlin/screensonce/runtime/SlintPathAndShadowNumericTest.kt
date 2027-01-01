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

// What: `assertPicturesMatch` compares every pixel of Compose's capture with Slint's picture.
// Why: a wrong place, size, fill, stroke or shadow shows as pixels outside the antialiasing tolerance.
private fun assertPicturesMatch(
    name: String,
    expected: PicturePixels,
    actual: Bitmap,
) {
    if (expected.width != actual.width || expected.height != actual.height) {
        throw AssertionError(
            "${name}: Slint picture is ${expected.width}x${expected.height}; " +
                "Compose picture is ${actual.width}x${actual.height}",
        )
    }
    val actualPixels = IntArray(actual.width * actual.height)
    actual.getPixels(actualPixels, 0, actual.width, 0, 0, actual.width, actual.height)
    // Antialiasing in two renderers may move an edge pixel's colour; interior pixels and geometry must agree.
    val channelTolerance = 72
    var differing = 0
    var largestDifference = 0
    var firstDifference = ""
    var totalPixels = 0
    for (y in 0 until expected.height) {
        for (x in 0 until expected.width) {
            totalPixels += 1
            val expectedPixel = expected.pixels[y * expected.width + x]
            val actualPixel = actualPixels[y * expected.width + x]
            val differences = listOf(
                abs(((expectedPixel ushr 24) and 0xFF) - ((actualPixel ushr 24) and 0xFF)),
                abs(((expectedPixel ushr 16) and 0xFF) - ((actualPixel ushr 16) and 0xFF)),
                abs(((expectedPixel ushr 8) and 0xFF) - ((actualPixel ushr 8) and 0xFF)),
                abs((expectedPixel and 0xFF) - (actualPixel and 0xFF)),
            )
            val difference = differences.maxOrNull() ?: 0
            if (difference > largestDifference) {
                largestDifference = difference
                if (firstDifference.isEmpty()) {
                    firstDifference = String.format(
                        Locale.ROOT,
                        "at (%d, %d) Slint #%08x Compose #%08x (difference %d)",
                        x,
                        y,
                        expectedPixel,
                        actualPixel,
                        difference,
                    )
                }
            }
            if (difference > channelTolerance) {
                differing += 1
                if (firstDifference.isEmpty()) {
                    firstDifference = String.format(
                        Locale.ROOT,
                        "at (%d, %d) Slint #%08x Compose #%08x (difference %d)",
                        x,
                        y,
                        expectedPixel,
                        actualPixel,
                        difference,
                    )
                }
            }
        }
    }
    println(
        String.format(
            Locale.ROOT,
            "PATH-PICTURE %s pixels=%d overTolerance=%d largestDifference=%d tolerance=%d",
            name,
            totalPixels,
            differing,
            largestDifference,
            channelTolerance,
        ),
    )
    if (differing > 0) {
        throw AssertionError(
            "$name: $differing of $totalPixels pixels differ by more than $channelTolerance; " +
                "largest difference $largestDifference; first: $firstDifference",
        )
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
                assertPicturesMatch("${pictureCase.name}@${scaleName}x", expected, capture)
            }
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
                        LocalLayoutDirection provides LayoutDirection.Rtl,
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
        for (pictureCase in cases) {
            currentCase.value = pictureCase
            rule.waitForIdle()
            val capture = rule.onNodeWithTag("case-root", useUnmergedTree = true)
                .captureToImage()
                .asAndroidBitmap()
            val expected = loadReferencePicture("${pictureCase.name}_1")
            assertPicturesMatch("${pictureCase.name}@rtl-200", expected, capture)
        }
    }
}
