// Checks that a text's kept layout info follows its measurer and its font when they arrive after the first question.
package dev.monochromatic.composeslints

// What: `mutableIntStateOf` is a value Compose watches, and `Snapshot` is one consistent view of all such values.
// Why: one case starts a snapshot while an observer asks for a size.
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.snapshots.Snapshot
// What: `FontFamily` names the platform's families.
// Why: the fixed-width family gives the same words another width than the default one.
import androidx.compose.ui.text.font.FontFamily
// What: `createComposeRule` runs a composition in a Compose test activity.
// Why: the text measurer comes out of a composition.
import androidx.compose.ui.test.junit4.createComposeRule
// What: `HorizontalLayoutState` and `SlintBoxCell` are a generated row and one place in it, `Prop` is one property,
// and `ItemState`, `TextInputState` and `TextState` are the support classes behind generated texts.
// Why: the check asks them for their sizes the way a layout does.
import dev.monochromatic.composeslints.screens.support.HorizontalLayoutState
import dev.monochromatic.composeslints.screens.support.ItemState
import dev.monochromatic.composeslints.screens.support.Prop
import dev.monochromatic.composeslints.screens.support.SlintBoxCell
import dev.monochromatic.composeslints.screens.support.TextInputState
import dev.monochromatic.composeslints.screens.support.TextState
// What: `SlintTextMetrics` measures texts, and `rememberSlintTextMetrics` makes one for a composition.
// Why: it is installed after the first question, as a page does for a row it only now creates.
import dev.monochromatic.composeslints.screens.support.SlintTextMetrics
import dev.monochromatic.composeslints.screens.support.rememberSlintTextMetrics
// What: `assertEquals` and `assertNotEquals` compare the widths.
// Why: a failure names both.
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
// What: `Rule` and `Test` run the check under JUnit.
// Why: Robolectric measures the texts on the host JVM.
import org.junit.Rule
import org.junit.Test
// What: `RunWith`, `RobolectricTestRunner`, `Config` and `GraphicsMode` supply Android and native graphics.
// Why: the widths come from the real font measurer.
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `KeptLayoutInfoTest` asks a text for its width, lets its measurer or font arrive, and asks again.
// Why: layout info is kept until an input changes, so an input nobody observes leaves an estimate standing for good.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class KeptLayoutInfoTest {
    // What: `rule` hosts the composition the measurer comes from.
    // Why: a measurer holds the density and the fonts of its composition.
    @get:Rule
    val rule = createComposeRule()

    // What: `measurer()` composes once and returns the page's measurer.
    // Why: every case needs a real one.
    private fun measurer(): SlintTextMetrics {
        // Filled by the composition.
        var made: SlintTextMetrics? = null
        rule.setContent { made = rememberSlintTextMetrics() }
        rule.waitForIdle()
        return checkNotNull(made)
    }

    // What: `widthOf(text)` is the width a parent layout would give the text.
    // Why: both questions are asked in the same words.
    private fun widthOf(text: ItemState): Float = rule.runOnIdle { text.layoutInfoH().preferred }

    // What: `words(family)` is a text of a Settings row, with no measurer yet.
    // Why: its estimated width is far from its measured one.
    private fun words(): TextState = TextState().apply {
        text.init("Auto-play on select")
        fontSize.init(16f)
    }

    // What: a text asked before its measurer is there answers with its measured width once it is.
    // Why: a kept estimate made rows of Settings taller, because their words seemed not to fit.
    @Test
    fun aTextAskedTooEarlyIsMeasuredOnceItsMeasurerIsThere() {
        val metrics = measurer()
        val early = words()
        val estimate = widthOf(early)
        rule.runOnIdle { early.applyTextMetrics(metrics) }
        val late = words().apply { applyTextMetrics(metrics) }
        assertNotEquals("the estimate must differ from the measured width, or this shows nothing", estimate, widthOf(late))
        assertEquals("width after the measurer arrived", widthOf(late), widthOf(early), 0.01f)
    }

    // What: the same for a field a person types in.
    // Why: it keeps its size the same way.
    @Test
    fun aFieldAskedTooEarlyIsMeasuredOnceItsMeasurerIsThere() {
        val metrics = measurer()
        fun field() = TextInputState().apply { text.set("Auto-play on select") }
        val early = field()
        val estimate = widthOf(early)
        rule.runOnIdle { early.applyTextMetrics(metrics) }
        val late = field().apply { applyTextMetrics(metrics) }
        assertNotEquals("the estimate must differ from the measured width, or this shows nothing", estimate, widthOf(late))
        assertEquals("width after the measurer arrived", widthOf(late), widthOf(early), 0.01f)
    }

    // What: a row inside another row follows a text that both of them show.
    // Why: while the outer row asks, the text has already answered once, and an answer given again without being
    // noticed as read left the inner row with its old width for good.
    @Test
    fun aRowInsideAnotherFollowsATextBothShow() {
        val metrics = measurer()
        val text = words().apply { applyTextMetrics(metrics) }
        fun row(vararg shown: ItemState) = HorizontalLayoutState().apply {
            cells = { shown.map { item -> SlintBoxCell(infoH = item::infoH, infoV = item::infoV) } }
        }
        val inner = row(text)
        val outer = row(text, inner)
        widthOf(outer)
        val before = widthOf(inner)
        rule.runOnIdle { text.text.set("Auto-play on select, and on every other row too") }
        assertNotEquals("the longer words must need more room, or this shows nothing", before, widthOf(row(text)))
        assertEquals("width of the inner row after its text changed", widthOf(row(text)), widthOf(inner), 0.01f)
    }

    // What: a text shows a property that a child element changes through a link in both directions.
    // Why: the two sides share the outer property's value, and a property only its own component may write is not
    // observed, so the link must make it observed or the kept width stays.
    @Test
    fun aTextFollowsAPropertyThatALinkedChildChanges() {
        val metrics = measurer()
        val outer = Prop("Auto")
        val inner = Prop("Auto", live = true)
        rule.runOnIdle { inner.linkTwoWay(outer) }
        val text = words().apply {
            applyTextMetrics(metrics)
            text.bind { outer.value }
        }
        val before = widthOf(text)
        rule.runOnIdle { inner.value = "Auto-play on select" }
        val fresh = words().apply { applyTextMetrics(metrics) }
        assertNotEquals("the longer words must need more room, or this shows nothing", before, widthOf(fresh))
        assertEquals("width after the linked child changed the words", widthOf(fresh), widthOf(text), 0.01f)
    }

    // What: a text shows a property that starts with an expression and is assigned later.
    // Why: an assignment ends the expression, and whoever read only what the expression reads must notice that.
    @Test
    fun aTextFollowsAPropertyThatIsAssignedAfterItsExpressionWasRead() {
        val metrics = measurer()
        val shown = Prop("", live = true)
        rule.runOnIdle { shown.bind { "Auto" } }
        val text = words().apply {
            applyTextMetrics(metrics)
            text.bind { shown.value }
        }
        val before = widthOf(text)
        rule.runOnIdle { shown.value = "Auto-play on select" }
        val fresh = words().apply { applyTextMetrics(metrics) }
        assertNotEquals("the longer words must need more room, or this shows nothing", before, widthOf(fresh))
        assertEquals("width after the property was assigned", widthOf(fresh), widthOf(text), 0.01f)
    }

    // What: a text shows a plain property that starts with an expression and is assigned later.
    // Why: without a state cell of its own, the reader subscribed only to what the expression read, not to the
    // property whose expression the assignment removes.
    @Test
    fun aTextFollowsAPlainPropertyAssignedAfterItsExpressionWasRead() {
        val metrics = measurer()
        val shown = Prop("")
        rule.runOnIdle { shown.bind { "Auto" } }
        val text = words().apply {
            applyTextMetrics(metrics)
            text.bind { shown.value }
        }
        val before = widthOf(text)
        rule.runOnIdle { shown.value = "Auto-play on select" }
        val fresh = words().apply { applyTextMetrics(metrics) }
        assertNotEquals("the longer words must need more room, or this shows nothing", before, widthOf(fresh))
        assertEquals("width after the plain property was assigned", widthOf(fresh), widthOf(text), 0.01f)
    }

    // What: a text shows a property that gets its expression after it was read.
    // Why: installing a binding changes the value the reader sees, and a read of a plain property subscribed to no
    // cell that the new binding updates.
    @Test
    fun aTextFollowsABindingInstalledAfterItWasRead() {
        val metrics = measurer()
        val shown = Prop("Auto")
        val text = words().apply {
            applyTextMetrics(metrics)
            text.bind { shown.value }
        }
        val before = widthOf(text)
        rule.runOnIdle { shown.bind { "Auto-play on select" } }
        val fresh = words().apply { applyTextMetrics(metrics) }
        assertNotEquals("the longer words must need more room, or this shows nothing", before, widthOf(fresh))
        assertEquals("width after the binding was installed", widthOf(fresh), widthOf(text), 0.01f)
    }

    // What: a text shows a property that is linked to another one after it was read.
    // Why: linking moves what the reader sees to the other side's value, which the old plain read did not watch.
    @Test
    fun aTextFollowsALinkInstalledAfterItWasRead() {
        val metrics = measurer()
        val outer = Prop("Auto")
        val inner = Prop("Auto-play on select")
        val text = words().apply {
            applyTextMetrics(metrics)
            text.bind { outer.value }
        }
        val before = widthOf(text)
        rule.runOnIdle { outer.linkTwoWay(inner) }
        val fresh = words().apply { applyTextMetrics(metrics) }
        assertNotEquals("the longer words must need more room, or this shows nothing", before, widthOf(fresh))
        assertEquals("width after the link was made", widthOf(fresh), widthOf(text), 0.01f)
    }

    // What: a text shows a property that gets its own Compose state cell after it was read.
    // Why: the support classes make the window-place properties live when a screen reads them, and a reader that
    // missed that transition kept the old value.
    @Test
    fun aTextFollowsAPropertyMadeLiveAfterItWasRead() {
        val metrics = measurer()
        val shown = Prop("Auto")
        val text = words().apply {
            applyTextMetrics(metrics)
            text.bind { shown.value }
        }
        val before = widthOf(text)
        rule.runOnIdle {
            shown.makeLive()
            shown.value = "Auto-play on select"
        }
        val fresh = words().apply { applyTextMetrics(metrics) }
        assertNotEquals("the longer words must need more room, or this shows nothing", before, widthOf(fresh))
        assertEquals("width after the property became live", widthOf(fresh), widthOf(text), 0.01f)
    }

    // What: a text follows its font size after a built-in text state changes it.
    // Why: a built-in element's properties are support fields with no cell of their own until something writes
    // them, so the kept width must notice a size written after it was read.
    @Test
    fun aTextFollowsAFontSizeChangedAfterItWasRead() {
        val metrics = measurer()
        val text = words().apply { applyTextMetrics(metrics) }
        val before = widthOf(text)
        rule.runOnIdle { text.fontSize.set(30f) }
        val fresh = words().apply {
            applyTextMetrics(metrics)
            fontSize.set(30f)
        }
        assertNotEquals("the larger words must need more room, or this shows nothing", before, widthOf(fresh))
        assertEquals("width in the size that arrived late", widthOf(fresh), widthOf(text), 0.01f)
    }

    // What: a text asked before its font is resolved answers with the width in that font once it is.
    // Why: the font arrives with the text's own drawing, after the layout around it has asked.
    @Test
    fun aTextFollowsAFontThatArrivesLate() {
        val metrics = measurer()
        val text = words().apply { applyTextMetrics(metrics) }
        val before = widthOf(text)
        rule.runOnIdle { text.resolvedFontFamily = FontFamily.Monospace }
        val fresh = words().apply {
            applyTextMetrics(metrics)
            resolvedFontFamily = FontFamily.Monospace
        }
        assertNotEquals("both fonts must differ in width, or this shows nothing", before, widthOf(fresh))
        assertEquals("width in the font that arrived late", widthOf(fresh), widthOf(text), 0.01f)
    }

    // What: a size first asked for by an observer, while Compose starts a new snapshot, is readable in that snapshot.
    // Why: Compose numbers the new snapshot first and then tells its observers what changed. A kept size that an observer
    // makes at that moment is younger than the snapshot, and a composition started then could not read it.
    @Test
    fun aSizeMadeWhileASnapshotStartsIsReadableInIt() {
        val metrics = measurer()
        val text = words().apply { applyTextMetrics(metrics) }
        val changed = mutableIntStateOf(0)
        var asked = 0
        rule.runOnIdle {
            Snapshot.sendApplyNotifications()
            val observer = Snapshot.registerApplyObserver { _, _ ->
                asked += 1
                text.layoutInfoH()
                text.layoutInfoV(200f)
            }
            changed.intValue = 1
            val started = Snapshot.takeMutableSnapshot()
            observer.dispose()
            assertEquals("the observer must have asked while the snapshot started, or this shows nothing", 1, asked)
            val inside = started.enter { text.layoutInfoH().preferred to text.layoutInfoV(200f).preferred }
            started.apply()
            started.dispose()
            assertEquals("width and height after the snapshot", text.layoutInfoH().preferred to text.layoutInfoV(200f).preferred, inside)
        }
    }
}
