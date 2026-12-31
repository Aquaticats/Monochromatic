// What: draws every flexbox numeric fixture with the support flexbox layout and named elements.
// Why: every fixture is replayed through the user-visible Compose views, not the pure solver.
package screensonce.runtime

// What: `androidx.compose.foundation.layout.requiredSize` fixes a row's width or a child flexbox's size in dp.
// Why: several fixtures set an explicit width or height on an inner layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { requiredSize } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.runtime.Composable` marks the screen drawing functions.
// Why: each fixture screen is called from the Compose test content.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.ui.Modifier` attaches test tags and required sizes.
// Why: the tests find each named element by its test tag.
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
// What: `androidx.compose.ui.unit.dp` sets fixed layout sizes matching Slint logical pixels.
// Why: the test density is mdpi, so one dp is one logical pixel.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp

// What: `DrawFlexboxCase` draws one fixture's screen from its fixture name.
// Why: the numeric test iterates all measured fixtures and calls this one dispatcher.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawCase(name: String, metrics: SlintTextMetrics) { when (name) { ... } }
// ```
@Composable
internal fun DrawFlexboxCase(
    name: String,
    metrics: SlintTextMetrics,
) {
    when (name) {
        "flex_wrap" -> DrawWrap()
        "flex_shrink" -> DrawShrink()
        "flex_grow" -> DrawGrow()
        "flex_basis" -> DrawBasis()
        "flex_gaps" -> DrawGaps()
        "flex_spacing" -> DrawSpacing()
        "flex_alignment_main" -> DrawAlignmentMain()
        "flex_alignment_cross" -> DrawAlignmentCross()
        "flex_alignment_lines" -> DrawAlignmentLines()
        "flex_directions" -> DrawDirections()
        "flex_column_overflow" -> DrawColumnOverflow()
        "flex_column_wrap" -> DrawColumnWrap()
        "flex_hidden" -> DrawHidden()
        "flex_if_present" -> DrawIfPresent()
        "flex_if_absent" -> DrawIfAbsent()
        "flex_layout_order" -> DrawLayoutOrder()
        "flex_text_wrap" -> DrawTextWrap(metrics)
        "flex_text_200_percent" -> DrawText200(metrics)
        "flex_in_box" -> DrawInBox(metrics)
        "flex_rtl_row" -> DrawFlexRtlRow(rightToLeft = false)
        "flex_rtl_row_reverse" -> DrawFlexRtlRowReverse(rightToLeft = false)
        "flex_rtl_column" -> DrawFlexRtlColumn(metrics, rightToLeft = false)
        "flex_rtl_wrap_reverse" -> DrawFlexRtlWrapReverse(rightToLeft = false)
        "flex_chips_100" -> DrawChips()
        "player_memory_row" -> DrawPlayerMemoryRow(metrics)
        "player_text_size_row" -> DrawPlayerTextSizeRow(metrics)
        "player_settings_switch_content" -> DrawPlayerSettingsSwitchContent(metrics)
        "player_settings_switch_text" -> DrawPlayerSettingsSwitchText(metrics)
        else -> error("no Compose screen for fixture $name")
    }
}

// What: `DrawWrap` draws the 200 wide wrapping row with two lines.
// Why: default line stretch makes the second line start at y 79.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawWrap() { SlintFlexboxLayout { a; b; c } }
// ```
@Composable
private fun DrawWrap() {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        alignment = BoxAlignment.Start,
        spacing = 8f,
    ) {
        Cell(source = SlintRectangle(width = 80f, height = 30f)) { Fill("a") }
        Cell(source = SlintRectangle(width = 80f, height = 50f)) { Fill("b", Color.Green) }
        Cell(source = SlintRectangle(width = 50f, height = 20f)) { Fill("c", Color.Blue) }
    }
}

