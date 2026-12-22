//! What:
//!  One gate run's manifest writer,
//!  whose writes land one after another.
//! Why:
//!  The suite and Clippy each report a container ID while both run,
//!  and without an order the two writes could overlap so the last one would not
//!  hold both IDs.
//!  A failed write settles its slot so the next caller still records the state as
//!  it stands then.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-manifest-writer.ts
//! ```

/// What:
///  `std::sync::Mutex` is the standard library's mutual-exclusion lock;
///  its sibling `tokio::sync::Mutex` would await asynchronously.
/// Why:
///  Every ported write step here is synchronous,
///  and the lock guards only the ordering of one writer's steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let inFlight: Promise<void> = Promise.resolve();
/// ```
use std::sync::Mutex;

/// What:
///  `GateManifest` is the record one write serializes;
///  the writer's closure builds
///  it fresh for each call.
/// Why:
///  A later call must include every container ID read since the previous write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateManifest = import('./native-gate-manifest.ts').GateManifest;
/// ```
use crate::gate_manifest::GateManifest;
/// What:
///  `GateManifestError` is one write failure;
///  `write_gate_manifest` is the default
///  step that writes the file.
/// Why:
///  A caller may inject its own write step while the default uses the atomic writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GateManifest, writeGateManifest } from './native-gate-manifest.ts';
/// ```
use crate::gate_manifest::{
    GateManifestError,
    write_gate_manifest,
};

/// What:
///  One gate run's manifest writer.
/// Why:
///  A writer owns the lock that orders its calls,
///  the closure that builds the current manifest and the step that writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateManifestWriter = {
///   readonly manifestOf: () => GateManifest;
///   readonly write: (manifest: GateManifest) => Promise<void>;
/// };
/// ```
pub struct GateManifestWriter {
    /// What:
    ///  `manifest_of` is a heap-owned closure returning the current manifest;
    ///  its sibling `fn() -> GateManifest` cannot capture the run state.
    /// Why:
    ///  The run's current container IDs live in captured state rebuilt on each call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly manifestOf: () => GateManifest;
    /// ```
    manifest_of: Box<dyn Fn() -> GateManifest + Send + Sync>,
    /// What:
    ///  `write` is a heap-owned closure performing one write step;
    ///  its sibling a function pointer cannot capture test observation state.
    /// Why:
    ///  Production writes the manifest and a test injects a slow or failing step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly write: (manifest: GateManifest) => Promise<void>;
    /// ```
    write: Box<dyn Fn(GateManifest) -> Result<(), GateManifestError> + Send + Sync>,
    /// What:
    ///  `order` is the lock held for one whole write step.
    /// Why:
    ///  Two callers must never run their manifest building and writing together;
    ///  the lock covers the smallest unit,
    ///  one write step,
    ///  and no file I/O outside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // The promise chain in serialStepOf.
    /// ```
    order: Mutex<()>,
}

/// What:
///  The two constructors of one manifest writer.
/// Why:
///  The default constructor uses the atomic file writer and the other accepts an
///  injected step for a test or another sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateManifestWriterOf({ manifestOf, write = writeGateManifest })
/// ```
impl GateManifestWriter {
    /// What:
    ///  `write_manifest()` runs this writer's step in order and answers when it
    ///  ended.
    /// Why:
    ///  A manifest read mid-run sees the state as each step leaves it,
    ///  and a failed earlier step does not stop a later call's own step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await writeManifest();
    /// ```
    pub fn write_manifest(&self) -> Result<(), GateManifestError> {
        // What: `guard` owns the ordering lock for this whole write step.
        // Why:  The guard drops when this call returns or fails,
        //  so the next call runs after it without inheriting its failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await earlier;
        // ```
        let guard: std::sync::MutexGuard<'_, ()> = match self.order.lock() {
            Ok(held) => held,
            Err(poisoned) => poisoned.into_inner(),
        };
        // What: `manifest` is built after the lock is held, once per write.
        // Why:  The record must carry every container ID read before this step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const manifest = manifestOf();
        // ```
        let manifest: GateManifest = (self.manifest_of)();
        // What: `(self.write)(manifest)` runs the configured write step and returns
        //  its result; dropping `guard` happens on return through the lock guard.
        // Why:  The caller answers once its own write ended, whether success or error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await write(manifest);
        // guard.release();
        // ```
        let result: Result<(), GateManifestError> = (self.write)(manifest);
        drop(guard);
        return result;
    }
}

/// What:
///  `gate_manifest_writer_of(manifest_of)` builds a writer using the atomic
///  `write_gate_manifest` file step.
/// Why:
///  A gate run writes its manifest files with the order the writer owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateManifestWriterOf({ manifestOf })
/// ```
pub fn gate_manifest_writer_of(
    manifest_of: impl Fn() -> GateManifest + Send + Sync + 'static
) -> GateManifestWriter {
    // What: `step` wraps the manifest in the default file writer.
    // Why:  The writer expects a step taking the manifest by value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step = (manifest: GateManifest) => writeGateManifest(manifest);
    // ```
    let step = |manifest: GateManifest| -> Result<(), GateManifestError> {
        return write_gate_manifest(&manifest);
    };
    return gate_manifest_writer_with(manifest_of, step);
}

/// What:
///  `gate_manifest_writer_with(manifest_of, write)` builds a writer running the
///  given write step.
/// Why:
///  A test observes step ordering or injects a refused write without touching disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateManifestWriterOf({ manifestOf, write })
/// ```
pub fn gate_manifest_writer_with(
    manifest_of: impl Fn() -> GateManifest + Send + Sync + 'static,
    write: impl Fn(GateManifest) -> Result<(), GateManifestError> + Send + Sync + 'static,
) -> GateManifestWriter {
    // What: `boxed_manifest_of` moves the manifest closure into the writer's heap
    //  allocation; its sibling `Rc<dyn Fn>` would not cross threads and
    //  `Arc<dyn Fn>` would add shared ownership the writer does not need.
    // Why:
    //  The writer owns one closure for its whole life and may be shared across
    //  threads, so `Box<dyn Fn + Send + Sync>` is the smallest fitting wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boxedManifestOf = manifestOf;
    // ```
    let boxed_manifest_of: Box<dyn Fn() -> GateManifest + Send + Sync> = Box::new(manifest_of);
    // What: `boxed_write` moves the write step into a heap closure;
    //  its sibling `Arc<dyn Fn>` would share ownership that no other holder needs.
    // Why:
    //  The writer invokes one injected step for every write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boxedWrite = write;
    // ```
    let boxed_write: Box<dyn Fn(GateManifest) -> Result<(), GateManifestError> + Send + Sync> =
        Box::new(write);
    // What: `Mutex::new(())` creates the unlocked ordering lock.
    // Why:
    //  A unit value carries no data; only the lock's exclusion matters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const order = Promise.resolve();
    // ```
    let order: Mutex<()> = Mutex::new(());
    return GateManifestWriter {
        manifest_of: boxed_manifest_of,
        write: boxed_write,
        order,
    };
}
