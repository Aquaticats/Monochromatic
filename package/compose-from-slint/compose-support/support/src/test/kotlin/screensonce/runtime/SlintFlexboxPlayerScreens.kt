// What: draws the player's four flexbox arrangements with invented words and the RTL flexbox cases.
// Why: the player arrangements and the reading-direction cases are the real screens and device answers the
// flexbox must serve.
package screensonce.runtime

// What: `androidx.compose.runtime.Composable` marks the screen drawing functions.
// Why: each arrangement screen is called from the Compose test content.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.ui.Modifier` attaches test tags to layout nodes.
// Why: the tests find each named layout element by its test tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` fills fixture rectangles.
// Why: a drawn rectangle is visible in the rendered frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.platform.testTag` names a layout node for the semantics tree.
// Why: the layout's own bounds are measured for named layout elements.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag

// What: `DrawFlexRtlRow` draws the padded flexbox row in the device's reading direction.
// Why: the same row is drawn LTR and RTL, and on RTL its padded box mirrors as one unit.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawRtlRow(rightToLeft: Boolean) { SlintFlexboxLayout(..., rightToLeft) { ... } }
// ```
@Composable
internal fun DrawFlexRtlRow(rightToLeft: Boolean) {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.NoWrap,
        paddingLeft = 8f,
        paddingRight = 16f,
        paddingTop = 4f,
        paddingBottom = 6f,
        spacing = 10f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        rightToLeft = rightToLeft,
    ) {
        Cell(source = SlintRectangle(width = 30f, height = 20f)) { FlexFill("first") }
        Cell(source = SlintRectangle(width = 50f, height = 20f)) { FlexFill("second", Color.Green) }
    }
}

// What: `DrawFlexRtlRowReverse` draws the padded row-reverse flexbox in the device's reading direction.
// Why: Slint already flows row-reverse right to left, so a right-to-left device must not mirror it again.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawRtlRowReverse(rightToLeft: Boolean) { SlintFlexboxLayout(direction = RowReverse, ..., rightToLeft) { ... } }
// ```
@Composable
internal fun DrawFlexRtlRowReverse(rightToLeft: Boolean) {
    SlintFlexboxLayout(
        direction = FlexDirection.RowReverse,
        wrap = FlexWrap.NoWrap,
        paddingLeft = 8f,
        paddingRight = 16f,
        paddingTop = 4f,
        paddingBottom = 6f,
        spacing = 10f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        rightToLeft = rightToLeft,
    ) {
        Cell(source = SlintRectangle(width = 30f, height = 20f)) { FlexFill("first") }
        Cell(source = SlintRectangle(width = 50f, height = 20f)) { FlexFill("second", Color.Green) }
    }
}

// What: `DrawFlexRtlColumn` draws the padded flexbox column with a left-aligned label and a swatch.
// Why: on RTL the column's main axis stays vertical and its cross-axis start moves to the right edge.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawRtlColumn(metrics, rightToLeft) { SlintFlexboxLayout(direction = Column, ..., rightToLeft) { ... } }
// ```
@Composable
internal fun DrawFlexRtlColumn(
    metrics: SlintTextMetrics,
    rightToLeft: Boolean,
) {
    SlintFlexboxLayout(
        direction = FlexDirection.Column,
        wrap = FlexWrap.NoWrap,
        paddingLeft = 8f,
        paddingRight = 16f,
        paddingTop = 4f,
        paddingBottom = 6f,
        spacing = 10f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        rightToLeft = rightToLeft,
    ) {
        Cell(source = SlintText(metrics, "Left", 16f, wrap = false)) {
            FlexTextFill("label", "Left", 16f, wrap = false)
        }
        Cell(source = SlintRectangle(width = 30f, height = 20f)) { FlexFill("swatch", Color.Blue) }
    }
}

// What: `DrawFlexRtlWrapReverse` draws the padded wrap-reverse row in the device's reading direction.
// Why: its lines reverse on the cross axis and on RTL its main axis mirrors once without flipping lines twice.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawRtlWrapReverse(rightToLeft: Boolean) { SlintFlexboxLayout(wrap = WrapReverse, ..., rightToLeft) { ... } }
// ```
@Composable
internal fun DrawFlexRtlWrapReverse(rightToLeft: Boolean) {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.WrapReverse,
        paddingLeft = 8f,
        paddingRight = 16f,
        paddingTop = 4f,
        paddingBottom = 6f,
        spacing = 8f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        crossAxisLineAlignment = FlexLineAlignment.Start,
        rightToLeft = rightToLeft,
    ) {
        Cell(source = SlintRectangle(width = 120f, height = 20f)) { FlexFill("a") }
        Cell(source = SlintRectangle(width = 120f, height = 30f)) { FlexFill("b", Color.Green) }
    }
}