// What: `DrawShrink` draws the two shrinking rows and the minimum-limited lone cell.
// Why: proportional shrink and the minimum floor are checked against Slint's widths.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawShrink() { SlintVerticalLayout { shrinking; limited; proportional } }
// ```
@Composable
private fun DrawShrink() {
    SlintVerticalLayout(alignment = BoxAlignment.Start, spacing = 0f) {
        Cell(source = SlintRectangle(height = 40f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("shrinking"),
            ) {
                Cell(source = SlintRectangle(preferredWidth = 150f, height = 30f)) { Fill("a") }
                Cell(source = SlintRectangle(preferredWidth = 150f, height = 30f)) { Fill("b", Color.Green) }
            }
        }
        Cell(source = SlintRectangle(height = 40f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("limited").then(Modifier.requiredSize(100.dp, 40.dp)),
            ) {
                Cell(source = SlintRectangle(preferredWidth = 150f, minWidth = 120f, height = 20f)) {
                    Fill("lone", Color.Blue)
                }
            }
        }
        Cell(source = SlintRectangle(height = 40f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("proportional").then(Modifier.requiredSize(150.dp, 40.dp)),
            ) {
                Cell(source = SlintRectangle(preferredWidth = 100f, height = 20f)) { Fill("p1") }
                Cell(source = SlintRectangle(preferredWidth = 200f, height = 20f)) { Fill("p2", Color.Green) }
            }
        }
    }
}

// What: `DrawGrow` draws the four growth rows: all-zero fallback, equal weight, a max cap and a mixed container.
// Why: Slint's grow weights, caps and container-wide fallback are checked in one fixture.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawGrow() { SlintVerticalLayout { allZero; weighted; capped; mixed } }
// ```
@Composable
private fun DrawGrow() {
    SlintVerticalLayout(alignment = BoxAlignment.Start, spacing = 0f) {
        Cell(source = SlintRectangle(height = 50f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Stretch,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("allZero"),
            ) {
                Cell(source = SlintRectangle(preferredWidth = 60f, height = 20f)) { Fill("a") }
                Cell(source = SlintRectangle(preferredWidth = 60f, height = 20f)) { Fill("b", Color.Green) }
            }
        }
        Cell(source = SlintRectangle(height = 50f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Stretch,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("weighted"),
            ) {
                Cell(
                    source = SlintRectangle(preferredWidth = 60f, height = 20f, horizontalStretch = 1f),
                ) { Fill("c") }
                Cell(source = SlintRectangle(preferredWidth = 60f, height = 20f)) { Fill("d", Color.Green) }
            }
        }
        Cell(source = SlintRectangle(height = 50f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Stretch,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("capped").then(Modifier.requiredSize(100.dp, 50.dp)),
            ) {
                Cell(source = SlintRectangle(maxWidth = 20f, height = 20f, horizontalStretch = 1f)) {
                    Fill("e")
                }
                Cell(source = SlintRectangle(maxWidth = 100f, height = 20f, horizontalStretch = 1f)) {
                    Fill("f", Color.Green)
                }
                Cell(source = SlintRectangle(maxWidth = 100f, height = 20f, horizontalStretch = 1f)) {
                    Fill("g", Color.Blue)
                }
            }
        }
        Cell(source = SlintRectangle(height = 80f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.Wrap,
                alignment = BoxAlignment.Stretch,
                crossAxisAlignment = CrossAxisAlignment.Start,
                crossAxisLineAlignment = FlexLineAlignment.Start,
                modifier = Modifier.testTag("mixed").then(Modifier.requiredSize(140.dp, 80.dp)),
            ) {
                Cell(
                    source = SlintRectangle(preferredWidth = 60f, height = 20f, horizontalStretch = 0f),
                ) { Fill("h") }
                Cell(
                    source = SlintRectangle(preferredWidth = 60f, height = 20f, horizontalStretch = 0f),
                ) { Fill("i", Color.Green) }
                Cell(
                    source = SlintRectangle(preferredWidth = 60f, height = 20f, horizontalStretch = 1f),
                ) { Fill("j", Color.Blue) }
            }
        }
    }
}

