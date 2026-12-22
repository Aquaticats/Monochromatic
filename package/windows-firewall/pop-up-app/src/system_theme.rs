//! What:
//!     Reads Windows' per-user light or dark app-theme setting from the registry.
//! Why:
//!     The pop-up must follow Windows' light and dark mode, and the winit theme
//!     query returned light on Windows Server 2025 while the setting was dark.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function systemDarkMode(): boolean;
//! ```

/// Import the registry read call.
/// What:
///     `RegGetValueW` reads one named value below `HKEY_CURRENT_USER`, and
///     `RRF_RT_REG_DWORD` asks for a 32-bit integer value.
/// Why:
///     The theme setting is the `AppsUseLightTheme` DWORD in the Personalize key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW } from 'windows-sys/Win32/System/Registry';
/// ```
use windows_sys::Win32::System::Registry::{
    HKEY_CURRENT_USER,
    RRF_RT_REG_DWORD,
    RegGetValueW,
};

/// What:
///     `const PERSONALIZE_KEY` names the per-user Personalize registry key.
/// Why:
///     Windows stores the app light or dark choice under this fixed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const personalizeKey = 'Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize';
/// ```
const PERSONALIZE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";

/// What:
///     `const APPS_USE_LIGHT_THEME` names the DWORD that selects light or dark apps.
/// Why:
///     Zero means dark and one means light in Windows' app theme setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const appsUseLightTheme = 'AppsUseLightTheme';
/// ```
const APPS_USE_LIGHT_THEME: &str = "AppsUseLightTheme";

/// What:
///     `fn wide` turns a Rust string into a NUL-terminated UTF-16 array.
/// Why:
///     `RegGetValueW` takes Windows UTF-16 wide string pointers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wide(text: string): Uint16Array
/// ```
fn wide(text: &str) -> Vec<u16> {
    // What: Encode the text and append one zero terminator.
    // Why: The Win32 wide-string calls expect a terminating NUL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...encodeUtf16le(text), 0];
    // ```
    return text.encode_utf16().chain(std::iter::once(0)).collect();
}

/// What:
///     `fn system_dark_mode() -> bool` reports whether Windows is set to dark apps.
/// Why:
///     The markup picks its dark colors when this returns true and its light
///     colors otherwise; a missing value uses Windows' light default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemDarkMode(): boolean
/// ```
pub(crate) fn system_dark_mode() -> bool {
    // What: Prepare the key name as a NUL-terminated wide string.
    // Why: `RegGetValueW` takes UTF-16 pointers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = wide(personalizeKey);
    // ```
    let key = wide(PERSONALIZE_KEY);
    // What: Prepare the value name as a NUL-terminated wide string.
    // Why: `RegGetValueW` takes UTF-16 pointers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const valueName = wide(appsUseLightTheme);
    // ```
    let value_name = wide(APPS_USE_LIGHT_THEME);
    // What: Reserve a 32-bit slot for the DWORD value read.
    // Why: `AppsUseLightTheme` is a REG_DWORD.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value = 0;
    // ```
    let mut value: u32 = 0;
    // What: Record the byte size of the slot for the call.
    // Why: `RegGetValueW` receives the buffer size through a pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let size = 4;
    // ```
    let mut size = std::mem::size_of::<u32>() as u32;
    // What: Read the DWORD from the current user's registry hive.
    // Why: The setting is per user, matching the signed-in person's choice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = RegGetValueW(HKEY_CURRENT_USER, key, valueName, RRF_RT_REG_DWORD, null, &value, &size);
    // ```
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value_name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            std::ptr::addr_of_mut!(value).cast(),
            &mut size,
        )
    };
    // What: Treat a successful zero value as dark and everything else as light.
    // Why: Zero means light apps are off, which is dark mode; a missing value or
    //      any other value uses the light default.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return status === 0 && value === 0;
    // ```
    return status == 0 && value == 0;
}
