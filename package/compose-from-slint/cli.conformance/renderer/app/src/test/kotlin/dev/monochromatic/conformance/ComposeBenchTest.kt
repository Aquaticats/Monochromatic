// Draws every case the bench command lists with Compose under Robolectric native graphics, measures each
// named element's place, size and screen-reader facts, and writes the picture and the numbers beside the case.
package dev.monochromatic.conformance

import android.graphics.Bitmap
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextMotion
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.io.File
import java.io.FileOutputStream
import org.json.JSONArray
import org.json.JSONObject
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What:     `const val SETTLE_STEP_MS` is how far the manual test clock jumps in one settling step.
// Why:      the player's longest written animation is DeckAsAButton's 50 ms delay plus 383 ms travel
//           (`package/music-player/desktop-app/ui/deck_as_a_button.slint`), so one 1,000 ms step ends it, and a
//           second step ends an animation a timer starts on the first step's frame.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTLE_STEP_MS = 1_000L;
// ```
private const val SETTLE_STEP_MS = 1_000L

// What:     `const val SETTLE_STEPS` is how many settling steps one case takes before capture.
// Why:      the first step composes a screen and ends its initial animation, the second ends an animation a Timer
//           starts, and the third ends one a Timer started by the second step's frame starts.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTLE_STEPS = 3;
// ```
private const val SETTLE_STEPS = 3

// What:     `data class BenchCase` holds one case the TS command asked the bench to draw.
// Why:      One Gradle run draws every example and variant, so the case list arrives as JSON and each
//           case names its example, variant and settings.
data class BenchCase(
    val id: String,
    val example: String,
    val variant: String,
    val entry: String,
    val textScale: Float,
    val dark: Boolean,
    val rtl: Boolean,
    val width: Int,
    val height: Int,
    val font: String,
    val stateKind: String?,
    val stateElement: String?,
)

