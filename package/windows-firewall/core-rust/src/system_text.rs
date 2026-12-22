//! Turning what Windows reports into text a person can read.

/// What:
///     `use windows::Win32::Storage::FileSystem::QueryDosDeviceW;` imports `QueryDosDeviceW` from Microsoft's official `windows` crate binding for `windows::Win32::Storage::FileSystem::QueryDosDeviceW`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `QueryDosDeviceW` for its job:
///     Turning what Windows reports into text a person can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::Storage::FileSystem::QueryDosDeviceW;
/// What:
///     `use windows::Win32::UI::Shell::SHLoadIndirectString;` imports `SHLoadIndirectString` from Microsoft's official `windows` crate binding for `windows::Win32::UI::Shell::SHLoadIndirectString`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `SHLoadIndirectString` for its job:
///     Turning what Windows reports into text a person can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::UI::Shell::SHLoadIndirectString;
/// What:
///     `use windows::core::{ HSTRING, PCWSTR, };` imports `HSTRING`,
///     `PCWSTR` from Microsoft's official `windows` crate binding for `windows::core`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `HSTRING`,
///     `PCWSTR` for its job:
///     Turning what Windows reports into text a person can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// Longest text Windows returns for either lookup.
const BUFFER: usize = 1024;

/// The readable form of a rule or group name.
///
/// Windows stores its own names as references such as `@FirewallAPI.dll,-28502`.
/// A reference that cannot be resolved is returned unchanged.
pub fn readable_name(name: &str) -> String {
    if !name.starts_with('@') {
        return name.to_string();
    }
    let mut buffer = [0u16; BUFFER];
    let source = HSTRING::from(name);
    // SAFETY: the source is null terminated and the output buffer's length is passed with it.
    if unsafe { SHLoadIndirectString(PCWSTR(source.as_ptr()), &mut buffer, None) }.is_err() {
        return name.to_string();
    }
    let end = buffer
        .iter()
        .position(|unit| return *unit == 0)
        .unwrap_or(buffer.len());
    return String::from_utf16_lossy(&buffer[..end]);
}

/// The drive-letter form of a kernel path such as `\device\harddiskvolume3\a.exe`.
///
/// Audit events report programs that way.
/// A path on no mounted drive is returned unchanged.
pub fn drive_path(path: &str) -> String {
    for letter in b'A'..=b'Z' {
        let drive = HSTRING::from(format!("{}:", char::from(letter)));
        let mut buffer = [0u16; BUFFER];
        // SAFETY: the drive name is null terminated and the buffer carries its own length.
        let length = unsafe { QueryDosDeviceW(PCWSTR(drive.as_ptr()), Some(&mut buffer)) };
        if length == 0 {
            continue;
        }
        let end = buffer
            .iter()
            .position(|unit| return *unit == 0)
            .unwrap_or(buffer.len());
        let device = String::from_utf16_lossy(&buffer[..end]);
        if let Some(rest) = strip_prefix_ignoring_case(path, &device)
            && rest.starts_with('\\')
        {
            return format!("{}:{rest}", char::from(letter));
        }
    }
    return path.to_string();
}

/// What follows `prefix` in `text`,
/// comparing without regard to ASCII case.
fn strip_prefix_ignoring_case<'a>(
    text: &'a str,
    prefix: &str,
) -> Option<&'a str> {
    let head = text.get(..prefix.len())?;
    if head.eq_ignore_ascii_case(prefix) {
        return text.get(prefix.len()..);
    }
    return None;
}