// What: `DrawBasis` draws the hypothetical-size wrap and the weighted grow rows.
// Why: a cell's basis is preferred clamped to max, and grow adds room by stretch weight.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawBasis() { SlintVerticalLayout { hypothetical; weighted; minimum } }
// ```
@Composable
private fun DrawBasis() {
    SlintVerticalLayout(alignment = BoxAlignment.Start, spacing = 0f) {
        Cell(source = SlintRectangle(height = 50f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.Wrap,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("hypothetical").then(Modifier.requiredSize(100.dp, 50.dp)),
            ) {
                Cell(source = SlintRectangle(preferredWidth = 120f, maxWidth = 80f, height = 20f)) {
                    Fill("a")
                }
                Cell(source = SlintRectangle(preferredWidth = 20f, maxWidth = 100f, height = 20f)) {
                    Fill("b", Color.Green)
                }
            }
        }
        Cell(source = SlintRectangle(height = 50f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Stretch,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("weighted"),
            ) {
                Cell(source = SlintRectangle(preferredWidth = 30f, height = 20f, horizontalStretch = 1f)) {
                    Fill("c")
                }
                Cell(source = SlintRectangle(preferredWidth = 70f, height = 20f, horizontalStretch = 2f)) {
                    Fill("d", Color.Green)
                }
            }
        }
        Cell(source = SlintRectangle(height = 50f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("minimum").then(Modifier.requiredSize(200.dp, 50.dp)),
            ) {
                Cell(source = SlintRectangle(preferredWidth = 10f, minWidth = 40f, height = 20f)) {
                    Fill("e")
                }
            }
        }
    }
}

// What: `DrawGaps` draws the padded wrapping row with both gaps set.
// Why: padding and the two spacer values place the cells.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawGaps() { SlintFlexboxLayout(padding, horizontalGap, verticalGap) { a; b; c; d } }
// ```
@Composable
private fun DrawGaps() {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        paddingLeft = 4f,
        paddingRight = 6f,
        paddingTop = 4f,
        paddingBottom = 6f,
        spacingHorizontal = 12f,
        spacingVertical = 8f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        crossAxisLineAlignment = FlexLineAlignment.Start,
    ) {
        Cell(source = SlintRectangle(width = 80f, height = 30f)) { Fill("a") }
        Cell(source = SlintRectangle(width = 80f, height = 50f)) { Fill("b", Color.Green) }
        Cell(source = SlintRectangle(width = 60f, height = 20f)) { Fill("c", Color.Blue) }
        Cell(source = SlintRectangle(width = 60f, height = 20f)) { Fill("d", Color.Cyan) }
    }
}

// What: `DrawSpacing` draws the wrapping row with one spacing value applied to both gaps.
// Why: spacing-horizontal and spacing-vertical both default to spacing.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawSpacing() { SlintFlexboxLayout(spacing = 10f) { a; b; c } }
// ```
@Composable
private fun DrawSpacing() {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        spacing = 10f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        crossAxisLineAlignment = FlexLineAlignment.Start,
    ) {
        Cell(source = SlintRectangle(width = 60f, height = 20f)) { Fill("a") }
        Cell(source = SlintRectangle(width = 60f, height = 30f)) { Fill("b", Color.Green) }
        Cell(source = SlintRectangle(width = 60f, height = 20f)) { Fill("c", Color.Blue) }
    }
}

