//! What Windows says about a fold in a window,
//! today:
//! no fold is known (D210).
//!
//! What was looked for:
//! a public Windows API that reports a fold's rectangle and whether it hides pixels.
//! What was found instead:
//! - [`Windows.System.Preview.TwoPanelHingedDevicePosturePreview`](https://learn.microsoft.com/en-us/uwp/api/windows.system.preview)
//!   is preview-only and reports two-panel hinge posture and orientation,
//!   not a single panel's fold rectangle.
//! - Windows 11 has an [`HingeAngleSensor`](https://learn.microsoft.com/en-us/uwp/api/windows.devices.sensors.hingeanglesensor),
//!   which gives an angle and not the fold's place in the window.
//! - Chromium reads a stopgap `HKCU\Software\Intel\Foled\PostureData` registry value
//!   ([its source](https://chromium.googlesource.com/chromium/src/+/main/services/device/device_posture/device_posture_platform_provider_win.cc)
//!   and the [registry specification](https://github.com/foldable-devices/foldable-windows-registry-specification)).
//!   This adapter does not read it:
//!   no PC was shown to write it (D210).
//!
//! When Windows publishes a public call that reports the fold rectangle,
//! this file's `follow` asks it now and listens for changes.

/// The answer type the window uses.
use crate::fold::FoldAnswer;

/// What:
/// `Followed` is what the listener keeps to go on hearing changes.
/// Why:
/// the window keeps it for its lifetime;
/// this Windows stub has nothing to keep yet.
pub(super) struct Followed;

/// What:
/// `follow` asks Windows for the fold in this window and calls `tell` with each later answer.
/// Why:
/// it is the one function per system that the window calls;
/// today it answers that no fold is known and keeps the callback place for the adapter that will ask Windows.
pub(super) fn follow(tell: impl Fn(FoldAnswer) + Send + 'static) -> Followed {
    tracing::info!(
        platform = "windows",
        source = "no public Windows call reports a fold here yet (D210)",
        "the system's fold"
    );
    tell(FoldAnswer::NoFoldKnown);
    return Followed;
}
