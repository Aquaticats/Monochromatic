//! Header probe inputs and speed test for the held moving-picture room.
//! The test embeds short fixtures so the same executable runs on an Android device without a checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test("held picture header preserves room inputs and probe cost", () => { ... });
//! ```

/// What:
///     `super` is the parent `previous_picture` module.
///     From it this test imports `previous` (the old-player control),
///     `current` (the shared header probe),
///     `Probe` (the timed batch) and `compare_turns` (the shared timing judge).
/// Why:
///     These are the private control,
///     candidate and timing pieces this sidecar test needs,
///     and `#[cfg(test)]` keeps them out of non-test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { previous, current, Probe, compareTurns } from "./previous_picture.ts";
/// ```
use super::*;

/// What:
///     `held_picture_header_preserves_room_inputs_and_probe_cost` checks that for every embedded fixture
///     the old and shared header probes return the same optional picture duration,
///     that only the two moving-video fixtures report a duration,
///     and that the shared probe's turn time is not slower than the previous player's.
/// Why:
///     The held-file room policy depends on this answer:
///     a wrong `Some`/`None` changes how much a film or cover keeps in memory,
///     and a slower header probe would add latency to the background picture check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test("held picture header preserves room inputs and probe cost", () => {
///   for (const [name, file] of fixtures) { ... }
/// });
/// ```
#[test]
fn held_picture_header_preserves_room_inputs_and_probe_cost() {
    // What:
    //     `let mut failures = Vec::new()` creates the shared mutable list of timing failure lines
    //     that `compare_turns` may push into during this test.
    // Why:
    //     Every fixture is compared before the final assertion, so one assertion reports all failures together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures: string[] = [];
    // ```
    let mut failures = Vec::new();
    // What:
    //     `fixtures: &[(&str, &[u8])]` is a borrowed slice of `(name, bytes)` pairs.
    //     Each `include_bytes!` embeds one fixture file at compile time, returning a static byte array slice.
    //     The six fixtures are two with moving video, one picture-only (still image or no sound), and three audio-only or cover files.
    // Why:
    //     The same test executable runs on an Android device with no checkout,
    //     and the six fixtures cover moving video, still cover art and audio-only files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixtures: readonly [string, Uint8Array][] = [ ... ];
    // ```
    let fixtures: &[(&str, &[u8])] = &[
        (
            "test-pattern-with-sound.webm",
            include_bytes!(
                "../../../music-player/desktop-app/fixture/test-pattern-with-sound.webm"
            ),
        ),
        (
            "first-sound.mkv",
            include_bytes!("../../../music-player/desktop-app/fixture/first-sound.mkv"),
        ),
        (
            "picture-only.webm",
            include_bytes!("../../../music-player/desktop-app/fixture/picture-only.webm"),
        ),
        (
            "tone.mka",
            include_bytes!("../../../music-player/desktop-app/fixture/tone.mka"),
        ),
        (
            "tone-cover.m4a",
            include_bytes!("../../../music-player/desktop-app/fixture/tone-cover.m4a"),
        ),
        (
            "tone.aac.m4a",
            include_bytes!("../../../music-player/desktop-app/fixture/tone.aac.m4a"),
        ),
    ];
    // What:
    //     `for &(name, file) in fixtures` iterates the borrowed slice by value,
    //     copying the name reference and byte slice out of each tuple.
    // Why:
    //     The same name and bytes feed the control, candidate and timing comparison for each fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, file] of fixtures) { ... }
    // ```
    for &(name, file) in fixtures {
        // What:
        //     `let control = previous(file)` runs the old-player control and stores `Option<f64>`.
        // Why:
        //     Its answer is the expected room input and is compared with the shared probe below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const control = previous(file);
        // ```
        let control = previous(file);
        // What:
        //     `assert_eq!(control.is_some(), matches!(name, "test-pattern-with-sound.webm" | "first-sound.mkv"))`
        //     checks that only the two named moving-video fixtures have a picture duration;
        //     `is_some()` answers whether the optional control has a value,
        //     and `matches!` tests the fixture name against the two-item pattern.
        // Why:
        //     A probe returning a duration for an audio-only or still-cover file would shrink its held room wrongly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(control !== undefined).toBe(["test-pattern-with-sound.webm", "first-sound.mkv"].includes(name));
        // ```
        assert_eq!(
            control.is_some(),
            matches!(name, "test-pattern-with-sound.webm" | "first-sound.mkv")
        );
        // What:
        //     `assert_eq!(control, current(file), "{name} picture duration")` compares the old answer
        //     with the shared probe's `Option<f64>` on the same bytes, printing the fixture name on mismatch.
        // Why:
        //     The shared probe must give the old player's exact room inputs for every fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(current(file)).toEqual(control);
        // ```
        assert_eq!(control, current(file), "{name} picture duration");
        // What:
        //     `compare_turns(&format!("{name} held picture probe"), &mut Probe(file), &mut failures)`
        //     times the old and shared probes in turns on the same bytes and records any slowdown under the fixture label.
        // Why:
        //     The header work must meet D203's speed bound as well as return the same answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // compareTurns(`${name} held picture probe`, new Probe(file), failures);
        // ```
        compare_turns(
            &format!("{name} held picture probe"),
            &mut Probe(file),
            &mut failures,
        );
    }
    // What:
    //     `assert!(failures.is_empty(), "held probe costs {failures:?}")` fails the test if any comparison recorded a slowdown,
    //     printing the collected failure list.
    // Why:
    //     All fixtures must pass the speed requirement before the test is green.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(failures).toEqual([]);
    // ```
    assert!(failures.is_empty(), "held probe costs {failures:?}");
}