// What: `AlignmentMainRow` draws one 200 wide flexbox row of two cells under one main-axis alignment.
// Why: every main-axis alignment value is checked against Slint's measured positions.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun AlignmentMainRow(rowTag, alignment, aTag, bTag, stretching) { ... }
// ```
@Composable
private fun AlignmentMainRow(
    rowTag: String,
    alignment: BoxAlignment,
    aTag: String,
    bTag: String,
    stretching: Boolean = false,
) {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.NoWrap,
        spacing = 10f,
        alignment = alignment,
        crossAxisAlignment = CrossAxisAlignment.Start,
        modifier = Modifier.testTag(rowTag).then(Modifier.requiredSize(200.dp, 40.dp)),
    ) {
        if (stretching) {
            Cell(source = SlintRectangle(preferredWidth = 20f, height = 20f)) { Fill(aTag) }
            Cell(source = SlintRectangle(preferredWidth = 20f, height = 20f)) { Fill(bTag, Color.Green) }
        } else {
            Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill(aTag) }
            Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill(bTag, Color.Green) }
        }
    }
}

// What: `DrawAlignmentMain` draws the seven main-axis alignment rows in one start-aligned column.
// Why: start, center, end, space-between, space-around, space-evenly and stretch are all checked.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawAlignmentMain() { SlintVerticalLayout { ... } }
// ```
@Composable
private fun DrawAlignmentMain() {
    SlintVerticalLayout(alignment = BoxAlignment.Start, spacing = 0f) {
        Cell(source = SlintRectangle(height = 40f)) {
            AlignmentMainRow("rowStart", BoxAlignment.Start, "startA", "startB")
        }
        Cell(source = SlintRectangle(height = 40f)) {
            AlignmentMainRow("rowCenter", BoxAlignment.Center, "centerA", "centerB")
        }
        Cell(source = SlintRectangle(height = 40f)) {
            AlignmentMainRow("rowEnd", BoxAlignment.End, "endA", "endB")
        }
        Cell(source = SlintRectangle(height = 40f)) {
            AlignmentMainRow("rowBetween", BoxAlignment.SpaceBetween, "betweenA", "betweenB")
        }
        Cell(source = SlintRectangle(height = 40f)) {
            AlignmentMainRow("rowAround", BoxAlignment.SpaceAround, "aroundA", "aroundB")
        }
        Cell(source = SlintRectangle(height = 40f)) {
            AlignmentMainRow("rowEvenly", BoxAlignment.SpaceEvenly, "evenlyA", "evenlyB")
        }
        Cell(source = SlintRectangle(height = 40f)) {
            AlignmentMainRow("rowStretch", BoxAlignment.Stretch, "stretchA", "stretchB", stretching = true)
        }
    }
}

// What: `DrawAlignmentCross` draws the five cross-axis cases in one start-aligned column.
// Why: container start, center, end, stretch and one cell's self end placement are checked.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawAlignmentCross() { SlintVerticalLayout { ... } }
// ```
@Composable
private fun DrawAlignmentCross() {
    SlintVerticalLayout(alignment = BoxAlignment.Start, spacing = 0f) {
        Cell(source = SlintRectangle(height = 50f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("rowStart"),
            ) {
                Cell(source = SlintRectangle(width = 40f, height = 20f)) { Fill("startCell") }
            }
        }
        Cell(source = SlintRectangle(height = 50f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Center,
                modifier = Modifier.testTag("rowCenter"),
            ) {
                Cell(source = SlintRectangle(width = 40f, height = 20f)) { Fill("centerCell", Color.Green) }
            }
        }
        Cell(source = SlintRectangle(height = 50f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.End,
                modifier = Modifier.testTag("rowEnd"),
            ) {
                Cell(source = SlintRectangle(width = 40f, height = 20f)) { Fill("endCell", Color.Blue) }
            }
        }
        Cell(source = SlintRectangle(height = 50f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Stretch,
                modifier = Modifier.testTag("rowStretch"),
            ) {
                Cell(source = SlintRectangle(width = 40f, preferredHeight = 20f)) { Fill("stretchCell", Color.Cyan) }
            }
        }
        Cell(source = SlintRectangle(height = 50f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.NoWrap,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Center,
                modifier = Modifier.testTag("rowSelf"),
            ) {
                Cell(
                    source = SlintRectangle(width = 40f, height = 20f),
                    crossAxisAlignment = CrossAxisAlignment.End,
                ) { Fill("selfCell", Color.Yellow) }
            }
        }
    }
}

