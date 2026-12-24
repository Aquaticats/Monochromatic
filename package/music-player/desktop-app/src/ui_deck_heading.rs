//! Adapt the platform-independent heading to Slint's shared Parley context.
//! Font size and coordinates cross the Slint boundary in physical pixels.

/// Shaping through the window's own font context cannot fail here,
/// so the trait's error type is uninhabited.
use std::convert::Infallible;

/// Run the layout against the window's existing Parley font context,
/// so measured ink comes from the same font Slint draws with.
use i_slint_core::context::with_existing_context;
/// Slint's shared Parley contexts and style types,
/// used so the heading measures through the UI's own text engine.
use i_slint_core::textlayout::sharedparley::{
    FontContext,
    parley,
};
/// Shared two-column heading solver and metrics types used by both the desktop and Android players.
use paired_text::{
    Face,
    Ink,
    Line,
    Metrics,
    Space,
};
/// Slint's reference-counted string type passed by the binding without borrowing the window's storage.
use slint::SharedString;
/// Glyph rasterizer that matches Slint's FemtoVG masks,
/// so ink bounds follow painted strokes instead of advance boxes.
use swash::{
    FontRef,
    scale::{
        Render,
        ScaleContext,
        Source,
        StrikeWith,
        image::Content,
    },
    zeno::{
        Format,
        Vector,
    },
};

/// Slint context clone and text shaping helper this adapter shares with the deck labels.
use super::{
    existing_context_clone,
    layout_text,
};
/// Slint-facing heading types this adapter fills for the window binding.
use crate::{
    HeadingColors,
    HeadingColumn,
    HeadingLine,
    HeadingPlan,
};

/// FemtoVG 0.28.0 src/text.rs draw commands quantize the x fraction in tenths of a pixel,
/// so edge glyphs are rasterized at the same step.
const FEMTOVG_STEPS: f32 = 10.0;

/// Opacity at which a stroke crosses mid-gray in the current palette.
/// If the colors share a side of mid-gray,
/// measure half coverage instead.
fn coverage(
    ink: slint::Color,
    paper: slint::Color,
) -> u8 {
    let mut minimum = 0.0_f32;
    for (front, back) in [
        (ink.red(), paper.red()),
        (ink.green(), paper.green()),
        (ink.blue(), paper.blue()),
    ] {
        let target = f32::from(u8::MAX) / 2.0;
        let opacity = (target - f32::from(back)) / (f32::from(front) - f32::from(back));
        if !(0.0..=1.0).contains(&opacity) {
            return u8::MAX.div_ceil(2);
        }
        minimum = minimum.max(opacity);
    }
    return (minimum * f32::from(u8::MAX)).ceil() as u8;
}

/// Slint font context wrapped as the shared solver's Metrics implementation.
/// The solver asks only for ink and advances,
/// while this adapter answers with Parley shaping and FemtoVG rasterized masks.
struct FontMetrics<'a> {
    /// Borrowed Slint font context that owns the loaded typefaces and layout cache.
    fonts: &'a mut FontContext,
    /// Reused scaler cache for rasterizing edge glyphs without rebuilding it per call.
    scale: ScaleContext,
    /// Alpha threshold that marks the primary title's stroke as visible in the current palette.
    primary: u8,
    /// Alpha threshold that marks the folder name's and slash's stroke as visible in the current palette.
    secondary: u8,
    /// Reused Parley layout context so shaping one heading does not allocate a new engine.
    ctx: parley::LayoutContext<()>,
    /// Display size in physical pixels applied to every shaped run.
    size: f32,
    /// Font family the window uses for heading text,
    /// borrowed from the binding call.
    family: &'a str,
}

/// Shape heading runs through Slint's Parley context with the weight each face uses.
impl FontMetrics<'_> {
    /// Shape one face at its style weight and requested tracking using the window's font context.
    /// The solver works in font-independent metrics,
    /// so style selection happens at this boundary.
    fn shape(
        &mut self,
        face: Face,
        text: &str,
        spacing: f32,
    ) -> parley::Layout<()> {
        let weight = match face {
            Face::First => parley::style::FontWeight::MEDIUM,
            Face::Separator => parley::style::FontWeight::NORMAL,
            Face::Second => parley::style::FontWeight::BOLD,
        };
        return layout_text(
            &mut self.fonts.inner,
            &mut self.ctx,
            text,
            self.size,
            self.family,
            weight,
            spacing,
        );
    }
}

