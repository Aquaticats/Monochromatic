//! What:
//!  The sentence a platform without a user service manager leaves a person,
//!  which every failure that needs one ends with.
//! Why:
//!   Windows and the BSD systems have no commit service built,
//! and a Linux account without a user service manager leaves this program nothing it may ask to start one,
//! so each says what its machine does and none says the same thing.
//!  They live beside the renderings rather than inside them,
//!  because the file that renders every failure is at the line bound the repository linter enforces
//!  (`rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! platformRemedy(platform) // the sentence a person reads
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::messages_between_the_wrapper_and_the_commit_service::service_messages_the_failures_a_person_can_meet::Platform;

/// What:
///  The remedy sentence for a platform.
/// Why:
///   Windows and the BSD systems have no commit service yet;
/// a Linux account without user services has nothing this program may ask to start one,
/// and this failure says the commit was not made,
/// so its sentence may not say a commit needs nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// platformRemedy(platform)
/// ```
pub fn platform_remedy(platform: Platform) -> String {
    return match platform {
        Platform::Windows => String::from(
            "Committing through this wrapper is not supported on Windows yet. Use the Linux or macOS machine for commits \
             to this repository.",
        ),
        Platform::Bsd => String::from(
            "Committing through this wrapper is not supported on this system yet. Use a Linux or macOS machine for \
             commits to this repository.",
        ),
        Platform::LinuxWithoutUserServices => String::from(
            "This account has no user service manager, so this program cannot start the commit service on demand here \
             and stops rather than waiting for one. Run the commit from an account that has one.",
        ),
        Platform::Other => String::from(
            "Committing through this wrapper is not supported on this system. Use a Linux or macOS machine for \
             commits to this repository.",
        ),
    };
}