// What: `AlignmentLinesRow` draws one 80 high wrapping flexbox of two lines under one line alignment.
// Why: every cross-axis line alignment value is checked against Slint's measured positions.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun AlignmentLinesRow(rowTag, lineAlignment, aTag, bTag, cTag) { ... }
// ```
@Composable
private fun AlignmentLinesRow(
    rowTag: String,
    lineAlignment: FlexLineAlignment,
    aTag: String,
    bTag: String,
    cTag: String,
) {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        spacing = 8f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        crossAxisLineAlignment = lineAlignment,
        modifier = Modifier.testTag(rowTag).then(Modifier.requiredSize(200.dp, 80.dp)),
    ) {
        Cell(source = SlintRectangle(width = 80f, height = 20f)) { Fill(aTag) }
        Cell(source = SlintRectangle(width = 80f, height = 40f)) { Fill(bTag, Color.Green) }
        Cell(source = SlintRectangle(width = 60f, height = 20f)) { Fill(cTag, Color.Blue) }
    }
}

// What: `DrawAlignmentLines` draws the seven line-alignment rows in one start-aligned column.
// Why: start, center, end, space-between, space-around, space-evenly and stretch are all checked.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawAlignmentLines() { SlintVerticalLayout { ... } }
// ```
@Composable
private fun DrawAlignmentLines() {
    SlintVerticalLayout(alignment = BoxAlignment.Start, spacing = 0f) {
        Cell(source = SlintRectangle(height = 80f)) {
            AlignmentLinesRow("linesStart", FlexLineAlignment.Start, "startA", "startB", "startC")
        }
        Cell(source = SlintRectangle(height = 80f)) {
            AlignmentLinesRow("linesCenter", FlexLineAlignment.Center, "centerA", "centerB", "centerC")
        }
        Cell(source = SlintRectangle(height = 80f)) {
            AlignmentLinesRow("linesEnd", FlexLineAlignment.End, "endA", "endB", "endC")
        }
        Cell(source = SlintRectangle(height = 80f)) {
            AlignmentLinesRow("linesBetween", FlexLineAlignment.SpaceBetween, "betweenA", "betweenB", "betweenC")
        }
        Cell(source = SlintRectangle(height = 80f)) {
            AlignmentLinesRow("linesAround", FlexLineAlignment.SpaceAround, "aroundA", "aroundB", "aroundC")
        }
        Cell(source = SlintRectangle(height = 80f)) {
            AlignmentLinesRow("linesEvenly", FlexLineAlignment.SpaceEvenly, "evenlyA", "evenlyB", "evenlyC")
        }
        Cell(source = SlintRectangle(height = 80f)) {
            AlignmentLinesRow("linesStretch", FlexLineAlignment.Stretch, "stretchA", "stretchB", "stretchC")
        }
    }
}

