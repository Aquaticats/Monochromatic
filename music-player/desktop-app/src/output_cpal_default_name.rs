//! The lasting name of the default output device on systems without a Windows route name.

/// What:
///     `default_output_name` reads the id of the host's default output device.
///     `Option<String>` is an owned text or nothing.
///     `?` on an `Option` leaves with nothing when there is no device,
///     and `.ok()?` does the same with an error.
///     `HostTrait::default_output_device(&host)` calls a trait's method by its full name,
///     which needs no import.
/// Why:
///     The name of what plays now is compared with the list later,
///     and this lives in its own file so `output_cpal.rs` stays within its line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultOutputName(): string | undefined {
///   const device = cpal.defaultHost().defaultOutputDevice();
///   return device?.id()?.toString();
/// }
/// ```
pub(super) fn default_output_name() -> Option<String> {
    let device = cpal::traits::HostTrait::default_output_device(&cpal::default_host())?;
    let id = cpal::traits::DeviceTrait::id(&device).ok()?;
    return Some(id.to_string());
}
