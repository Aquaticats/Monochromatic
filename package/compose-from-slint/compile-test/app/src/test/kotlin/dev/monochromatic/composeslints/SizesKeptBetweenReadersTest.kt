// Checks that a size worked out for one layout serves the next one and still wakes both when it changes, and that all parts of
// a window measure text with one tool.
package dev.monochromatic.composeslints

// What: `CompositionLocalProvider` hands values to everything below it, and `SnapshotStateObserver` notes what a reader reads.
// Why: a layout of Compose reads through such an observer, so the test reads the way two layouts do.
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.runtime.snapshots.SnapshotStateObserver
// What: `FontFamily` names the platform's families, and `Density` is the pixel density with the text scale.
// Why: the font host answers with a family, and another text scale needs a measuring tool of its own.
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.Density
// What: `createComposeRule` runs a composition in a Compose test activity.
// Why: a measuring tool comes out of a composition.
import androidx.compose.ui.test.junit4.createComposeRule
// What: the support classes behind the generated screens.
// Why: the checks ask them for sizes and measuring tools the way a page does.
import dev.monochromatic.composeslints.screens.support.ItemState
import dev.monochromatic.composeslints.screens.support.LayoutInfo
import dev.monochromatic.composeslints.screens.support.LocalSlintFontHost
import dev.monochromatic.composeslints.screens.support.ProvideSlintFontDefaults
import dev.monochromatic.composeslints.screens.support.Prop
import dev.monochromatic.composeslints.screens.support.SlintFontHost
import dev.monochromatic.composeslints.screens.support.SlintLayoutReads
import dev.monochromatic.composeslints.screens.support.SlintTextMetrics
import dev.monochromatic.composeslints.screens.support.rememberSlintTextMetrics
// What: JUnit compares, and Robolectric supplies Android on the host JVM.
// Why: a failure names both sides.
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertSame
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `private class CountedItem` is an element with one length, which counts how often its size is worked out.
// Why: a remembered size shows only in work that was not done.
private class CountedItem : ItemState() {
    // How often the size was worked out.
    var workedOut: Int = 0

    // The length the size rests on.
    val length = Prop(40f, live = true)

    // Answers with the length and counts the question.
    override fun baseInfoH(ownHeight: Float): LayoutInfo {
        workedOut += 1
        return LayoutInfo(min = length.value, preferred = length.value)
    }
}

// What: `SizesKeptBetweenReadersTest` lets two readers ask for one size, and composes measuring tools at several places.
// Why: every layout of a page asks for everything inside it. Opening Settings read each property hundreds of times before sizes
// were kept between layouts, and composed each text three times before its parts shared a measuring tool.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class SizesKeptBetweenReadersTest {
    // What: `rule` hosts the compositions.
    // Why: states and measuring tools belong to one.
    @get:Rule
    val rule = createComposeRule()

    // What: two layouts ask for the same size, and the length below it changes afterwards.
    // Why: the second must not work it out again, yet has to hear of the change like the first.
    @Test
    fun aSizeIsWorkedOutOnceForTwoReadersAndWakesBoth() {
        val item = CountedItem()
        // The readers that were told of a change, in order.
        val woken = mutableListOf<String>()
        val observer = SnapshotStateObserver { told -> told() }
        observer.start()
        // Reads the size as the layout named `reader`.
        fun widthFor(reader: String): Float {
            var width = Float.NaN
            observer.observeReads(reader, onValueChangedForScope = { name -> woken.add(name) }) {
                width = SlintLayoutReads.whileReading { item.layoutInfoH().preferred }
            }
            return width
        }
        rule.runOnIdle {
            assertEquals(40f, widthFor("page"), 0f)
            assertEquals(40f, widthFor("group inside it"), 0f)
            assertEquals("the second reader took the size over", 1, item.workedOut)
            item.length.value = 56f
            Snapshot.sendApplyNotifications()
            assertEquals("both hear of the change", setOf("page", "group inside it"), woken.toSet())
            assertEquals(56f, widthFor("page"), 0f)
            assertEquals(56f, widthFor("group inside it"), 0f)
            assertEquals("the changed size was worked out once as well", 2, item.workedOut)
        }
        observer.stop()
    }

    // What: a window, a page in it and a part at another text scale each ask for a measuring tool.
    // Why: a text that is handed a second tool is measured and composed again, so equal parts share one. The window asks
    // before its own default font holds and names it, so that it shares the tool as well.
    @Test
    fun allPartsOfAWindowShareOneMeasuringTool() {
        // The tools by the part that asked for them.
        val tools = HashMap<String, SlintTextMetrics>()
        rule.setContent {
            CompositionLocalProvider(LocalSlintFontHost provides SlintFontHost { _ -> FontFamily.Default }) {
                tools["window"] = rememberSlintTextMetrics(windowFamily = "Invented Sans")
                ProvideSlintFontDefaults(family = "Invented Sans", variations = emptyList()) {
                    tools["page"] = rememberSlintTextMetrics()
                    CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density, fontScale = 2f)) {
                        tools["larger text"] = rememberSlintTextMetrics()
                    }
                }
            }
        }
        rule.runOnIdle {
            assertSame("window and page share one tool", tools["window"], tools["page"])
            assertNotSame("another text scale measures with its own", tools["page"], tools["larger text"])
        }
    }
}
