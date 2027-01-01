//! Tests for the PNG settings shared by single screenshots and recordings.

use std::path::PathBuf;

use anyhow::Result;

use super::{
    Format,
    write_flipped,
};

/// A disposable PNG path inside the test scratch root.
fn screenshot_path(name: &str) -> PathBuf {
    return crate::test_scratch::scratch_root()
        .join(format!("encoder-{name}-{}.png", std::process::id()));
}

/// A mostly white screenshot encodes far smaller than the old fast settings.
#[test]
fn a_mostly_white_screenshot_compresses_far_below_its_raw_size() -> Result<()> {
    let width: u32 = 1100;
    let height: u32 = 700;
    let mut pixels = vec![0xFFu8; width as usize * height as usize * 4];
    /*
     * A dark rectangle stands for text on the white page.
     * It covers a small fraction of the page, so the image stays mostly white.
     */
    let left = width / 4;
    let top = height / 4;
    let right = width / 2;
    let bottom = top + height / 20;
    for y in top..bottom {
        for x in left..right {
            let offset = ((y * width + x) * 4) as usize;
            pixels[offset] = 0x20;
            pixels[offset + 1] = 0x20;
            pixels[offset + 2] = 0x20;
        }
    }

    let path = screenshot_path("mostly-white");
    let _ = std::fs::remove_file(&path);
    write_flipped(&pixels, width, height, &path, Format::Png)?;
    let written = std::fs::metadata(&path)?.len();
    let opened = image::open(&path)?;
    if opened.width() != width || opened.height() != height {
        anyhow::bail!(
            "screenshot PNG is {}x{}, expected {width}x{height}",
            opened.width(),
            opened.height()
        );
    }
    let _ = std::fs::remove_file(&path);
    let raw = pixels.len() as u64;
    if written * 20 >= raw {
        anyhow::bail!(
            "mostly white {width}x{height} screenshot is {written} bytes, not far below its {raw} raw bytes"
        );
    }
    return Ok(());
}
