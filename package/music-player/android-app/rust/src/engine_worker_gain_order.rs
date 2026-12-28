//! The worker's gain ordering:
//!  a load's starting gain and a late gain from the command queue.
//!  This module has no Android output types,
//!  so the host tests drive the same order with a fake output.
//!  The real worker implements [`LoadOutput`] over its decoder and AAudio output,
//!  and implements [`NormalizationGainTarget`] over the shared `Control`.

/// What:
///      `pub(crate) trait NormalizationGainTarget { ... }`.
///  An interface for reading and writing the normalization gain of the track in the worker.
///  The production implementation is the shared atomic `Control`;
///  the host test uses a plain value.
/// Why:
///       Keeping the gain behind a trait lets the host test observe the worker's ordering without AAudio or atomics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface NormalizationGainTarget {
///   storeNormalizationGain(gain: number): void;
/// }
/// ```
pub(crate) trait NormalizationGainTarget {
    /// What:
    ///      `fn store_normalization_gain(&self, gain: f32)`.
    ///  A method storing a late gain as the loaded track's target.
    ///  `gain: f32` is the 32-bit float the audio callback moves toward by at most one decibel per second.
    /// Why:
    ///       A gain that arrives after its track started reaches the callback through this target slot,
    ///  and the load's starting gain has its own store below so it does not start a movement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeNormalizationGain(gain: number): void;
    /// ```
    fn store_normalization_gain(
        &self,
        gain: f32,
    );

    /// What:
    ///      `fn store_track_starting_gain(&self, gain: f32)`.
    ///  A method storing a new track's starting gain as both its current level and its target.
    ///  `gain: f32` is the 32-bit float the new track's first sample uses.
    /// Why:
    ///       A new track begins at its own gain at once even in the middle of the previous track's movement,
    ///      so the starting gain resets the published level as well as the target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeTrackStartingGain(gain: number): void;
    /// ```
    fn store_track_starting_gain(
        &self,
        gain: f32,
    );
}

/// What:
///      `pub(crate) trait LoadOutput { ... }`.
///  The worker actions for one load,
///  split at the points where the gain order matters:
///  closing the old output,
///  storing the new track's starting gain,
///  preparing the decoder,
///  and starting the new output.
///  `Prepared` is the decoder the worker holds between preparing and starting its output;
///  `Failure` is the error value handed back to `abandon_load`.
/// Why:
///       The host test supplies a fake output whose methods record when each step sees the gain,
///           while the real worker supplies the AAudio and decoder implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface LoadOutput<Prepared, Failure> {
///   closeOldOutput(): void;
///   storeStartingGain(gain: number): void;
///   prepareNewSource(): Prepared; // throws Failure
///   startNewOutput(prepared: Prepared): void; // throws Failure
///   abandonLoad(failure: Failure): void;
/// }
/// ```
pub(crate) trait LoadOutput {
    /// What:
    ///      `type Prepared` is an associated type:
    ///  the value `prepare_new_source` hands to `start_new_output`.
    ///  The production type is the opened decoder plus its stream spec;
    ///  the host test uses the empty unit type `()`.
    /// Why:
    ///       The two load steps share one value without naming the decoder in this host-compilable module.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // generic parameter Prepared on the interface
    /// ```
    type Prepared;

    /// What:
    ///      `type Failure` is the associated error type passed to `abandon_load`.
    ///  The production type is `()`;
    ///  the host test also uses `()`.
    /// Why:
    ///       The load step reports failure without bringing the crate's Android error type into this module.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // generic parameter Failure on the interface
    /// ```
    type Failure;

    /// What:
    ///      `fn close_old_output(&mut self)`.
    ///  `&mut self` is an exclusive borrow because closing changes the worker's output state.
    /// Why:
    ///       The old track must stop before the new starting gain is stored,
    ///      so its gain stays untouched while it still sounds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// closeOldOutput(): void;
    /// ```
    fn close_old_output(&mut self);

    /// What:
    ///      `fn store_starting_gain(&mut self, gain: f32)`.
    ///  Stores the gain the new track begins at.
    ///  `gain: f32` is the starting gain chosen by Kotlin from the table,
    ///      an opening answer,
    ///      or the unknown-level start gain.
    /// Why:
    ///       The new track's first sample must already be scaled by its starting gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeStartingGain(gain: number): void;
    /// ```
    fn store_starting_gain(
        &mut self,
        gain: f32,
    );

    /// What:
    ///      `fn prepare_new_source(&mut self) -> Result<Self::Prepared, Self::Failure>`.
    ///  Opens and checks the new decoder,
    ///  returning the prepared value or the failure to abandon the load with.
    ///  `Result` is Rust's success-or-failure container.
    /// Why:
    ///       A file that cannot be opened or has no usable format never reaches the output start,
    ///      and the worker reports the failed load instead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prepareNewSource(): Prepared; // throws Failure
    /// ```
    fn prepare_new_source(&mut self) -> Result<Self::Prepared, Self::Failure>;

    /// What:
    ///      `fn start_new_output(&mut self, prepared: Self::Prepared) -> Result<(), Self::Failure>`.
    ///  Builds the new output from the prepared decoder,
    ///  returning success with the empty unit type `()` or the failure to abandon the load with.
    /// Why:
    ///       Starting the output is the step whose first callback reads the starting gain,
    ///      so it comes after the gain store.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startNewOutput(prepared: Prepared): void; // throws Failure
    /// ```
    fn start_new_output(
        &mut self,
        prepared: Self::Prepared,
    ) -> Result<(), Self::Failure>;

