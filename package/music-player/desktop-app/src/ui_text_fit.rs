//! Walks the visible texts of a drawn window and refuses one that is cut at its top or bottom,
//! or overlaps another text.
//!
//! What:
//! `assert_texts_fit` reads every drawn `Text` element of the window,
//! keeps the ones fully inside the window,
//! refuses any two whose boxes overlap,
//! and reads the software-rendered frame to refuse a text whose ink runs to the first or last
//! row of its box,
//! which is how a clipped glyph line shows.
//! Why:
//! a fixed-height text box at a large system text scale cuts the glyphs without changing the
//! element's own geometry,
//! so only the drawn picture and the boxes together tell a whole text from a cut one.

/// Imports the element handle that reads positions and sizes from the window tree.
use i_slint_backend_testing::ElementHandle;
/// Imports the frame type of the software-rendered picture.
use crate::ui_render_support::{
    Frame,
    Rendered,
};

/// What:
///  samples the surface at the box's top-left corner.
/// Why:
/// a glyph line leaves that corner as surface,
///  while pixels above a card's header lie on the dimmed
/// backdrop behind it rather than on the card itself.
fn background_inside(
    frame: &Frame,
    item: &TextBox,
) -> [u8; 3] {
    let column = item.x.max(0.0) as usize;
    let row = item.y.max(0.0) as usize;
    return frame.at(column.min(frame.width - 1), row.min(frame.height - 1));
}

/// What:
/// `TextBox` is one visible text's box and the element that owns it.
/// Why:
/// the checks report the offending box's place and size.
struct TextBox {
    /// Left edge in logical pixels.
    x: f32,
    /// Top edge in logical pixels.
    y: f32,
    /// Width in logical pixels.
    width: f32,
    /// Height in logical pixels.
    height: f32,
    /// Element id when debug info names it,
    /// else its type name.
    name: String,
    /// Accessible label when the text carries one,
    /// for the failure message.
    label: String,
}

/// What:
/// `visible_text_boxes` lists every laid-out text inside the window.
/// Why:
/// hidden probes and clipped-off list items have no size or lie outside the window and must not
/// count as visible texts.
fn visible_text_boxes(
    rendered: &Rendered,
    width: f32,
    height: f32,
    within: Option<&str>,
) -> Vec<TextBox> {
    let mut boxes: Vec<TextBox> = Vec::new();
    let elements: Vec<ElementHandle> = match within {
        Some(type_name) => {
            let root = ElementHandle::find_by_element_type_name(&rendered.app, type_name)
                .next()
                .unwrap_or_else(|| panic!("the page {type_name} is mounted"));
            root.query_descendants().match_inherits("Text").find_all()
        }
        None => ElementHandle::find_by_element_type_name(&rendered.app, "Text").collect(),
    };
    for element in elements {
        let position = element.absolute_position();
        let size = element.size();
        if size.width <= 0.0 || size.height <= 0.0 {
            continue;
        }
        if element.computed_opacity() <= 0.05 {
            continue;
        }
        let right = position.x + size.width;
        let bottom = position.y + size.height;
        if position.x < -0.5 || position.y < -0.5 || right > width + 0.5 || bottom > height + 0.5 {
            continue;
        }
        let name = element
            .id()
            .map(|id| return id.to_string())
            .unwrap_or_else(|| element.type_name().map(|name| return name.to_string()).unwrap_or_default());
        let label = element.accessible_label().map(|label| return label.to_string()).unwrap_or_default();
        boxes.push(TextBox {
            x: position.x,
            y: position.y,
            width: size.width,
            height: size.height,
            name,
            label,
        });
    }
    return boxes;
}

/// What:
/// `overlap` gives the width and height two boxes share.
/// Why:
/// a negative axis means the boxes are apart on that axis,
/// so a pair with both positive overlaps.
fn overlap(
    a: &TextBox,
    b: &TextBox,
) -> (f32, f32) {
    let shared_width = (a.x + a.width).min(b.x + b.width) - a.x.max(b.x);
    let shared_height = (a.y + a.height).min(b.y + b.height) - a.y.max(b.y);
    return (shared_width, shared_height);
}

/// What:
/// `differ` tells whether two pixels differ enough to count as ink against background.
/// Why:
/// anti-aliasing stays within a few counts;
/// a glyph stroke is far from the surface colour.
fn differ(
    pixel: [u8; 3],
    background: [u8; 3],
) -> bool {
    return pixel
        .iter()
        .zip(background.iter())
        .any(|(a, b)| return a.abs_diff(*b) > 40);
}