/// Give the shared solver Slint's real glyph ink and UTF-16 advances.
impl Metrics for FontMetrics<'_> {
    /// Infallible because Parley shaping through the existing font context cannot report failure here.
    type Error = Infallible;

    /// Measure visible stroke bounds by rasterizing only the edge glyphs at FemtoVG's subpixel grid.
    /// Advance boxes include side bearings and ignore hinting,
    /// which would leave uneven gaps beside the slash.
    fn ink(
        &mut self,
        face: Face,
        text: &str,
        tracking: f32,
    ) -> Result<Ink, Infallible> {
        let layout = self.shape(face, text, tracking);
        let mut left = i32::MAX;
        let mut right = i32::MIN;
        let alpha = if face == Face::Second {
            self.primary
        } else {
            self.secondary
        };
        // Measure edge glyphs with Slint's FemtoVG rasterizer. Quantization
        // and hinting matter on curved strokes that cross a pixel boundary.
        let sources = [
            Source::ColorOutline(0),
            Source::ColorBitmap(StrikeWith::BestFit),
            Source::Outline,
        ];
        let mut raster = Render::new(&sources);
        raster.format(Format::Alpha);
        for line in layout.lines() {
            for item in line.items() {
                let parley::PositionedLayoutItem::GlyphRun(glyphs) = item else {
                    continue;
                };
                let run = glyphs.run();
                let data = run.font();
                let Some(font) = FontRef::from_index(data.data.as_ref(), data.index as usize)
                else {
                    continue;
                };
                let mut coords = Vec::with_capacity(run.normalized_coords().len());
                for value in run.normalized_coords() {
                    coords.push(value.to_bits());
                }
                let mut scaler = self
                    .scale
                    .builder_with_id(font, [data.data.id(), u64::from(data.index)])
                    .size(run.font_size())
                    .hint(true)
                    .normalized_coords(&coords)
                    .build();
                for glyph in glyphs.positioned_glyphs() {
                    // Do not rasterize the interior of long names. Allow one
                    // em beyond either origin for accents and negative bearings.
                    if glyph.x > run.font_size()
                        && glyph.x + glyph.advance + run.font_size() < layout.full_width()
                    {
                        continue;
                    }
                    let subpixel = (glyph.x.fract() * FEMTOVG_STEPS).round() / FEMTOVG_STEPS;
                    let Some(mask) = raster
                        .offset(Vector::new(subpixel, 0.0))
                        .render(&mut scaler, glyph.id as u16)
                    else {
                        continue;
                    };
                    let start = glyph.x.trunc() as i32 + mask.placement.left;
                    let width = mask.placement.width as usize;
                    if width == 0 {
                        continue;
                    }
                    let bytes = if mask.content == Content::Mask { 1 } else { 4 };
                    let pixel_byte = bytes - 1;
                    for row in mask.data.chunks_exact(width * bytes) {
                        for (index, part) in row.chunks_exact(bytes).enumerate() {
                            if part[pixel_byte] >= alpha {
                                left = left.min(start + index as i32);
                                break;
                            }
                        }
                        for (index, part) in row.chunks_exact(bytes).enumerate().rev() {
                            if part[pixel_byte] >= alpha {
                                right = right.max(start + index as i32 + 1);
                                break;
                            }
                        }
                    }
                }
            }
        }
        if left > right {
            return Ok(Ink {
                left: 0,
                right: layout.full_width().round() as i32,
            });
        }
        return Ok(Ink {
            left,
            right,
        });
    }

    /// Return one advance per UTF-16 unit in logical order,
    /// attributing each cluster's width to its first unit.
    /// The break finder indexes host text in UTF-16 while Rust strings use bytes,
    /// so it needs this table.
    fn advances(
        &mut self,
        face: Face,
        text: &str,
    ) -> Result<Vec<f32>, Infallible> {
        let layout = self.shape(face, text, 0.0);
        // Runs may be in visual order. Index the logical UTF-16 positions once.
        let mut starts = vec![0; text.len()];
        let mut units = 0;
        for (byte, character) in text.char_indices() {
            starts[byte] = units;
            units += character.len_utf16();
        }
        let mut result = vec![0.0; units];
        for line in layout.lines() {
            for run in line.runs() {
                for cluster in run.clusters() {
                    if let Some(&start) = starts.get(cluster.text_range().start) {
                        result[start] += cluster.advance();
                    }
                }
            }
        }
        return Ok(result);
    }
}

/// Convert one solved line into the Slint-facing line struct passed to the window.
/// The binding can only read flat Slint values,
/// not the solver's borrowed types.
fn line_view(line: &Line) -> HeadingLine {
    return HeadingLine {
        text: line.text.as_str().into(),
        origin: line.x as f32,
        spacing: line.tracking,
    };
}

/// Summarize one column's lines for the window,
/// keeping the first line,
/// the second and the widest ink.
/// Slint draws at most two lines per column,
/// so the plan keeps the measured width and both line views.
fn column(lines: &[Line]) -> HeadingColumn {
    let Some(first) = lines.first() else {
        return HeadingColumn::default();
    };
    let mut width = 0;
    for item in lines {
        width = width.max(item.ink.width());
    }
    return HeadingColumn {
        edge: (first.x + first.ink.left) as f32,
        ink_width: width as f32,
        first: line_view(first),
        last: lines.get(1).map(line_view).unwrap_or_default(),
    };
}

/// Called from a pure Slint binding.
/// Progress ticks do not invalidate it.
pub(super) fn heading(
    folder: SharedString,
    title: SharedString,
    width: f32,
    size: f32,
    gap: f32,
    family: SharedString,
    colors: HeadingColors,
) -> HeadingPlan {
    let Ok(context) = with_existing_context(existing_context_clone) else {
        return HeadingPlan::default();
    };
    let mut fonts = context.font_context().borrow_mut();
    let mut metrics = FontMetrics {
        scale: ScaleContext::new(),
        primary: coverage(colors.primary, colors.paper),
        secondary: coverage(colors.secondary, colors.paper),
        fonts: &mut fonts,
        ctx: parley::LayoutContext::new(),
        size,
        family: family.as_str(),
    };
    let space = Space {
        width: width.round() as i32,
        gap: gap.round() as i32,
        em: size,
    };
    let Ok(pair) = paired_text::layout(&mut metrics, space, folder.as_str(), title.as_str());
    return HeadingPlan {
        ready: true,
        folder: column(&pair.first),
        title: column(&pair.second),
        separator: pair.separator.as_ref().map(line_view).unwrap_or_default(),
    };
}
