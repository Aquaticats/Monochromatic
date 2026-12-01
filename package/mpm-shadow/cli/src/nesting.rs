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
/// Neither a measurement nor an owner decision stands beside this figure:
/// no run here counted how deep an honest chain of `mpm` starts really goes,
/// and no owner answer names four.
/// What stands beside it is the shape of an honest chain and the owner's rule that nothing recurses without end:
/// a person's shell,
/// one shadow,
/// the real `mpm`,
/// and an `mpm` that runs `mpm` again is four starts,
/// and that is reasoning about which programs start which and not a count of runs.
/// What it gives up:
/// an honest chain a fifth start deep is refused,
/// and its message says which variable counted it,
/// so a person can raise the depth or shorten the chain.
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