// What: `DrawPlayerMemoryRow` draws the memory page row arrangement with invented words.
// Why: the player's wrapping label and stepper row is checked at a width where its controls wrap below.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawPlayerMemoryRow(metrics) { SlintFlexboxLayout { labelColumn; controls } }
// ```
@Composable
internal fun DrawPlayerMemoryRow(metrics: SlintTextMetrics) {
    val labelText = "Shelf memory reserve"
    val labelBox = SlintBox(
        horizontal = false,
        paddingLeft = 8f,
        paddingRight = 8f,
        alignment = BoxAlignment.Start,
        spacing = 0f,
        cells = { listOf(SlintBoxCell(source = SlintText(metrics, labelText, 16f, wrap = true), minHeight = 24f)) },
    )
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        paddingLeft = 8f,
        paddingRight = 8f,
        paddingTop = 8f,
        paddingBottom = 8f,
        spacingHorizontal = 12f,
        spacingVertical = 4f,
        alignment = BoxAlignment.Stretch,
        crossAxisAlignment = CrossAxisAlignment.Center,
        modifier = Modifier.testTag("rowContent"),
    ) {
        Cell(
            source = labelBox,
            minWidth = 132f,
            horizontalStretch = 1f,
        ) {
            SlintVerticalLayout(
                paddingLeft = 8f,
                paddingRight = 8f,
                alignment = BoxAlignment.Start,
                spacing = 0f,
                modifier = Modifier.testTag("labelColumn"),
            ) {
                Cell(source = SlintText(metrics, labelText, 16f, wrap = true), minHeight = 24f) {
                    FlexTextFill("labelLine", labelText, 16f, wrap = true)
                }
            }
        }
        Cell(source = SlintRectangle(width = 180f, height = 48f)) { FlexFill("controls", Color(0xFF447799)) }
    }
}

// What: `DrawPlayerTextSizeRow` draws the text size page row arrangement with invented words.
// Why: the player's wrapping label and fixed stepper row is checked at its wrapped width.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawPlayerTextSizeRow(metrics) { SlintFlexboxLayout { labelColumn; controls } }
// ```
@Composable
internal fun DrawPlayerTextSizeRow(metrics: SlintTextMetrics) {
    val labelText = "Letter size setting"
    val labelBox = SlintBox(
        horizontal = false,
        paddingLeft = 8f,
        paddingRight = 8f,
        alignment = BoxAlignment.Start,
        spacing = 0f,
        cells = { listOf(SlintBoxCell(source = SlintText(metrics, labelText, 16f, wrap = true), minHeight = 24f)) },
    )
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        paddingLeft = 8f,
        paddingRight = 8f,
        paddingTop = 8f,
        paddingBottom = 8f,
        spacingHorizontal = 12f,
        spacingVertical = 4f,
        alignment = BoxAlignment.Stretch,
        crossAxisAlignment = CrossAxisAlignment.Center,
        modifier = Modifier.testTag("rowContent"),
    ) {
        Cell(
            source = labelBox,
            minWidth = 156f,
            horizontalStretch = 1f,
        ) {
            SlintVerticalLayout(
                paddingLeft = 8f,
                paddingRight = 8f,
                alignment = BoxAlignment.Start,
                spacing = 0f,
                modifier = Modifier.testTag("labelColumn"),
            ) {
                Cell(source = SlintText(metrics, labelText, 16f, wrap = true), minHeight = 24f) {
                    FlexTextFill("labelLine", labelText, 16f, wrap = true)
                }
            }
        }
        Cell(source = SlintRectangle(width = 150f, height = 48f)) { FlexFill("controls", Color(0xFF447799)) }
    }
}

// What: `playerTitleColumn` builds the settings title and supporting line box info source.
// Why: the outer and inner settings flexboxes both use the same wrapping title column.
//
// In TS you'd write (pseudocode):
// ```ts
// function playerTitleColumn(metrics): SlintBox { ... }
// ```
private fun playerTitleColumn(metrics: SlintTextMetrics): SlintBox {
    val title = "Gentle playback hints"
    val line = "Loops and mixed order"
    return SlintBox(
        horizontal = false,
        paddingRight = 4f,
        alignment = BoxAlignment.Start,
        spacing = 0f,
        cells = {
            listOf(
                SlintBoxCell(source = SlintText(metrics, title, 16f, wrap = true)),
                SlintBoxCell(source = SlintText(metrics, line, 14f, wrap = true)),
            )
        },
    )
}

