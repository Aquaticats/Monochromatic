//! What:
//!     Reading the connected client's user SID key after a pipe connection.
//! Why:
//!     Per-user connection places need a stable key and anonymous clients must get none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function clientUserKey(handle: HANDLE): string | undefined
//! ```

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE }` own the thread token handle.
/// Why:
///     The token opened for the impersonated client is closed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle type.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};
/// What:
///     `windows::Win32::Security::{ GetTokenInformation, PSID, RevertToSelf, TOKEN_QUERY, TokenImpersonationLevel, TokenUser }`
///     read the connected client's user SID and impersonation level.
/// Why:
///     The listener limits how many connection places one user may hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 client token calls.
/// ```
use windows::Win32::Security::{
    GetTokenInformation,
    PSID,
    RevertToSelf,
    TOKEN_QUERY,
    TokenImpersonationLevel,
    TokenUser,
};
/// What:
///     `windows::Win32::System::Pipes::ImpersonateNamedPipeClient` assumes the connected client for the token read.
/// Why:
///     The user SID is read from the impersonated thread token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named pipe impersonation call.
/// ```
use windows::Win32::System::Pipes::ImpersonateNamedPipeClient;
/// What:
///     `windows::Win32::System::Threading::{ GetCurrentThread, OpenThreadToken }` open the impersonated client token.
/// Why:
///     The server reads the client identity from the thread token after impersonation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 thread token calls.
/// ```
use windows::Win32::System::Threading::{
    GetCurrentThread,
    OpenThreadToken,
};

/// What:
///     `client_user_key` returns a stable text key for the connected client's user SID.
/// Why:
///     Connection places are limited per user so one user cannot lock everyone out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clientUserKey(handle: HANDLE): string | undefined
/// ```
pub(crate) fn client_user_key(handle: HANDLE) -> Option<String> {
    // SAFETY: the handle is a connected pipe instance owned by the listener.
    if unsafe { ImpersonateNamedPipeClient(handle) }.is_err() {
        return None;
    }
    let mut token: HANDLE = HANDLE::default();
    // SAFETY: the current thread is valid and the token handle is closed below.
    let opened = unsafe { OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, true, &mut token) };
    let mut key: Option<String> = None;
    if opened.is_ok() {
        /// What:
        ///     `AlignedTokenBuffer` holds one TOKEN_USER record with the alignment the API needs.
        /// Why:
        ///     An unaligned byte buffer made Windows write a record Rust could not read safely.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // A 16-byte aligned buffer for TOKEN_USER.
        /// ```
        #[repr(align(16))]
        struct AlignedTokenBuffer {
            /// The raw bytes Windows fills with TOKEN_USER.
            bytes: [u8; 256],
        }
        let mut buffer = AlignedTokenBuffer {
            bytes: [0u8; 256],
        };
        let mut returned: u32 = 0;
        // SAFETY: the aligned buffer receives one TOKEN_USER record and the token is valid.
        let read = unsafe {
            GetTokenInformation(
                token,
                TokenUser,
                Some(buffer.bytes.as_mut_ptr().cast()),
                buffer.bytes.len() as u32,
                &mut returned,
            )
        };
        if read.is_ok() {
            let mut level: u32 = 0;
            let mut level_returned: u32 = 0;
            // SAFETY: the buffer is one impersonation level value and the token is valid.
            let level_read = unsafe {
                GetTokenInformation(
                    token,
                    TokenImpersonationLevel,
                    Some((&raw mut level).cast()),
                    std::mem::size_of::<u32>() as u32,
                    &mut level_returned,
                )
            };
            let anonymous: bool = level_read.is_err() || level == 0;
            // SAFETY: the aligned buffer holds TOKEN_USER with a valid SID pointer.
            let sid: PSID = unsafe {
                (*(buffer
                    .bytes
                    .as_ptr()
                    .cast::<windows::Win32::Security::TOKEN_USER>()))
                .User
                .Sid
            };
            if !anonymous && !sid.0.is_null() {
                // SAFETY: the first two bytes are the SID revision and subauthority count.
                let count: usize = unsafe { *(sid.0.cast::<u8>().add(1)) } as usize;
                let length: usize = 8 + 4 * count;
                // SAFETY: the SID has 8 + 4*count bytes allocated in the token buffer.
                let bytes: &[u8] =
                    unsafe { std::slice::from_raw_parts(sid.0.cast::<u8>(), length) };
                let mut text: String = String::new();
                for byte in bytes {
                    text.push_str(format!("{byte:02x}").as_str());
                }
                key = Some(text);
            }
        }
        // SAFETY: the token came from OpenThreadToken and is closed once.
        unsafe {
            let _ = CloseHandle(token);
        }
    }
    // SAFETY: always give the thread's own token back after impersonation.
    let _ = unsafe { RevertToSelf() };
    return key;
}
