//! Win32 error code helper for pipe I/O.

/// What:
///     `win32_code` extracts the low 16-bit Win32 error number from a `windows` crate error.
/// Why:
///     Windows error codes arrive wrapped in an HRESULT,
///     and comparisons need the plain number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function win32Code(error: Error): number { return (error.hresult as number) & 0xffff; }
/// ```
pub(crate) fn win32_code(error: &windows::core::Error) -> u32 {
    // What:     `error.code().0` is the signed 32-bit HRESULT; masking keeps the low 16 bits.
    // Why:      `ERROR_IO_PENDING` and the pipe codes are supplied as plain Win32 numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (error.code as number) & 0xffff;
    // ```
    return (error.code().0 as u32) & 0xFFFF;
}
