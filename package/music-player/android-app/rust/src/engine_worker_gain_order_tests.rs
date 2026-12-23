//! Host tests of the worker's starting-gain order,
//! driven by a fake output.

/// What:
///      `use super::*;`.
///  Brings the parent module's traits and functions (`LoadOutput`,
///      `NormalizationGainTarget`,
///  `perform_load`,
///      `apply_late_gain`) into this test module.
/// Why:
///       The tests call the same ordering functions the Android worker calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LoadOutput, NormalizationGainTarget, performLoad, applyLateGain } from "./engine_worker_gain_order";
/// ```
use super::*;

/// What:
///      `use std::cell::Cell;`.
///  Imports `Cell`,
///      a container whose value can be read and written through a shared reference.
///  Its sibling `RefCell` adds runtime borrow checks and returns references;
///  `Cell` copies the `f32` in and out,
///      which is all the fake gain slot needs.
/// Why:
///       `NormalizationGainTarget::store_normalization_gain` takes `&self`,
///      as the shared atomic `Control` does,
///           so the fake stores its gain in a `Cell`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a boxed mutable number, shared by reference
/// ```
use std::cell::Cell;

/// The gain in force before the first load,
/// invented for the fake loaded track.
const OLD_GAIN: f32 = 0.25;

/// The starting gain of the first invented load.
const FIRST_START_GAIN: f32 = 0.75;

/// The starting gain of the second invented load.
const SECOND_START_GAIN: f32 = 0.625;

/// The late gain an invented measurement resolves after a start.
const LATE_GAIN: f32 = 0.5;

/// What:
///      `struct FakeLoadOutput { ... }`.
///  A fake `LoadOutput` and `NormalizationGainTarget` that records the event order and the gain each event saw.
/// Why:
///       AAudio does not exist on the host,
///      so this fake output stands in for it and lets the test see whether the
///           old close,
///      the starting-gain store and the new output start happen in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeLoadOutput {
///   events: string[] = [];
///   currentGain = 0;
///   gainAtClose: number | null = null;
///   gainAtStart: number | null = null;
///   failPrepare = false;
///   abandonCount = 0;
/// }
/// ```
struct FakeLoadOutput {
    /// The gain the fake slot currently holds.
    current_gain: Cell<f32>,
    /// Event names in the order `perform_load` called them.
    events: Vec<&'static str>,
    /// Gain observed when `close_old_output` ran,
    /// or `None` before any close.
    gain_at_close: Option<f32>,
    /// Gain observed when `start_new_output` ran,
    /// or `None` before any start.
    gain_at_start: Option<f32>,
    /// Whether `prepare_new_source` refuses the load.
    fail_prepare: bool,
    /// Whether `start_new_output` refuses the output.
    fail_start: bool,
}

/// What:
///      `impl FakeLoadOutput { ... }`.
///  Adds the constructor for the fake output.
/// Why:
///       One initializer sets the starting gain and empty event list for every case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeLoadOutput { constructor(initialGain: number) { ... } }
/// ```
impl FakeLoadOutput {
    /// What:
    ///      `fn new(gain: f32) -> FakeLoadOutput`.
    ///  Builds an idle fake output whose gain slot starts at `gain`.
    /// Why:
    ///       Each case chooses the gain the old track held before the load begins.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(gain: number): FakeLoadOutput { ... }
    /// ```
    fn new(gain: f32) -> FakeLoadOutput {
        // What:     `Cell::new(gain)` wraps the gain in a shared mutable cell; `Vec::new()` makes an empty event
        //           list; `None` leaves each observed gain empty until its step runs.
        // Why:      Start each case from a clean recorder holding the old track's gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { currentGain: cell(gain), events: [], gainAtClose: null, gainAtStart: null,
        //   failPrepare: false, failStart: false };
        // ```
        return FakeLoadOutput {
            current_gain: Cell::new(gain),
            events: Vec::new(),
            gain_at_close: None,
            gain_at_start: None,
            fail_prepare: false,
            fail_start: false,
        };
    }
}

/// What:
///      `impl LoadOutput for FakeLoadOutput { ... }`.
///  Implements the load steps over the recorder fields.
/// Why:
///       `perform_load` calls these methods in the order under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // FakeLoadOutput implements LoadOutput
/// ```
impl LoadOutput for FakeLoadOutput {
    /// What:
    ///      `type Prepared = ();` the empty unit type stands in for the prepared decoder.
    /// Why:
    ///       The host fake never opens a file,
    ///      so it needs to carry no decoder between steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Prepared = void
    /// ```
    type Prepared = ();

