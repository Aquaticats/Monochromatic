//! What:
//!     Reading one name attribute of a signer certificate as trimmed UTF-16 text.
//! Why:
//!     The company is the certificate organization attribute when present
//!     and its common name otherwise.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function certificateNameAttribute(cert: CertContext, oid: string): string | undefined
//! ```

/// What:
///     `crate::version_value::string_from_wide_units` decodes UTF-16 certificate name text.
/// Why:
///     `CertGetNameStringW` returns the name as UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value::string_from_wide_units;
/// What:
///     `windows::Win32::Security::Cryptography::{ CERT_CONTEXT, CERT_NAME_ATTR_TYPE, CertGetNameStringW }`
///     read one attribute of a certificate name.
/// Why:
///     The signer certificate holds the organization and common name attributes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to certificate name lookup.
/// ```
use windows::Win32::Security::Cryptography::{
    CERT_CONTEXT,
    CERT_NAME_ATTR_TYPE,
    CertGetNameStringW,
};

/// What:
///     `certificate_name_attribute` reads one name attribute of a signer certificate as trimmed text.
///     `oid` is the attribute's object identifier text.
/// Why:
///     The company is the organization attribute when present,
///     and the common name otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function certificateNameAttribute(cert: CertContext, oid: string): string | undefined
/// ```
pub(crate) fn certificate_name_attribute(
    cert_context: *const CERT_CONTEXT,
    oid: *const u8,
) -> Option<String> {
    let oid_pointer: *const core::ffi::c_void = oid.cast();
    // SAFETY: the certificate context is live and the OID pointer is a static string.
    let needed = unsafe {
        CertGetNameStringW(
            cert_context,
            CERT_NAME_ATTR_TYPE,
            0,
            Some(oid_pointer),
            None,
        )
    };
    if needed <= 1 {
        return None;
    }
    // `vec![0u16; needed]` allocates room for the name and its terminating zero unit.
    let mut buffer: Vec<u16> = vec![0u16; needed as usize];
    // SAFETY: the buffer has `needed` units and the certificate context is live.
    let written = unsafe {
        CertGetNameStringW(
            cert_context,
            CERT_NAME_ATTR_TYPE,
            0,
            Some(oid_pointer),
            Some(buffer.as_mut_slice()),
        )
    };
    if written == 0 {
        return None;
    }
    // `saturating_sub(1)` removes the terminating zero unit Windows counted in `written`.
    let end: usize = (written as usize).saturating_sub(1);
    let name: String = string_from_wide_units(&buffer[..end]);
    let trimmed: &str = name.trim();
    if trimmed.is_empty() {
        return None;
    }
    return Some(trimmed.to_string());
}
