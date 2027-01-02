//! What:
//!     The unit tests for the close-up picture sheets,
//!     in the sidecar file `closeups_tests.rs`.
//! Why:
//!     They check the sheet allocator's place assignment,
//!     the picture numbering and sizes,
//!     the memory limit and hold an ignored picture-generation timing test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test file run only by the test runner.
//! ```

/// What:
///     The glob `*` brings in `Closeups`,
///     `Sheet`,
///     `Spot`,
///     `first`,
///     `which`,
///     `make` and `room_for` from `closeups.rs`.
/// Why:
///     The tests drive the allocator through random wanted values and build real pictures with `make`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as closeups from './closeups.ts';
/// ```
use super::*;

/// What:
///     `places_and_pictures_agree` runs four thousand pseudo-random rounds of `spot` and `put`
///     and checks that each picture occupies one place at most and both lists agree.
/// Why:
///     The close-up allocator reuses sheet quarters and keeps seen pictures,
///     so an inconsistent index would overwrite or drop a picture on screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('places and pictures agree', () => { });
/// ```
#[test]
fn places_and_pictures_agree() {
    let mut c = Closeups::default();
    c.layers = vec![Sheet::Whole(None); 12];
    let mut n = 7u32;
    let mut dice = |k: usize| {
        n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        return (n >> 16) as usize % k
    };
    for _ in 0..4000 {
        let picked = dice(90);
        let side = if dice(3) == 0 { SIDE } else { SIDE / 2 };
        for one in &mut c.views {
            (one.want, one.seen) = (one.want * 0.98, false);
        }
        for _ in 0..4 {
            c.views[dice(90)].seen = true;
        }
        c.views[picked].want = 0.2 + dice(100) as f32 * 0.01;
        let Some(at) = c.spot(side, c.views[picked].want) else {
            // Nothing there shows less than half as much, unless it is seen.
            let want = c.views[picked].want * 0.5;
            let less = |slot: &Option<usize>| return slot.is_none_or(|taken| return !c.views[taken].seen && c.views[taken].want < want);
            assert!(c.layers.iter().all(|l| match l {
                Sheet::Whole(slot) => return !less(slot),
                Sheet::Four(four) => if side == SIDE { return !four.iter().all(less) } else { return !four.iter().any(less) },
            }));
            continue;
        };
        assert_eq!(at.quarter.is_some(), side < SIDE);
        let seen: Vec<usize> = (0..c.views.len()).filter(|&o| return o != picked && c.views[o].seen && c.views[o].at.is_some()).collect();
        c.put(picked, side, at);
        assert!(seen.iter().all(|&o| return c.views[o].at.is_some()), "a picture that is seen was thrown out");
        let mut there = 0;
        for (l, sheet) in c.layers.iter().enumerate() {
            let list: Vec<(Option<usize>, Option<usize>)> = match *sheet {
                Sheet::Whole(slot) => vec![(slot, None)],
                Sheet::Four(four) => (0..4).map(|q| return (four[q], Some(q))).collect(),
            };
            for (slot, quarter) in list {
                if let Some(taken) = slot {
                    assert_eq!(c.views[taken].at, Some(Spot { layer: l, quarter }));
                    assert_eq!(c.views[taken].side, if quarter.is_some() { SIDE / 2 } else { SIDE });
                    there += 1;
                }
            }
        }
        assert_eq!(there, c.views.iter().filter(|view| return view.at.is_some()).count());
    }
    assert!(c.views.iter().filter(|v| return v.at.is_some()).count() > 12);
}

/// What:
///     `pictures_have_the_right_size` checks that `which` and `first` number every picture consistently,
///     then builds one mine picture and checks its total byte size and slab bounds.
/// Why:
///     The generated picture table and the close-up generator must agree on every index and size
///     or the game would show a wrong or truncated picture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('pictures have the right size', () => { });
/// ```
#[test]
fn pictures_have_the_right_size() {
    let n = first(PICTURES.len());
    for v in 0..n {
        let (m, i, j) = which(v);
        assert_eq!(first(m) + (j * grid(m).x + i) as usize, v);
        assert!(i < grid(m).x && j < grid(m).y);
    }
    let all = bake::models::all();
    let view = first(Pic::Mine as usize) + 6 * 13 + 6;
    let t = std::time::Instant::now();
    let m = make(&all, view, SIDE);
    println!("{:.2} s", t.elapsed().as_secs_f32());
    assert_eq!(m.colour.len() + m.faces.len() + m.glow.len() + m.depth.len(), bytes());
    assert!(m.slab.x < -0.3 && m.slab.y > 0.3, "{:?}", m.slab);
}

/// What:
///     `room_goes_by_the_window_and_the_memory` calls `room_for` for a 4K window,
///     a 1080p window and a 720p window with various free memory.
/// Why:
///     The close-up budget must scale down with the window and the card's free memory
///     without falling to zero for a supported screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('room goes by the window and the memory', () => { });
/// ```
#[test]
fn room_goes_by_the_window_and_the_memory() {
    let k4 = UVec2::new(3840, 2160);
    assert_eq!(room_for(k4, Some(8000)), MOST);
    // The card this was made for, with 1.7 GB free.
    assert!((120..=MOST).contains(&room_for(k4, Some(1700))), "{}", room_for(k4, Some(1700)));
    assert_eq!(room_for(k4, Some(1400)), 0);
    assert_eq!(room_for(UVec2::new(1280, 720), Some(8000)), 0);
    assert!(room_for(UVec2::new(1920, 1080), Some(8000)) < MOST / 2);
}

/// What:
///     `making` builds and times the fast and full pictures for one view of five ship-and-size pairs
///     and prints the seconds for each.
/// Why:
///     It is a measurement test,
///     kept out of the normal run by `#[ignore = "to measure"]`,
///     for comparing close-up generation cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('how long pictures take', () => { });
/// ```
#[test]
#[ignore = "to measure"]
fn making() {
    let all = bake::models::all();
    for (p, side) in [(Pic::Kestrel, SIDE), (Pic::Tempest, SIDE), (Pic::Wraith, SIDE), (Pic::Wraith, SIDE / 2), (Pic::Mine, SIDE / 2)] {
        let g = grid(p as usize);
        let v = first(p as usize) + (g.y / 2 * g.x + g.x / 3) as usize;
        let drawing_start = std::time::Instant::now();
        let (m, i, j) = which(v);
        bake::draw_fast(&Model { views: views(m), ..all[m] }, i, j, side);
        let a = drawing_start.elapsed().as_secs_f32();
        let making_start = std::time::Instant::now();
        make(&all, v, side);
        println!("{p:?} at {side}: {:.2} s, of that {a:.2} to draw", making_start.elapsed().as_secs_f32());
    }
}
