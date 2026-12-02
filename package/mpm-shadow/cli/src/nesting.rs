//! What:
//! The depth guard of the shadow:
//! how many `mpm-shadow` processes sit above this one in a chain of starts.
//! Why:
//! A shadow that mistakes another shadow (or its launcher) for the real `mpm` starts it,
//! which does the same again;
//! without a bound that chain grows until the host refuses new processes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const depth = Number(process.env.MPM_SHADOW_NESTING ?? 0);
//! if (depth >= MAX_NESTING) refuse();
//! ```

/// The environment variable that carries the depth down to the program the shadow starts.
pub const NESTING_ENV: &str = "MPM_SHADOW_NESTING";

/// What:
/// The depth at which a shadow refuses to start another program,
/// counted in the `MPM_SHADOW_NESTING` value it passes on.
/// Why:
/// A measurement of how deep an honest chain of `mpm` starts goes on this account stands beside this figure:
/// the deepest count a start of the shadow was measured to read is none at all,
/// and the deepest count such a chain was measured to hand the program it starts is one
/// (`doc/the-depth-a-chain-of-mpm-starts-reads-and-the-measurement-beside-the-nesting-limit-2026-12-01.md`,
/// which holds each command,
/// the depth it reached and how it was read).
/// Four is four times that handed count and above every count measured there.
/// What stands beside it besides the measurement is the shape of an honest chain and the owner's rule that nothing recurses without end:
/// a person's shell,
/// one shadow,
/// the real `mpm`,
/// and an `mpm` that runs `mpm` again is four starts,
/// and that shape is reasoning about which programs start which,
/// judged against the measurement and not put in its place.
/// What it gives up:
/// an honest chain a fifth start deep is refused,
/// and the refusal names the variable that counted it,
/// the count,
/// the limit,
/// and the two ways past it in the words the cap on a chain of starts uses:
/// the inner command started with that variable unset,
/// or the real `mpm` by its own path,
/// so a person whose chain is one they meant to run can go on.
/// The record of what stands beside this crate's figures also says so
/// (`doc/the-bounds-on-a-wait-for-a-program-and-the-measurements-they-cite.md`,
/// the section "The depth a chain of `mpm` starts reads,
/// none").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_NESTING = 4;
/// ```
pub const MAX_NESTING: u32 = 4;

/// The depth a value of `NESTING_ENV` names;
/// absent or unreadable text names none.
pub fn nesting_depth(value: Option<&str>) -> u32 {
    let Some(text) = value else {
        return 0;
    };
    return text.parse::<u32>().unwrap_or(0);
}

/// Whether a shadow at `depth` must refuse to start the program it found.
pub fn must_refuse(depth: u32) -> bool {
    return depth >= MAX_NESTING;
}
