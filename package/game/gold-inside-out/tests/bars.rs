//! The picture keeps its shape in every window.
//! This runs the game itself,
//! so it needs a screen and a graphics
//! card (one that is only worked out by the processor will do):
//! `pants --no-pantsd run //package/game/gold-inside-out:test.graphics`.
use bevy::prelude::*;
use gold_inside_out::render::between_bars;
use gold_inside_out::tuning as t;

#[test]
fn the_picture_stays_between_its_widest_and_its_tallest_shape() {
    for (w, h) in [(3840, 2160), (2160, 3840), (1920, 1200), (5120, 1440), (3440, 1440), (1080, 1920), (1000, 1000), (16, 4000)] {
        let (corner, size) = between_bars(UVec2::new(w, h));
        let shape = size.x as f32 / size.y as f32;
        assert!(shape > t::TALLEST * 0.98 && shape < t::WIDEST * 1.02 || w < 100, "{w}x{h}: {shape}");
        // In the middle, and as big as fits.
        assert!((corner * 2 + size).abs_diff_eq(UVec2::new(w, h), 1), "{w}x{h}");
        assert!(size.x == w || size.y == h, "{w}x{h}");
    }
    assert_eq!(between_bars(UVec2::new(2160, 3840)), (UVec2::new(0, 1245), UVec2::new(2160, 1350)));
    assert_eq!(between_bars(UVec2::new(3840, 2160)), (UVec2::ZERO, UVec2::new(3840, 2160)));
}

trait Near {
    fn abs_diff_eq(self, o: Self, by: u32) -> bool;
}
impl Near for UVec2 {
    fn abs_diff_eq(self, o: Self, by: u32) -> bool {
        return self.x.abs_diff(o.x) <= by && self.y.abs_diff(o.y) <= by
    }
}

/// One moment of the title's flight,
/// in a window of this size.
fn shot(w: u32, h: u32) -> Result<image::RgbImage, Box<dyn std::error::Error>> {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bars-{}-{w}x{h}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_gold-inside-out")).args(["--size", &format!("{w}x{h}"), "--scale", "1", "--all", "--film", dir.to_str().unwrap(), "160", "160", "1"]).output()?;
    let file = std::fs::read_dir(&dir)?.flatten().map(|f| return f.path()).find(|p| return p.extension().is_some_and(|e| return e == "png")).unwrap_or_else(|| panic!("no picture: {}", String::from_utf8_lossy(&out.stderr)));
    let img = image::open(file)?.to_rgb8();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(img.dimensions(), (w, h));
    // By then the card has its programs. Before that everything is black, and any two pictures are the same.
    let light = img.pixels().map(|p| return p.0.iter().map(|c| return *c as f32).sum::<f32>() / 3.0).sum::<f32>() / (w * h) as f32;
    assert!(light > 12.0, "{w}x{h} is black");
    return Ok(img)
}

#[test]
#[ignore = "needs a screen and a graphics card"]
fn bars_are_black_and_the_picture_between_them_is_the_same_as_without() -> Result<(), Box<dyn std::error::Error>> {
    // Upright, and very wide.
    for (w, h) in [(360, 640), (800, 240)] {
        let (corner, size) = between_bars(UVec2::new(w, h));
        let (with, without) = (shot(w, h)?, shot(size.x, size.y)?);
        let (mut off, mut far) = (0.0, 0);
        for (x, y, p) in with.enumerate_pixels() {
            let inside = x >= corner.x && y >= corner.y && x < corner.x + size.x && y < corner.y + size.y;
            if !inside {
                assert_eq!(p.0, [0; 3], "{w}x{h}: the bar at {x},{y}");
                continue;
            }
            let q = without.get_pixel(x - corner.x, y - corner.y);
            let d = (0..3).map(|k| return p.0[k].abs_diff(q.0[k])).max().unwrap();
            off += d as f32;
            far += (d > 24) as u32;
        }
        let n = (size.x * size.y) as f32;
        println!("{w}x{h}: {:.2} steps of brightness apart on average, {:.3}% of the pixels more than 24", off / n, far as f32 / n * 100.0);
        assert!(off / n < 2.0 && far as f32 / n < 0.01, "{w}x{h}");
    }
    return Ok(())
}
