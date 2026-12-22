//! What:
//!  The reusable base image operations of the base image command group.
//! Why:
//!  `native-test-base.ts` and the base-image module expose these records and functions,
//!  and the CLI bodies and tests import them from here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { ensureTestBase, ensureEndToEndBase } from './native-test-base.ts';
//! // import { localImageIds, pullCachyosLatest } from './native-test-base-the-base-image.ts';
//! ```

/// Re-export the store records,
/// the shared limit arguments and the pull functions.
///
/// What:
///     `EnsureBaseInput`,
///     `PulledCachyos`,
///     `TestBase`,
///     `RESOLVER_IMAGE_NAME`,
///     `run_limit_arguments_for`,
///     `local_image_ids`,
///     `pull_cachyos_latest` and `pull_cachyos_latest_writing` are the store's public surface;
///     its sibling separate imports would make callers know the split.
/// Why:
///     callers use one facade for the base image operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { localImageIds, pullCachyosLatest } from './native-test-base-the-base-image.ts';
/// ```
pub use crate::base_image_command_store::{
    EnsureBaseInput,
    PulledCachyos,
    RESOLVER_IMAGE_NAME,
    TestBase,
    local_image_ids,
    pull_cachyos_latest,
    pull_cachyos_latest_writing,
    run_limit_arguments_for,
};

/// Re-export the derived lookup and toolchain functions.
///
/// What:
///     `locked_rust_toolchain`,
///     `ensure_test_base`,
///     `ensure_test_base_writing`,
///     `ensure_end_to_end_base` and `ensure_end_to_end_base_writing` are the derived module's public surface;
///     its sibling separate imports would make callers know the split.
/// Why:
///     callers use one facade for the base image operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ensureTestBase, ensureEndToEndBase } from './native-test-base.ts';
/// ```
pub use crate::base_image_command_derived::{
    ensure_end_to_end_base,
    ensure_end_to_end_base_writing,
    ensure_test_base,
    ensure_test_base_writing,
    locked_rust_toolchain,
};