// What: `DrawDirections` draws row-reverse, column, column-reverse and wrap-reverse.
// Why: the item order and line order of each reversed direction are checked against Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawDirections() { SlintVerticalLayout { ... } }
// ```
@Composable
private fun DrawDirections() {
    SlintVerticalLayout(alignment = BoxAlignment.Start, spacing = 0f) {
        Cell(source = SlintRectangle(height = 40f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.RowReverse,
                wrap = FlexWrap.NoWrap,
                spacing = 10f,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("rowReverse").then(Modifier.requiredSize(200.dp, 40.dp)),
            ) {
                Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("rA") }
                Cell(source = SlintRectangle(width = 30f, height = 20f)) { Fill("rB", Color.Green) }
                Cell(source = SlintRectangle(width = 40f, height = 20f)) { Fill("rC", Color.Blue) }
            }
        }
        Cell(source = SlintRectangle(height = 100f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Column,
                wrap = FlexWrap.NoWrap,
                spacing = 8f,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("columnRow").then(Modifier.requiredSize(200.dp, 100.dp)),
            ) {
                Cell(source = SlintRectangle(width = 30f, height = 20f)) { Fill("cA") }
                Cell(source = SlintRectangle(width = 50f, height = 30f)) { Fill("cB", Color.Green) }
            }
        }
        Cell(source = SlintRectangle(height = 100f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.ColumnReverse,
                wrap = FlexWrap.NoWrap,
                spacing = 8f,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("columnReverseRow").then(Modifier.requiredSize(200.dp, 100.dp)),
            ) {
                Cell(source = SlintRectangle(width = 30f, height = 20f)) { Fill("crA") }
                Cell(source = SlintRectangle(width = 50f, height = 30f)) { Fill("crB", Color.Green) }
            }
        }
        Cell(source = SlintRectangle(height = 100f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.WrapReverse,
                spacing = 8f,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                crossAxisLineAlignment = FlexLineAlignment.Start,
                modifier = Modifier.testTag("wrapReverseRow").then(Modifier.requiredSize(200.dp, 100.dp)),
            ) {
                Cell(source = SlintRectangle(width = 150f, height = 20f)) { Fill("wA") }
                Cell(source = SlintRectangle(width = 150f, height = 30f)) { Fill("wB", Color.Green) }
            }
        }
    }
}

// What: `DrawColumnOverflow` draws the wrapping column whose columns overflow its width.
// Why: the solver re-solves without wrapping and lets the column overflow downward.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawColumnOverflow() { SlintFlexboxLayout(direction = Column) { a; b; c } }
// ```
@Composable
private fun DrawColumnOverflow() {
    SlintFlexboxLayout(
        direction = FlexDirection.Column,
        wrap = FlexWrap.Wrap,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        spacing = 0f,
    ) {
        Cell(source = SlintRectangle(width = 60f, height = 50f)) { Fill("a") }
        Cell(source = SlintRectangle(width = 60f, height = 50f)) { Fill("b", Color.Green) }
        Cell(source = SlintRectangle(width = 60f, height = 50f)) { Fill("c", Color.Blue) }
    }
}

// What: `DrawColumnWrap` draws the wrapping column with enough height for two columns.
// Why: the second column sits at the horizontal gap after the first.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawColumnWrap() { SlintFlexboxLayout(direction = Column, wrap = Wrap) { a; b; c } }
// ```
@Composable
private fun DrawColumnWrap() {
    SlintFlexboxLayout(
        direction = FlexDirection.Column,
        wrap = FlexWrap.Wrap,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        crossAxisLineAlignment = FlexLineAlignment.Start,
        spacingHorizontal = 10f,
        spacingVertical = 8f,
    ) {
        Cell(source = SlintRectangle(width = 60f, height = 40f)) { Fill("a") }
        Cell(source = SlintRectangle(width = 60f, height = 40f)) { Fill("b", Color.Green) }
        Cell(source = SlintRectangle(width = 60f, height = 40f)) { Fill("c", Color.Blue) }
    }
}

// What: `DrawHidden` draws the row whose middle cell is invisible.
// Why: the hidden cell keeps its place and gap while its content is not composed.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawHidden() { SlintFlexboxLayout { red; Cell(visible = false) { ghost }; blue } }
// ```
@Composable
private fun DrawHidden() {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.NoWrap,
        spacing = 10f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
    ) {
        Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("red") }
        Cell(source = SlintRectangle(width = 20f, height = 20f), visible = false) { Fill("ghost", Color.Yellow) }
        Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("blue", Color.Blue) }
    }
}

// What: `DrawIfPresent` draws the row with the conditional middle cell present.
// Why: a present if cell keeps its place and gap.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawIfPresent() { SlintFlexboxLayout { first; middle; last } }
// ```
@Composable
private fun DrawIfPresent() {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.NoWrap,
        spacing = 10f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
    ) {
        Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("first") }
        Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("middle", Color.Yellow) }
        Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("last", Color.Blue) }
    }
}

