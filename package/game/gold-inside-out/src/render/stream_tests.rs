//! What:
//!     The unit tests for the terrain map upload ring,
//!     in the sidecar file `stream_tests.rs`.
//! Why:
//!     They check that overlapping pieces pack together,
//!     that the ring shows exactly what the terrain would have packed at once,
//!     and that its shadow textures cover the ring within their size budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `together`,
///     `feed`,
///     `shade_from`,
///     `shade_at`,
///     `Terrain`,
///     `View` and the map constants from `stream.rs`.
/// Why:
///     The tests call the packing helpers and run one `App` update loop against the terrain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as stream from './stream.ts';
/// ```
use super::*;

/// What:
///     `blocks_that_overlap_are_packed_once` gives `together` duplicate overlapping block keys
///     and checks that only one merged block per overlap group remains.
/// Why:
///     The ring uploads only changed pieces,
///     so duplicates would waste card memory and work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('blocks that overlap are packed once', () => { });
/// ```
#[test]
fn blocks_that_overlap_are_packed_once() {
    let a = [100, 200, 0, 64];
    assert_eq!(together(vec![a, a, [120, 140, 10, 20]]), [a]);
    assert_eq!(together(vec![a, [900, 1000, 0, 64]]).len(), 2);
    assert_eq!(together(vec![[100, 200, 0, 64], [110, 210, 0, 64]]), [[100, 210, 0, 64]]);
}

/// What:
///     `the_ring_holds_what_is_in_view` flies a test app along the valley and back,
///     blasts terrain at intervals and checks each finished strip on the card
///     matches the terrain's own packed normal map.
/// Why:
///     The streaming ring must show exactly what packing the whole map at once would,
///     with no stale or missing strip after movement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the ring holds what is in view', () => { });
/// ```
#[test]
fn the_ring_holds_what_is_in_view() {
    let level = crate::world::level::Level::stage_one();
    let mut app = App::new();
    let mut images = Assets::<Image>::default();
    let tex = make_textures(&mut images);
    app.insert_resource(Terrain::grow(&level)).insert_resource(tex.clone()).init_resource::<View>().init_resource::<Ring>().init_resource::<Uploads>().add_systems(Update, feed);
    // The normal map holds something of everything: heights, slopes and open sky.
    let mut card = vec![0u8; MAP_W * RING * 4];
    let mut worst = std::time::Duration::ZERO;
    for i in 0..900 {
        let y = if i < 500 { i as f32 * 1.3 } else { (1000 - i) as f32 * 1.3 };
        app.world_mut().resource_mut::<View>().pos.y = y;
        if i % 20 == 7 {
            // In view, at the edge of it, and in the strip that comes next.
            app.world_mut().resource_mut::<Terrain>().blast(Vec2::new((i % 90) as f32 - 45.0, y + [60.0, 473.0, 482.0][i % 3]), 5.0, 2.0, 9.0);
        }
        // The open sky follows a little later: wait for it before looking.
        for k in 0..if i % 60 == 59 { 60 } else { 1 } {
            let t = std::time::Instant::now();
            app.update();
            if i > 0 && k == 0 {
                worst = worst.max(t.elapsed());
            }
            for (id, p) in std::mem::take(&mut app.world_mut().resource_mut::<Uploads>().0) {
                if id == tex.normal.id() && p.mip == 0 {
                    for r in 0..p.h as usize {
                        let w = p.w as usize * 4;
                        card[((p.y as usize + r) * MAP_W + p.x as usize) * 4..][..w].copy_from_slice(&p.data[r * w..][..w]);
                    }
                }
            }
        }
        if i % 60 == 59 {
            let land = app.world().resource::<Terrain>();
            let (lo, hi) = (((y + 14.0) * 4.0) as usize / STRIP, ((y + 474.0) * 4.0) as usize / STRIP);
            for s in lo..=hi {
                let mut out = Vec::new();
                land.pack(0, MAP_W, s * STRIP, (s + 1) * STRIP, &mut out);
                let p = out.iter().find(|p| return p.tex == Tex::Normal && p.mip == 0).unwrap();
                assert!(card[p.y as usize * MAP_W * 4..][..p.data.len()] == p.data[..], "frame {i}, strip {s} of {lo} to {hi}");
            }
        }
    }
    println!("longest {worst:?}");
}

/// What:
///     `shadows_fill_the_ring_and_are_quick_enough` builds the terrain and calls `shade_at` at three positions,
///     printing both timings and checking each mip covers the ring once.
/// Why:
///     The shadow map must fill every pixel of each level exactly once
///     and stay fast enough to recompute during play.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('shadows fill the ring and are quick enough', () => { });
/// ```
#[test]
fn shadows_fill_the_ring_and_are_quick_enough() {
    let level = crate::world::level::Level::stage_one();
    let land = Terrain::grow(&level);
    for y in [120.0, 1333.0, 2500.0] {
        let from = shade_from(y);
        let t0 = std::time::Instant::now();
        let h = land.half_heights(from - BEFORE as i64, SHADE_ROWS + BEFORE);
        let t1 = std::time::Instant::now();
        let list = shade_at(480, &h, from);
        println!("heights {:?}, shadows {:?}", t1 - t0, t1.elapsed());
        // Every size covers the whole ring once.
        for mip in 0..MAP_MIPS {
            let area: usize = list.iter().filter(|p| return p.mip as usize == mip).map(|p| return (p.w * p.h) as usize).sum();
            assert_eq!(area, (MAP_W / 2 >> mip) * (RING / 2 >> mip));
            assert!(list.iter().filter(|p| return p.mip as usize == mip).all(|p| return (p.y + p.h) as usize <= RING / 2 >> mip && p.data.len() == (p.w * p.h * 2) as usize));
        }
    }
}
