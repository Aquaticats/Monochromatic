//! What:
//! The one effect a control makes at the folder record read of a prune.
//! Why:
//! A concurrent install,
//! a version another prune removes,
//! or a lock renamed away happens after the prune listed what is installed and before it reads the locks,
//! and the pass makes no program start in between since the folder record replaced Git.
//! So a control names the effect and the prune runs it once at that read.
//! Tests in one binary may run at the same time,
//! so the effect belongs to the test thread that armed it and to no other.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-effect-a-control-makes-at-the-folder-record-read.ts
//! export function theEffectAControlMakesAtTheFolderRecordRead(effect: () => void): { [Symbol.dispose](): void };
//! export function theEffectAControlArmedNow(): void;
//! ```

// What:
// The effect this test thread's next folder record read makes, or nothing when no control armed one.
// Why:
// The write has to happen after the version listing and before the locks are read,
// and the folder record read is the only moment in the pass that is certainly inside that window.
//
// In TS you'd write (pseudocode):
// ```ts
// const theEffectAControlArmed: (() => void) | undefined = undefined;
// ```
#[cfg(test)]
thread_local! {
    // The effect of the test thread reading now, when a control armed one.
    static THE_EFFECT_A_CONTROL_ARMED: std::cell::RefCell<Option<Box<dyn Fn()>>> =
        const { std::cell::RefCell::new(None) };
}

/// What:
/// Puts this test thread under `effect` until the guard drops.
/// Why:
/// A control that changes files has to put the hook back even when an assertion fails,
/// so the next test on the same thread arms nothing by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEffectAControlMakesAtTheFolderRecordRead(effect: () => void): { [Symbol.dispose](): void } {
///   THE_EFFECT_A_CONTROL_ARMED = effect;
///   return { [Symbol.dispose]: () => { THE_EFFECT_A_CONTROL_ARMED = undefined; } };
/// }
/// ```
#[cfg(test)]
pub(in crate::toolchain) fn the_effect_a_control_makes_at_the_folder_record_read(
    effect: Box<dyn Fn()>
) -> TheEffectAControlArmedGuard {
    // What: the effect this thread's folder record read makes, which runs once.
    // Why: the prune reads the folder record once at that point, and an effect that changed files must not run twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // THE_EFFECT_A_CONTROL_ARMED = effect;
    // ```
    THE_EFFECT_A_CONTROL_ARMED.with(|held| {
        *held.borrow_mut() = Some(effect);
    });
    // What: the handle that puts the thread back when the control ends.
    // Why: a control's assertion may fail, and the thread is reused by the next test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { [Symbol.dispose]: () => { THE_EFFECT_A_CONTROL_ARMED = undefined; } };
    // ```
    return TheEffectAControlArmedGuard;
}

/// What:
/// The handle that clears the effect this test thread armed.
/// Why:
/// The next test on this thread reads the machine's own files again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheEffectAControlArmedGuard = { [Symbol.dispose](): void };
/// ```
#[cfg(test)]
pub(in crate::toolchain) struct TheEffectAControlArmedGuard;

/// Clears the armed effect when the guard leaves.
#[cfg(test)]
impl Drop for TheEffectAControlArmedGuard {
    /// Puts this thread's folder record read back on the files as they are.
    fn drop(&mut self) {
        THE_EFFECT_A_CONTROL_ARMED.with(|held| {
            *held.borrow_mut() = None;
        });
    }
}

/// What:
/// Runs the effect a control armed for this test thread,
/// when one is armed.
/// Why:
/// The folder record read is the moment the state has to be posed,
/// and a real run makes no such change,
/// so this does nothing outside the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEffectAControlArmedNow(): void {
///   if (THE_EFFECT_A_CONTROL_ARMED !== undefined) THE_EFFECT_A_CONTROL_ARMED();
/// }
/// ```
#[cfg(test)]
pub(super) fn the_effect_a_control_armed_now() {
    // What: the effect this thread armed, taken so it runs once.
    // Why: the prune reads the folder record once at that point, and a control's change must not run twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const effect = THE_EFFECT_A_CONTROL_ARMED;
    // THE_EFFECT_A_CONTROL_ARMED = undefined;
    // if (effect !== undefined) effect();
    // ```
    let armed: Option<Box<dyn Fn()>> = THE_EFFECT_A_CONTROL_ARMED.with(|held| {
        return held.borrow_mut().take();
    });
    if let Some(effect) = armed {
        effect();
    }
    return;
}
