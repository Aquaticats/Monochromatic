//! What:
//!  Private support for the compiled concurrent suite's image input controls.
//! Why:
//!  The integration test checks real compiler dependency inputs against the
//!  source snapshot production copies into the image build context,
//!  and drives that production image action with inert recording layers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { findUnavailableImageInputs } from './image_inputs_guard.ts';
//! import { RecordingImageLayers } from './image_build_recording_layers.ts';
//! ```

/// Import the guard that classifies required inputs against copied and checkout trees.
/// What:
///     `find_unavailable_image_inputs` reads the image copy and checkout roots and
///     answers missing,
/// outside and undeclared inputs;
///     `required_inputs_from_binaries` turns rustc dep-info paths into required inputs.
/// Why:
///     The test keeps the guard separate from its controls so a removed finding branch
///     is seen by the fixture cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as guard from './image_inputs_guard.ts';
/// ```
#[path = "image_inputs_guard.rs"]
pub mod image_inputs_guard;

/// Import the inert layers that capture the production image action's context.
/// What:
///     `RecordingImageLayers` answers only the scripted commands and records requests
///     while an optional callback inspects the native build context before it drops.
/// Why:
///     The controls must exercise production snapshot copying without Podman or a real image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as recording from './image_build_recording_layers.ts';
/// ```
#[path = "image_build_recording_layers.rs"]
pub mod image_build_recording_layers;