// What: `DrawIfAbsent` draws the row with the conditional middle cell absent.
// Why: an absent if cell consumes neither place nor gap.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawIfAbsent() { SlintFlexboxLayout { first; last } }
// ```
@Composable
private fun DrawIfAbsent() {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.NoWrap,
        spacing = 10f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
    ) {
        Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("first") }
        Cell(source = SlintRectangle(width = 20f, height = 20f)) { Fill("last", Color.Blue) }
    }
}

// What: `DrawLayoutOrder` draws the three cells whose visual order values are 2, 0, 1.
// Why: visual placement follows layout-order while semantics stay in declaration order.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawLayoutOrder() { SlintFlexboxLayout { one(order2); two(order0); three(order1) } }
// ```
@Composable
private fun DrawLayoutOrder() {
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.NoWrap,
        spacing = 0f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
    ) {
        Cell(source = SlintRectangle(width = 20f, height = 20f), layoutOrder = 2) { Fill("one") }
        Cell(source = SlintRectangle(width = 20f, height = 20f), layoutOrder = 0) { Fill("two", Color.Green) }
        Cell(source = SlintRectangle(width = 20f, height = 20f), layoutOrder = 1) { Fill("three", Color.Blue) }
    }
}

// What: `DrawTextWrap` draws the wrapped text and badge in the wrapping flexbox at 100 percent text.
// Why: the text height at the solved width pushes the badge to the second line.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawTextWrap(metrics) { SlintFlexboxLayout { label; badge } }
// ```
@Composable
private fun DrawTextWrap(metrics: SlintTextMetrics) {
    val labelText = "Harbour lights across the bay"
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        paddingLeft = 8f,
        paddingRight = 8f,
        paddingTop = 8f,
        paddingBottom = 8f,
        spacingHorizontal = 10f,
        spacingVertical = 6f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Center,
    ) {
        Cell(source = SlintText(metrics, labelText, 16f, wrap = true), maxWidth = 100f) {
            TextFill("label", labelText, 16f, wrap = true)
        }
        Cell(source = SlintRectangle(width = 60f, height = 24f)) { Fill("badge") }
    }
}

// What: `DrawText200` draws the 200 percent text and badge in the wrapping flexbox.
// Why: the larger wrapped line height moves the badge and the line stretch places both cells.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawText200(metrics) { SlintFlexboxLayout { label; badge } }
// ```
@Composable
private fun DrawText200(metrics: SlintTextMetrics) {
    val labelText = "Larger words need a wider shelf"
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        paddingLeft = 8f,
        paddingRight = 8f,
        paddingTop = 8f,
        paddingBottom = 8f,
        spacingHorizontal = 8f,
        spacingVertical = 6f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Center,
    ) {
        Cell(source = SlintText(metrics, labelText, 20f, wrap = true), maxWidth = 120f) {
            TextFill("label", labelText, 20f, wrap = true)
        }
        Cell(source = SlintRectangle(width = 60f, height = 24f)) { Fill("badge") }
    }
}