    /// What:
    ///      `fn abandon_load(&mut self, failure: Self::Failure)`.
    ///  Resets the worker's track facts and drops any prepared decoder after a failed step.
    ///  `failure: Self::Failure` is the value the failed step returned.
    /// Why:
    ///       Kotlin learns the queued load failed,
    ///      and no stale track facts or decoder stay behind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// abandonLoad(failure: Failure): void;
    /// ```
    fn abandon_load(
        &mut self,
        failure: Self::Failure,
    );
}

/// What:
///      `pub(crate) fn perform_load<O: LoadOutput>(output: &mut O, starting_gain: f32)`.
///  Runs one load in the worker's required order:
///  close the old output,
///  store the starting gain,
///  prepare the new decoder,
///  then start the new output.
///  `O` is the load-output implementation,
///  and `starting_gain: f32` is the level the new track begins at.
///  A failed prepare or start calls `abandon_load` and returns.
/// Why:
///       Keeping the order in one function used by both the worker and the host test makes the gain placement
///           checkable without AAudio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performLoad(output: LoadOutput, startingGain: number): void {
///   output.closeOldOutput();
///   output.storeStartingGain(startingGain);
///   let prepared;
///   try { prepared = output.prepareNewSource(); }
///   catch (failure) { output.abandonLoad(failure); return; }
///   try { output.startNewOutput(prepared); }
///   catch (failure) { output.abandonLoad(failure); }
/// }
/// ```
pub(crate) fn perform_load<O: LoadOutput>(
    output: &mut O,
    starting_gain: f32,
) {
    // What:     `output.close_old_output();`. Calls the first step on the load output.
    // Why:      Stop the old track before its gain is replaced, so its last samples keep its own level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // output.closeOldOutput();
    // ```
    output.close_old_output();
    // What:     `output.store_starting_gain(starting_gain);`. Calls the gain store after the old output closed.
    // Why:      The new track's starting gain is in force before its output starts and its first sample plays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // output.storeStartingGain(startingGain);
    // ```
    output.store_starting_gain(starting_gain);
    // What:     `let prepared = match output.prepare_new_source() { ... };`. Calls the decoder-open step and
    //           unpacks its `Result`: `Ok(prepared)` yields the prepared decoder, `Err(failure)` runs the abandon
    //           arm.
    // Why:      A file that cannot be opened must not start an output; the worker records the load failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let prepared;
    // try { prepared = output.prepareNewSource(); }
    // catch (failure) { output.abandonLoad(failure); return; }
    // ```
    let prepared = match output.prepare_new_source() {
        // What:     `Ok(prepared) => prepared`. The success arm unwraps `Result` and yields the prepared decoder.
        // Why:      Continue to the output start with the opened decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // prepared = the opened decoder
        // ```
        Ok(prepared) => prepared,
        // What:     `Err(failure) => { output.abandon_load(failure); return; }`. The failure arm passes the
        //           failure to the load output, then `return` exits `perform_load` without starting an output.
        // Why:      Leave the worker idle and publish the failed load number for Kotlin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (failure) { output.abandonLoad(failure); return; }
        // ```
        Err(failure) => {
            output.abandon_load(failure);
            return;
        }
    };
    // What:     `match output.start_new_output(prepared) { ... }`. Calls the output-start step with the prepared
    //           decoder and inspects its `Result`; the success arm does nothing and the failure arm abandons.
    // Why:      Opening the output can fail too, and that failure also publishes the failed load.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { output.startNewOutput(prepared); }
    // catch (failure) { output.abandonLoad(failure); }
    // ```
    match output.start_new_output(prepared) {
        // What:     `Ok(()) => {}`. The success arm matches the empty unit payload and runs an empty block.
        // Why:      The new output is running with the starting gain already in force.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // success: nothing more to do
        // ```
        Ok(()) => {}
        // What:     `Err(failure) => { output.abandon_load(failure); }`. The failure arm passes the failure to
        //           the load output.
        // Why:      Record the failed load and drop the decoder that could not start an output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch (failure) { output.abandonLoad(failure); }
        // ```
        Err(failure) => {
            output.abandon_load(failure);
        }
    }
}

/// What:
///      `pub(crate) fn apply_late_gain<T: NormalizationGainTarget>(target: &T, gain: f32)`.
///  Applies a gain that arrived after a track started.
///  `target: &T` is the gain slot of the loaded track,
///  and `gain: f32` is the late normalization gain.
/// Why:
///       The gain command runs on the worker's command queue,
///      so it lands after the load it belongs to and never
///           before that load's starting gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyLateGain(target: NormalizationGainTarget, gain: number): void {
///   target.storeNormalizationGain(gain);
/// }
/// ```
pub(crate) fn apply_late_gain<T: NormalizationGainTarget>(
    target: &T,
    gain: f32,
) {
    // What:     `target.store_normalization_gain(gain);`. Writes the late gain into the loaded track's target slot.
    //           The callback reads that target and moves the level toward it through `LateGainChange`
    //           at no more than one decibel per played second.
    // Why:      The track changes to the gain its measurement resolved without a sudden jump in level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // target.storeNormalizationGain(gain);
    // ```
    target.store_normalization_gain(gain);
}

/// What:
///      `#[cfg(test)] #[path = "engine_worker_gain_order_tests.rs"] mod tests;`.
///  Test-only sibling module that drives the ordering with a fake output.
/// Why:
///      Keeps the tests out of this source file and runs them on the host where AAudio does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // engine_worker_gain_order_tests.rs, run only by the test runner
/// ```
#[cfg(test)]
#[path = "engine_worker_gain_order_tests.rs"]
mod tests;
