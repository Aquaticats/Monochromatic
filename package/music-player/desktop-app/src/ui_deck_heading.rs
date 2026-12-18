//! Adapt the platform-independent heading to Slint's shared Parley context.
//! Font size and coordinates cross the Slint boundary in physical pixels.

use std::convert::Infallible;

use i_slint_core::context::with_existing_context;
use i_slint_core::textlayout::sharedparley::{FontContext, parley};
use paired_text::{Face, Ink, Line, Metrics, Space};
use skrifa::{
    FontRef, GlyphId, MetadataProvider,
    instance::{NormalizedCoord, Size},
};
use slint::SharedString;

use super::{existing_context_clone,layout_text};
use crate::{HeadingColumn,HeadingLine,HeadingPlan};

struct FontMetrics<'a> {
    fonts: &'a mut FontContext,
    ctx: parley::LayoutContext<()>,
    size: f32,
    family: &'a str,
}

impl FontMetrics<'_> {
    fn shape(&mut self, face:Face, text:&str, spacing:f32) -> parley::Layout<()> {
        let weight = match face {
            Face::First => parley::style::FontWeight::MEDIUM,
            Face::Separator => parley::style::FontWeight::NORMAL,
            Face::Second => parley::style::FontWeight::BOLD,
        };
        return layout_text(self.fonts,&mut self.ctx,text,self.size,self.family,weight,spacing);
    }
}

impl Metrics for FontMetrics<'_> {
    type Error = Infallible;

    fn ink(&mut self, face:Face, text:&str, tracking:f32) -> Result<Ink,Infallible> {
        let layout = self.shape(face,text,tracking);
        let mut left = f32::INFINITY;
        let mut right = f32::NEG_INFINITY;
        for line in layout.lines() {
            for item in line.items() {
                let parley::PositionedLayoutItem::GlyphRun(glyphs) = item else { continue };
                let run = glyphs.run();
                let data = run.font();
                let instance = FontRef::from_index(data.data.as_ref(), data.index).ok();
                let mut axes = Vec::with_capacity(run.normalized_coords().len());
                for value in run.normalized_coords() {
                    axes.push(NormalizedCoord::from_bits(value.to_bits()));
                }
                let metrics = instance.as_ref().map(|font| return font.glyph_metrics(Size::new(run.font_size()),axes.as_slice()));
                for glyph in glyphs.positioned_glyphs() {
                    if let Some(bounds) = metrics.as_ref().and_then(|table| return table.bounds(GlyphId::new(glyph.id))) {
                        if bounds.x_max > bounds.x_min {
                            left = left.min(glyph.x + bounds.x_min);
                            right = right.max(glyph.x + bounds.x_max);
                        }
                    } else {
                        // Color bitmap fonts can supply advances without vector outlines.
                        left = left.min(glyph.x);
                        right = right.max(glyph.x + glyph.advance);
                    }
                }
            }
        }
        if !left.is_finite() {
            return Ok(Ink { left:0,right:layout.full_width().round() as i32 });
        }
        return Ok(Ink {left:left.round() as i32,right:right.round() as i32});
    }

    fn advances(&mut self,face:Face,text:&str) -> Result<Vec<f32>,Infallible> {
        let layout = self.shape(face,text,0.0);
        // Runs may be in visual order. Index the logical UTF-16 positions once.
        let mut starts = vec![0; text.len()];
        let mut units = 0;
        for (byte,character) in text.char_indices() {
            starts[byte]=units;
            units += character.len_utf16();
        }
        let mut result = vec![0.0; units];
        for line in layout.lines() {
            for run in line.runs() {
                for cluster in run.clusters() {
                    if let Some(&start)=starts.get(cluster.text_range().start) {
                        result[start] += cluster.advance();
                    }
                }
            }
        }
        return Ok(result);
    }
}

fn line_view(line: &Line) -> HeadingLine {
    return HeadingLine {
        text: line.text.as_str().into(),
        origin: line.x as f32,
        spacing: line.tracking,
    };
}

fn column(lines: &[Line]) -> HeadingColumn {
    let Some(first) = lines.first() else {return HeadingColumn::default()};
    let mut width=0;
    for item in lines {width=width.max(item.ink.width());}
    return HeadingColumn{
        edge:(first.x+first.ink.left) as f32,
        ink_width:width as f32,
        first:line_view(first),
        last:lines.get(1).map(line_view).unwrap_or_default(),
    };
}

/// Called from a pure Slint binding. Progress ticks do not invalidate it.
pub(super) fn heading(
    folder:SharedString,
    title:SharedString,
    width:f32,
    size:f32,
    gap:f32,
    family:SharedString,
) -> HeadingPlan {
    let Ok(context) = with_existing_context(existing_context_clone) else {return HeadingPlan::default()};
    let mut fonts=context.font_context().borrow_mut();
    let mut metrics=FontMetrics {fonts:&mut fonts,ctx:parley::LayoutContext::new(),size,family:family.as_str()};
    let space=Space{width:width.round() as i32,gap:gap.round() as i32,em:size};
    let Ok(pair)=paired_text::layout(&mut metrics,space,folder.as_str(),title.as_str());
    #[cfg(test)]
    if title.len() > width as usize / 3 {
        eprintln!("heading {width}/{size}/{gap} = {pair:?}");
    }
    return HeadingPlan{
        ready:true,
        folder:column(&pair.first),
        title:column(&pair.second),
        separator:pair.separator.as_ref().map(line_view).unwrap_or_default(),
    };
}