// What: `PlayerTitleCell` draws the settings title and supporting texts inside a title column cell.
// Why: both settings fixtures draw the same invented words and paragraph sizes.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintBoxScope.PlayerTitleCell(metrics) { Cell(titleBox) { SlintVerticalLayout { ... } } }
// ```
@Composable
private fun SlintBoxScope.PlayerTitleCell(metrics: SlintTextMetrics) {
    val titleBox = playerTitleColumn(metrics)
    val title = "Gentle playback hints"
    val line = "Loops and mixed order"
    Cell(
        source = titleBox,
        minWidth = 180f,
        horizontalStretch = 1f,
    ) {
        SlintVerticalLayout(
            paddingRight = 4f,
            alignment = BoxAlignment.Start,
            spacing = 0f,
            modifier = Modifier.testTag("titleColumn"),
        ) {
            Cell(source = SlintText(metrics, title, 16f, wrap = true)) {
                FlexTextFill("switchTitle", title, 16f, wrap = true)
            }
            Cell(source = SlintText(metrics, line, 14f, wrap = true)) {
                FlexTextFill("switchLine", line, 14f, wrap = true)
            }
        }
    }
}

// What: `PlayerSwitchBox` draws the fixed settings switch box cell.
// Why: the fixed width cell caps growth beside the stretching title column.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintBoxScope.PlayerSwitchBox() { Cell(Rectangle 52x32) { FlexFill("switchBox") } }
// ```
@Composable
private fun SlintBoxScope.PlayerSwitchBox() {
    Cell(source = SlintRectangle(width = 52f, height = 32f)) { FlexFill("switchBox", Color(0xFF447799)) }
}

// What: `DrawPlayerSettingsSwitchContent` draws the Settings switch row's outer no-wrap flexbox and inner wrap.
// Why: the icon, titles and switch are checked in the nested arrangement the player uses.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawPlayerSettingsSwitchContent(metrics) { SlintFlexboxLayout { iconColumn; switchText } }
// ```
@Composable
internal fun DrawPlayerSettingsSwitchContent(metrics: SlintTextMetrics) {
    val titleBox = playerTitleColumn(metrics)
    val switchText = SlintFlexbox(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        spacingHorizontal = 12f,
        spacingVertical = 8f,
        alignment = BoxAlignment.Stretch,
        crossAxisAlignment = CrossAxisAlignment.Center,
        cells = {
            listOf(
                SlintBoxCell(source = titleBox, minWidth = 180f, horizontalStretch = 1f),
                SlintBoxCell(source = SlintRectangle(width = 52f, height = 32f)),
            )
        },
    )
    val iconBox = SlintBox(
        horizontal = false,
        alignment = BoxAlignment.Center,
        cells = { listOf(SlintBoxCell(source = SlintRectangle(width = 40f, height = 40f))) },
    )
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.NoWrap,
        paddingLeft = 12f,
        paddingRight = 16f,
        paddingTop = 12f,
        paddingBottom = 12f,
        spacingHorizontal = 12f,
        alignment = BoxAlignment.Stretch,
        crossAxisAlignment = CrossAxisAlignment.Stretch,
        modifier = Modifier.testTag("switchContent"),
    ) {
        Cell(source = iconBox) {
            SlintVerticalLayout(
                alignment = BoxAlignment.Center,
                modifier = Modifier.testTag("iconColumn"),
            ) {
                Cell(source = SlintRectangle(width = 40f, height = 40f)) {
                    FlexFill("iconCircle", Color(0xFF447799))
                }
            }
        }
        Cell(source = switchText, horizontalStretch = 1f) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.Wrap,
                spacingHorizontal = 12f,
                spacingVertical = 8f,
                alignment = BoxAlignment.Stretch,
                crossAxisAlignment = CrossAxisAlignment.Center,
                modifier = Modifier.testTag("switchText"),
            ) {
                PlayerTitleCell(metrics)
                PlayerSwitchBox()
            }
        }
    }
}

// What: `DrawPlayerSettingsSwitchText` draws the Settings switch row's inner wrapping flexbox alone.
// Why: it is the second settings flexbox and is checked on its single line at its own width.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawPlayerSettingsSwitchText(metrics) { SlintFlexboxLayout { titleColumn; switchBox } }
// ```
@Composable
internal fun DrawPlayerSettingsSwitchText(metrics: SlintTextMetrics) {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        paddingLeft = 12f,
        paddingRight = 12f,
        paddingTop = 12f,
        paddingBottom = 12f,
        spacingHorizontal = 12f,
        spacingVertical = 8f,
        alignment = BoxAlignment.Stretch,
        crossAxisAlignment = CrossAxisAlignment.Center,
        modifier = Modifier.testTag("switchText"),
    ) {
        PlayerTitleCell(metrics)
        PlayerSwitchBox()
    }
}