// What:     `class ComposeBenchTest` draws all cases in one Robolectric test.
// Why:      Starting Gradle once for every example matters more than starting one test per example.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class ComposeBenchTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    // What:     `settleAnimations` advances the manual Compose clock past the end of every finite animation.
    // Why:      the test rule's automatic clock does not advance the generated SlintMotionHost's withFrameNanos
    //           loop before capture, so pictures would show the first frame; a fixed manual advance also returns
    //           for a screen that never rests, so it cannot block the cases after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function settleAnimations(): void {
    //   for (let step = 0; step < SETTLE_STEPS; step += 1) {
    //     composeTestRule.mainClock.advanceTimeBy(SETTLE_STEP_MS, ignoreFrameDuration = true);
    //     composeTestRule.waitForIdle();
    //   }
    // }
    // ```
    private fun settleAnimations() {
        // Advance the manual clock one fixed step, then compose the values it settled.
        repeat(SETTLE_STEPS) {
            composeTestRule.mainClock.advanceTimeBy(SETTLE_STEP_MS, ignoreFrameDuration = true)
            composeTestRule.waitForIdle()
        }
    }

    private fun readCases(workDir: File): List<BenchCase> {
        val array = JSONArray(File(workDir, "cases.json").readText())
        val cases = ArrayList<BenchCase>()
        for (index in 0 until array.length()) {
            val item = array.getJSONObject(index)
            cases.add(
                BenchCase(
                    id = item.getString("id"),
                    example = item.getString("example"),
                    variant = item.getString("variant"),
                    entry = item.getString("entry"),
                    textScale = item.getDouble("textScale").toFloat(),
                    dark = item.getBoolean("dark"),
                    rtl = item.getBoolean("rtl"),
                    width = item.getInt("width"),
                    height = item.getInt("height"),
                    font = item.getString("font"),
                    stateKind = if (item.has("stateKind")) item.getString("stateKind") else null,
                    stateElement = if (item.has("stateElement")) item.getString("stateElement") else null,
                ),
            )
        }
        return cases
    }

    private fun dumpElements(
        node: SemanticsNode,
        out: JSONArray,
        isRoot: Boolean,
        rootBounds: androidx.compose.ui.geometry.Rect,
    ) {
        val tag = node.config.getOrNull(SemanticsProperties.TestTag)
        if (tag != null && !isRoot) {
            val contentDescription = node.config.getOrNull(SemanticsProperties.ContentDescription)?.joinToString(" ")
            val text = node.config.getOrNull(SemanticsProperties.Text)?.joinToString(" ") { it.text }
            val label = contentDescription ?: text
            val roleValue = node.config.getOrNull(SemanticsProperties.Role)
            val role = roleValue?.toString() ?: if (text != null) "Text" else null
            val toggle = node.config.getOrNull(SemanticsProperties.ToggleableState)?.name
            val selected = node.config.getOrNull(SemanticsProperties.Selected)
            val value = node.config.getOrNull(SemanticsProperties.EditableText)?.text
                ?: node.config.getOrNull(SemanticsProperties.StateDescription)
            val enabled = !node.config.contains(SemanticsProperties.Disabled)
            val actions = JSONArray()
            if (node.config.contains(SemanticsActions.OnClick)) {
                actions.put("click")
            }
            val bounds = node.boundsInRoot
            val x = (bounds.left - rootBounds.left).toDouble()
            val y = (bounds.top - rootBounds.top).toDouble()
            val element = JSONObject()
            element.put("name", tag)
            element.put("kind", if (text != null) "Text" else "Box")
            element.put("x", x)
            element.put("y", y)
            element.put("width", bounds.width.toDouble())
            element.put("height", bounds.height.toDouble())
            element.put("role", role ?: JSONObject.NULL)
            element.put("label", label ?: JSONObject.NULL)
            element.put("value", value ?: JSONObject.NULL)
            element.put("description", JSONObject.NULL)
            element.put("checked", if (toggle == null) JSONObject.NULL else toggle == "On")
            element.put("enabled", enabled)
            element.put("selected", selected ?: JSONObject.NULL)
            element.put("actions", actions)
            out.put(element)
        }
        for (child in node.children) {
            dumpElements(child, out, false, rootBounds)
        }
    }

    @Test(timeout = 600_000)
    fun drawEveryCase() {
        val workDir = File(System.getProperty("conformance.workDir") ?: error("conformance.workDir is unset"))
        val outDir = File(workDir, "compose")
        outDir.mkdirs()
        val cases = readCases(workDir)
        // Compose picks a family entry by the text's weight; one entry would draw weight 500 text at weight 400.
        val fontFile = File(cases.first().font)
        benchFontFile = fontFile
        val fontFamily = FontFamily(
            listOf(
                FontWeight.Normal,
                FontWeight.Medium,
                FontWeight.SemiBold,
                FontWeight.Bold,
            ).map { weight ->
                Font(
                    fontFile,
                    weight,
                    FontStyle.Normal,
                    FontVariation.Settings(FontVariation.weight(weight.weight)),
                )
            },
        )
        val current = mutableStateOf<BenchCase?>(null)
        // What:     `composeTestRule.mainClock.autoAdvance = false` makes the test clock advance only when asked.
        // Why:      an infinitely animating screen would otherwise keep the automatic clock busy forever and time
        //           the case out, and the cases after it with it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // composeTestRule.mainClock.autoAdvance = false;
        // ```
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    // Slint's parley lays text out with fractional advances. Android's default hinted text rounds each
                    // glyph advance to whole pixels, which came to 5 px over "42% done" at 130 percent and 7 px over a
                    // long line at 130 percent. TextMotion.Animated turns on Android's linear and subpixel text flags
                    // so both sides add the same advances; it changes no motion by itself.
                    LocalTextStyle provides TextStyle(
                        fontFamily = fontFamily,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                ) {
                    val benchCase = current.value
                    if (benchCase != null) {
                        val inherited = LocalDensity.current
                        val direction = if (benchCase.rtl) LayoutDirection.Rtl else LayoutDirection.Ltr
                        CompositionLocalProvider(
                            LocalDensity provides Density(inherited.density, benchCase.textScale),
                            LocalLayoutDirection provides direction,
                        ) {
                            Box(Modifier.requiredSize(benchCase.width.dp, benchCase.height.dp).testTag("bench-root")) {
                                drawExample(benchCase.entry, benchCase.dark, benchCase.rtl, benchCase.textScale)
                            }
                        }
                    } else {
                        Box(Modifier.fillMaxSize().testTag("__empty__"))
                    }
                }
            }
        }
        for (benchCase in cases) {
            val startedAt = System.nanoTime()
            var error: String? = null
            var bitmap: Bitmap? = null
            val elements = JSONArray()
            try {
                composeTestRule.runOnIdle { current.value = benchCase }
                composeTestRule.waitForIdle()
                val kind = benchCase.stateKind
                val element = benchCase.stateElement
                if (kind != null && element != null) {
                    val node = composeTestRule.onNodeWithTag(element, useUnmergedTree = true)
                    if (kind == "hovered") {
                        node.performMouseInput { moveTo(center) }
                    } else if (kind == "pressed") {
                        node.performMouseInput { moveTo(center); press() }
                    } else if (kind == "focused") {
                        node.performSemanticsAction(SemanticsActions.RequestFocus)
                    }
                    composeTestRule.waitForIdle()
                }
                settleAnimations()
                val rootNode = composeTestRule.onNodeWithTag("bench-root", useUnmergedTree = true).fetchSemanticsNode()
                val capture = try {
                    composeTestRule.onNodeWithTag("bench-root", useUnmergedTree = true).captureToImage()
                } catch (captureError: Throwable) {
                    throw IllegalStateException(
                        "capture failed: bounds=${rootNode.boundsInRoot} placed=${rootNode.layoutInfo.isPlaced} size=${rootNode.size} children=${rootNode.children.size} nodeCount=${rootNode.layoutInfo.getModifierInfo().size}",
                        captureError,
                    )
                }
                bitmap = capture.asAndroidBitmap()
                dumpElements(rootNode, elements, true, rootNode.boundsInRoot)
            } catch (throwable: Throwable) {
                error = throwable.stackTraceToString()
            }
            val elapsedMs = (System.nanoTime() - startedAt) / 1_000_000
            val folder = File(outDir, "${benchCase.example}/${benchCase.variant}")
            folder.mkdirs()
            if (bitmap != null) {
                val pngFile = File(folder, "compose.png")
                FileOutputStream(pngFile).use { stream ->
                    bitmap.compress(Bitmap.CompressFormat.PNG, 100, stream)
                }
            }
            val result = JSONObject()
            result.put("example", benchCase.example)
            result.put("variant", benchCase.variant)
            result.put("width", bitmap?.width ?: benchCase.width)
            result.put("height", bitmap?.height ?: benchCase.height)
            result.put("elements", elements)
            result.put("elapsedMs", elapsedMs)
            if (error != null) result.put("error", error)
            File(folder, "compose.json").writeText(result.toString(2))
        }
    }
}