    /// What:
    ///      `type Failure = ();` the empty unit type stands in for the failure value.
    /// Why:
    ///       A failing case only records that the load was abandoned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Failure = void
    /// ```
    type Failure = ();

    /// What:
    ///      `fn close_old_output(&mut self)` records the close event and the gain then in force.
    /// Why:
    ///       The test checks the old track's gain was still its own when its output closed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// closeOldOutput(): void {
    ///   this.events.push("close");
    ///   this.gainAtClose = this.currentGain.get();
    /// }
    /// ```
    fn close_old_output(&mut self) {
        // What:     `self.events.push("close");` appends the event name to the recorded order.
        // Why:      The test asserts the full order by these names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.events.push("close");
        // ```
        self.events.push("close");
        // What:     `self.gain_at_close = Some(self.current_gain.get());` wraps the gain copied out of the cell in
        //           `Some`, the present case of `Option`.
        // Why:      Keep what the old track's gain was at the moment its output closed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainAtClose = this.currentGain.get();
        // ```
        self.gain_at_close = Some(self.current_gain.get());
    }

    /// What:
    ///      `fn store_starting_gain(&mut self, gain: f32)` records the store event and writes `gain`.
    /// Why:
    ///       The new output must observe this gain when it starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeStartingGain(gain: number): void {
    ///   this.events.push("store");
    ///   this.currentGain.set(gain);
    /// }
    /// ```
    fn store_starting_gain(
        &mut self,
        gain: f32,
    ) {
        // What:     `self.events.push("store");` appends the store event.
        // Why:      Lets the test check the store comes after close and before start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.events.push("store");
        // ```
        self.events.push("store");
        // What:     `self.current_gain.set(gain);` writes the starting gain into the cell.
        // Why:      The next step reads the gain that is now in force.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.currentGain.set(gain);
        // ```
        self.current_gain.set(gain);
    }

