//! The lasting name of the default output device on systems without a Windows route name.

/// What:
///     `default_output_name` reads the id of the host's default output device.
/// Why:
///     The name of what plays now is compared with the list later,
///     and this lives in its own file so `output_cpal.rs` stays within its line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultOutputName(): string | undefined
/// ```
#[cfg(not(target_os = "windows"))]
pub(super) fn default_output_name() -> Option<String> {
    return Some(
        cpal::default_host()
            .default_output_device()?
            .id()
            .ok()?
            .to_string(),
    );
}