// What: `DrawInBox` draws a flexbox in a vertical box, a box in a flexbox and a flexbox in a horizontal box.
// Why: a flexbox's pure info functions must agree with the boxes around it.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawInBox(metrics) { SlintVerticalLayout { topFlex; bottomRow } }
// ```
@Composable
private fun DrawInBox(metrics: SlintTextMetrics) {
    val innerColumnBox = SlintBox(
        horizontal = false,
        paddingLeft = 4f,
        paddingRight = 4f,
        paddingTop = 4f,
        paddingBottom = 4f,
        spacing = 2f,
        alignment = BoxAlignment.Start,
        cells = {
            listOf(
                SlintBoxCell(source = SlintRectangle(width = 30f, height = 10f)),
                SlintBoxCell(source = SlintRectangle(width = 40f, height = 15f)),
            )
        },
    )
    val innerFlex = SlintFlexbox(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        spacing = 6f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        cells = {
            listOf(
                SlintBoxCell(source = SlintRectangle(width = 50f, height = 20f)),
                SlintBoxCell(source = SlintRectangle(width = 50f, height = 20f)),
                SlintBoxCell(source = SlintRectangle(width = 50f, height = 20f)),
            )
        },
    )
    SlintVerticalLayout(
        paddingLeft = 10f,
        paddingRight = 10f,
        paddingTop = 10f,
        paddingBottom = 10f,
        spacing = 8f,
        alignment = BoxAlignment.Start,
    ) {
        Cell(source = SlintRectangle(widthPercent = 100f)) {
            SlintFlexboxLayout(
                direction = FlexDirection.Row,
                wrap = FlexWrap.Wrap,
                spacingHorizontal = 6f,
                spacingVertical = 6f,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("topFlex"),
            ) {
                Cell(source = SlintRectangle(width = 70f, height = 20f)) { Fill("a") }
                Cell(source = innerColumnBox, width = 70f) {
                    SlintVerticalLayout(
                        paddingLeft = 4f,
                        paddingRight = 4f,
                        paddingTop = 4f,
                        paddingBottom = 4f,
                        spacing = 2f,
                        alignment = BoxAlignment.Start,
                        modifier = Modifier.testTag("innerColumn"),
                    ) {
                        Cell(source = SlintRectangle(width = 30f, height = 10f)) { Fill("e", Color.Green) }
                        Cell(source = SlintRectangle(width = 40f, height = 15f)) { Fill("f", Color.Blue) }
                    }
                }
                Cell(source = SlintRectangle(width = 70f, height = 20f)) { Fill("c", Color.Cyan) }
            }
        }
        Cell(source = SlintRectangle(widthPercent = 100f, height = 70f)) {
            SlintHorizontalLayout(
                spacing = 8f,
                alignment = BoxAlignment.Start,
                crossAxisAlignment = CrossAxisAlignment.Start,
                modifier = Modifier.testTag("bottomRow"),
            ) {
                Cell(source = SlintRectangle(width = 40f, height = 20f)) { Fill("d") }
                Cell(source = innerFlex, horizontalStretch = 1f) {
                    SlintFlexboxLayout(
                        direction = FlexDirection.Row,
                        wrap = FlexWrap.Wrap,
                        spacing = 6f,
                        alignment = BoxAlignment.Start,
                        crossAxisAlignment = CrossAxisAlignment.Start,
                        modifier = Modifier.testTag("innerFlex"),
                    ) {
                        Cell(source = SlintRectangle(width = 50f, height = 20f)) { Fill("x", Color.Green) }
                        Cell(source = SlintRectangle(width = 50f, height = 20f)) { Fill("y", Color.Blue) }
                        Cell(source = SlintRectangle(width = 50f, height = 20f)) { Fill("z", Color.Cyan) }
                    }
                }
            }
        }
    }
}

// What: `DrawChips` draws the hundred chips in the wrapping flexbox.
// Why: a long wrapping row must keep every chip at Slint's place and size.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function DrawChips() { SlintFlexboxLayout { for (i in 0..99) Cell(chip) } }
// ```
@Composable
private fun DrawChips() {
    val widths = listOf(40f, 52f, 64f, 36f, 48f)
    SlintFlexboxLayout(
        direction = FlexDirection.Row,
        wrap = FlexWrap.Wrap,
        paddingLeft = 8f,
        paddingRight = 8f,
        paddingTop = 8f,
        paddingBottom = 8f,
        spacingHorizontal = 6f,
        spacingVertical = 6f,
        alignment = BoxAlignment.Start,
        crossAxisAlignment = CrossAxisAlignment.Start,
        crossAxisLineAlignment = FlexLineAlignment.Start,
    ) {
        for (index in 0 until 100) {
            Cell(source = SlintRectangle(width = widths[index % widths.size], height = 24f)) {
                Fill("chip$index", Color(0xFF336699))
            }
        }
    }
}