    /// What:
    ///      `fn prepare_new_source(&mut self) -> Result<(), ()>` records the prepare event and fails when asked.
    ///  `Ok(())` is the success case carrying no decoder,
    ///      `Err(())` the configured refusal.
    /// Why:
    ///       Covers both a file that opens and one that cannot,
    ///      without a real decoder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prepareNewSource(): void { this.events.push("prepare"); if (this.failPrepare) throw undefined; }
    /// ```
    fn prepare_new_source(&mut self) -> Result<(), ()> {
        // What:     `self.events.push("prepare");` appends the decoder-open event.
        // Why:      Lets the test place it after the store and before the start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.events.push("prepare");
        // ```
        self.events.push("prepare");
        // What:     `if self.fail_prepare { return Err(()); }` returns the failure case when the case asked for
        //           it; `Err(())` wraps the empty failure value.
        // Why:      Exercises the abandon path of `perform_load`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.failPrepare) throw undefined;
        // ```
        if self.fail_prepare {
            return Err(());
        }
        // What:     `return Ok(());` returns the success case carrying the empty unit value.
        // Why:      Tell `perform_load` to go on to start the new output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///      `fn start_new_output(&mut self, _prepared: ()) -> Result<(), ()>` records the start event and the gain
    ///           then in force,
    ///      failing when asked.
    ///  `_prepared` is the empty unit value,
    ///      unused by the fake.
    /// Why:
    ///       The gain seen here is the level the first new sample would play at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startNewOutput(prepared: void): void {
    ///   this.events.push("start");
    ///   this.gainAtStart = this.currentGain.get();
    ///   if (this.failStart) throw undefined;
    /// }
    /// ```
    fn start_new_output(
        &mut self,
        _prepared: (),
    ) -> Result<(), ()> {
        // What:     `self.events.push("start");` appends the output-start event.
        // Why:      Shows the output actually started after the gain store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.events.push("start");
        // ```
        self.events.push("start");
        // What:     `self.gain_at_start = Some(self.current_gain.get());` records the gain in force at the start.
        // Why:      The test asserts this equals the load's starting gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainAtStart = this.currentGain.get();
        // ```
        self.gain_at_start = Some(self.current_gain.get());
        // What:     `if self.fail_start { return Err(()); }` returns a failure when the case asked for one.
        // Why:      Exercises the abandon path after a failed output start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.failStart) throw undefined;
        // ```
        if self.fail_start {
            return Err(());
        }
        // What:     `return Ok(());` reports a started output.
        // Why:      Complete the successful load.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///      `fn abandon_load(&mut self, _failure: ())` records the abandon event.
    /// Why:
    ///       Lets a failed-open case show that no output was started.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// abandonLoad(failure: void): void { this.events.push("abandon"); }
    /// ```
    fn abandon_load(
        &mut self,
        _failure: (),
    ) {
        // What:     `self.events.push("abandon");` appends the abandonment event to the recorded order.
        // Why:      The test checks it replaces the start event when the open fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.events.push("abandon");
        // ```
        self.events.push("abandon");
    }
}

/// What:
///      `impl NormalizationGainTarget for FakeLoadOutput { ... }`.
///  Implements the gain slot over the fake's `Cell`.
/// Why:
///       `apply_late_gain` changes the gain through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // FakeLoadOutput implements NormalizationGainTarget
/// ```
impl NormalizationGainTarget for FakeLoadOutput {
    /// What:
    ///      `fn store_normalization_gain(&self, gain: f32)` writes `gain` into the cell.
    /// Why:
    ///       A late gain changes the loaded track's level.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeNormalizationGain(gain: number): void { this.currentGain.set(gain); }
    /// ```
    fn store_normalization_gain(
        &self,
        gain: f32,
    ) {
        // What:     `self.current_gain.set(gain);` stores the new gain through the shared reference.
        // Why:      The next read shows the late gain won.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.currentGain.set(gain);
        // ```
        self.current_gain.set(gain);
    }

    /// What:
    ///      `fn store_track_starting_gain(&self, gain: f32)` writes the starting gain into the cell.
    /// Why:
    ///       The fake models one gain slot,
    ///      so a new load's starting gain also becomes its target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeTrackStartingGain(gain: number): void { this.currentGain.set(gain); }
    /// ```
    fn store_track_starting_gain(
        &self,
        gain: f32,
    ) {
        // What:     `self.current_gain.set(gain);` stores the starting gain through the shared reference.
        // Why:      A load followed by a late gain leaves the late gain in the cell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.currentGain.set(gain);
        // ```
        self.current_gain.set(gain);
    }
}

/// A load closes the old output first,
/// stores its starting gain second,
/// and starts the new output last.
#[test]
fn a_starting_gain_is_stored_after_the_old_output_closes_and_before_the_new_one_starts() {
    // What:     `let mut output = FakeLoadOutput::new(OLD_GAIN);` builds the fake holding the old track's gain.
    // Why:      The close step must observe this old gain, not the new track's starting gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = FakeLoadOutput.create(OLD_GAIN);
    // ```
    let mut output = FakeLoadOutput::new(OLD_GAIN);
    // What:     `perform_load(&mut output, FIRST_START_GAIN);` runs the production load order with the fake.
    // Why:      Exercises the exact function the Android worker calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // performLoad(output, FIRST_START_GAIN);
    // ```
    perform_load(&mut output, FIRST_START_GAIN);
    // What:     `assert_eq!(output.events, vec!["close", "store", "prepare", "start"]);` compares the recorded
    //           order against the expected list; `vec!` builds the expected array of text slices.
    // Why:      Pins close before gain store before new output start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.events).toEqual(["close", "store", "prepare", "start"]);
    // ```
    assert_eq!(output.events, vec!["close", "store", "prepare", "start"]);
    // What:     `assert_eq!(output.gain_at_close, Some(OLD_GAIN));` checks the old output closed while the old
    //           gain was still in force.
    // Why:      The playing track must keep its own gain until its output closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.gainAtClose).toBe(OLD_GAIN);
    // ```
    assert_eq!(output.gain_at_close, Some(OLD_GAIN));
    // What:     `assert_eq!(output.gain_at_start, Some(FIRST_START_GAIN));` checks the new output started with the
    //           starting gain already stored.
    // Why:      The first sample of the new track plays at its starting gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.gainAtStart).toBe(FIRST_START_GAIN);
    // ```
    assert_eq!(output.gain_at_start, Some(FIRST_START_GAIN));
}

/// A gain sent after the load reaches the new track.
#[test]
fn a_gain_sent_after_the_load_wins() {
    // What:     `let mut output = FakeLoadOutput::new(OLD_GAIN);` starts the fake at the old track's gain.
    // Why:      The load and the later gain must both pass through it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = FakeLoadOutput.create(OLD_GAIN);
    // ```
    let mut output = FakeLoadOutput::new(OLD_GAIN);
    // What:     `perform_load(&mut output, FIRST_START_GAIN);` stores the load's starting gain.
    // Why:      Sets the level the later gain must replace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // performLoad(output, FIRST_START_GAIN);
    // ```
    perform_load(&mut output, FIRST_START_GAIN);
    // What:     `apply_late_gain(&output, LATE_GAIN);` runs the worker's later-gain step with the late gain.
    // Why:      The queued gain arrives after the load and must win over its starting gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // applyLateGain(output, LATE_GAIN);
    // ```
    apply_late_gain(&output, LATE_GAIN);
    // What:     `assert_eq!(output.current_normalization_gain(), LATE_GAIN);` reads the gain now in force.
    // Why:      Shows the late gain is not overwritten by the load that preceded it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.currentNormalizationGain()).toBe(LATE_GAIN);
    // ```
    assert_eq!(output.current_gain.get(), LATE_GAIN);
}

/// A later load starts at its own gain,
/// not at the previous track's late gain.
#[test]
fn a_later_load_starts_at_its_own_gain_not_the_previous_tracks_late_gain() {
    // What:     `let mut output = FakeLoadOutput::new(OLD_GAIN);` builds the fake output.
    // Why:      Both loads share the gain slot the worker owns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = FakeLoadOutput.create(OLD_GAIN);
    // ```
    let mut output = FakeLoadOutput::new(OLD_GAIN);
    // What:     `perform_load(&mut output, FIRST_START_GAIN);` loads the first track.
    // Why:      Sets up a track whose late gain must not reach the next one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // performLoad(output, FIRST_START_GAIN);
    // ```
    perform_load(&mut output, FIRST_START_GAIN);
    // What:     `apply_late_gain(&output, LATE_GAIN);` gives the first track its late gain.
    // Why:      The next load's close must see this gain and its start must see only its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // applyLateGain(output, LATE_GAIN);
    // ```
    apply_late_gain(&output, LATE_GAIN);
    // What:     `perform_load(&mut output, SECOND_START_GAIN);` loads the second track.
    // Why:      Checks that the second track's starting gain replaces the first track's late gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // performLoad(output, SECOND_START_GAIN);
    // ```
    perform_load(&mut output, SECOND_START_GAIN);
    // What:     `assert_eq!(output.gain_at_close, Some(LATE_GAIN));` checks the first track closed at its late
    //           gain.
    // Why:      The first track kept its late gain until its own output closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.gainAtClose).toBe(LATE_GAIN);
    // ```
    assert_eq!(output.gain_at_close, Some(LATE_GAIN));
    // What:     `assert_eq!(output.gain_at_start, Some(SECOND_START_GAIN));` checks the second track started at its
    //           own starting gain.
    // Why:      The previous track's late gain never reaches the next track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.gainAtStart).toBe(SECOND_START_GAIN);
    // ```
    assert_eq!(output.gain_at_start, Some(SECOND_START_GAIN));
    // What:     `assert_eq!(output.current_normalization_gain(), SECOND_START_GAIN);` reads the gain in force.
    // Why:      Confirms the second track keeps its starting gain after the load.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.currentNormalizationGain()).toBe(SECOND_START_GAIN);
    // ```
    assert_eq!(output.current_gain.get(), SECOND_START_GAIN);
}

/// A load whose decoder cannot open abandons the load without starting an output.
#[test]
fn a_load_whose_source_cannot_open_abandons_before_starting_an_output() {
    // What:     `let mut output = FakeLoadOutput::new(OLD_GAIN);` builds the fake output.
    // Why:      The failed open still closes the old output and abandons the load.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = FakeLoadOutput.create(OLD_GAIN);
    // ```
    let mut output = FakeLoadOutput::new(OLD_GAIN);
    // What:     `output.fail_prepare = true;` makes the decoder-open step fail.
    // Why:      Exercises the abandon path with a file that cannot be opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // output.failPrepare = true;
    // ```
    output.fail_prepare = true;
    // What:     `perform_load(&mut output, FIRST_START_GAIN);` runs the load order with the failing open.
    // Why:      The failed load must not reach the output start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // performLoad(output, FIRST_START_GAIN);
    // ```
    perform_load(&mut output, FIRST_START_GAIN);
    // What:     `assert_eq!(output.events, vec!["close", "store", "prepare", "abandon"]);` checks the recorded
    //           order contains no start event.
    // Why:      A file that cannot be opened never starts its output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.events).toEqual(["close", "store", "prepare", "abandon"]);
    // ```
    assert_eq!(
        output.events,
        vec!["close", "store", "prepare", "abandon"],
    );
    // What:     `assert_eq!(output.gain_at_start, None);` checks the start step never ran.
    // Why:      No first new sample was played from the unopened file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.gainAtStart).toBeNull();
    // ```
    assert_eq!(output.gain_at_start, None);
}