/// What:
/// `background_near` samples the surface just above the box,
/// or just below when the box touches
/// the top edge of the window.
/// Why:
/// a text box itself holds ink,
/// so the surrounding pixel gives the surface its glyphs sit on.
fn background_near(
    frame: &Frame,
    item: &TextBox,
) -> [u8; 3] {
    let column = item.x.max(0.0) as usize;
    let above = (item.y as isize) - 1;
    if above >= 0 {
        return frame.at(column.min(frame.width - 1), above as usize);
    }
    let below = (item.y + item.height) as usize;
    if below < frame.height {
        return frame.at(column.min(frame.width - 1), below);
    }
    return frame.at(column.min(frame.width - 1), item.y as usize);
}

/// What:
/// `edge_ink_fraction` gives the share of a row inside a box whose pixels differ from the surface.
/// Why:
/// a glyph line cut by a box border runs ink across its first or last row,
/// while a whole line leaves that row empty or nearly empty.
fn edge_ink_fraction(
    frame: &Frame,
    item: &TextBox,
    background: [u8; 3],
    row: usize,
) -> f32 {
    let left = item.x.max(0.0) as usize;
    let right = ((item.x + item.width).min(frame.width as f32)) as usize;
    if right <= left || row >= frame.height {
        return 0.0;
    }
    let mut inked: usize = 0;
    for column in left..right {
        if differ(frame.at(column, row), background) {
            inked += 1;
        }
    }
    return inked as f32 / (right - left) as f32;
}

/// What:
/// `save_picture` writes a frame as a binary P6 PPM picture in the named folder when the
/// `TEXT_FIT_PICTURES_DIR` variable is set.
/// Why:
/// a reader looks at the 200 percent pages,
/// and the picture has to come from the drawn window
/// the same run checked.
pub(crate) fn save_picture(
    frame: &Frame,
    name: &str,
) {
    let Some(folder) = std::env::var_os("TEXT_FIT_PICTURES_DIR") else {
        return;
    };
    let path = std::path::PathBuf::from(folder).join(format!("{name}.ppm"));
    let mut bytes: Vec<u8> = format!("P6\n{} {}\n255\n", frame.width, frame.height).into_bytes();
    for pixel in &frame.pixels {
        bytes.push(pixel.r);
        bytes.push(pixel.g);
        bytes.push(pixel.b);
    }
    std::fs::write(&path, bytes).expect("the picture writes");
}

/// What:
/// `assert_texts_fit` refuses any visible text that overlaps another or whose ink reaches the
/// first or last row of its own box.
/// Why:
/// at 130 and 200 percent a fixed box cuts its line or lets one line run into the next,
/// and the failure names both boxes so the markup that holds them can be found.
pub(crate) fn assert_texts_fit(
    rendered: &Rendered,
    width: f32,
    height: f32,
    context: &str,
    within: Option<&str>,
) {
    let frame = rendered.frame();
    let boxes = visible_text_boxes(rendered, width, height, within);
    assert!(
        !boxes.is_empty(),
        "no visible text was found ({context})"
    );
    let mut faults: Vec<String> = Vec::new();
    for (index, a) in boxes.iter().enumerate() {
        for b in boxes.iter().skip(index + 1) {
            let (shared_width, shared_height) = overlap(a, b);
            if shared_width > 1.0 && shared_height > 1.0 {
                faults.push(format!(
                    "overlap: {}({}) at ({:.1},{:.1}) {:.1}x{:.1} with {}({}) at ({:.1},{:.1}) {:.1}x{:.1} shares {:.1}x{:.1} ({context})",
                    a.name,
                    a.label,
                    a.x,
                    a.y,
                    a.width,
                    a.height,
                    b.name,
                    b.label,
                    b.x,
                    b.y,
                    b.width,
                    b.height,
                    shared_width,
                    shared_height
                ));
            }
        }
        let background = background_inside(&frame, a);
        let top = a.y.round().max(0.0) as usize;
        let bottom = ((a.y + a.height).round() as usize).saturating_sub(1);
        let top_fraction = edge_ink_fraction(&frame, a, background, top);
        let bottom_fraction = edge_ink_fraction(&frame, a, background, bottom);
        if top_fraction > 0.2 || bottom_fraction > 0.2 {
            faults.push(format!(
                "cut: {}({}) at ({:.1},{:.1}) {:.1}x{:.1} has ink {:.0}% on its top row and {:.0}% on its bottom row ({context})",
                a.name,
                a.label,
                a.x,
                a.y,
                a.width,
                a.height,
                top_fraction * 100.0,
                bottom_fraction * 100.0
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "{} text fault(s) at {context}:\n{}",
        faults.len(),
        faults.join("\n")
    );
}
