//! What:
//!     Reading and writing named adapter interfaces and account restrictions on one rule object.
//! Why:
//!     `INetFwRule.Interfaces` is a variant safe array and account restrictions live on the newest rule interface,
//!     so both need more OLE plumbing than the plain properties.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function interfacesFromVariant(value: Variant): string[]
//! export function setInterfaces(rule: INetFwRule, names: string[]): void
//! export function writeAccountProperties(rule3: INetFwRule3, wanted: FirewallRule): void
//! ```

/// What:
///     `crate::com::{ bstr_text, windows_error }` copy COM text and map COM errors.
/// Why:
///     Adapter names are BSTRs and every failure keeps Windows' message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bstrText, windowsError } from './com.ts';
/// ```
use crate::com::{
    bstr_text,
    windows_error,
};
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     Each OLE call may fail with Windows' own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::firewall_rule::FirewallRule` is the plain rule whose restrictions are written.
/// Why:
///     Account restriction fields come from the plain firewall rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::FirewallRule;
/// What:
///     `windows::Win32::NetworkManagement::WindowsFirewall::{ INetFwRule, INetFwRule3 }`
///     are the rule interface and its newest version.
/// Why:
///     Interfaces live on `INetFwRule` and account restrictions live on `INetFwRule3`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the Windows Firewall automation interfaces.
/// ```
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwRule,
    INetFwRule3,
};
/// What:
///     `windows::Win32::System::Ole::{ SafeArrayCreateVector, SafeArrayGetElement, SafeArrayGetLBound, SafeArrayGetUBound, SafeArrayPutElement }`
///     build and read the entries of the array inside the Interfaces VARIANT.
/// Why:
///     `INetFwRule.Interfaces` takes and returns a safe array of BSTR variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to OLE safe-array accessors.
/// ```
use windows::Win32::System::Ole::{
    SafeArrayCreateVector,
    SafeArrayGetElement,
    SafeArrayGetLBound,
    SafeArrayGetUBound,
    SafeArrayPutElement,
};
/// What:
///     `windows::Win32::System::Variant::{ VARENUM, VARIANT, VT_ARRAY, VT_BSTR, VT_VARIANT }`
///     build and read the Interfaces VARIANT value.
/// Why:
///     `INetFwRule.SetInterfaces` takes a VARIANT array of strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to OLE VARIANT helpers.
/// ```
use windows::Win32::System::Variant::{
    VARENUM,
    VARIANT,
    VT_ARRAY,
    VT_BSTR,
    VT_VARIANT,
};
/// What:
///     `windows::core::BSTR` owns each adapter name put into the COM array.
/// Why:
///     A VARIANT text element holds a BSTR.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI COM string type.
/// ```
use windows::core::BSTR;

/// What:
///     `interfaces_from_variant` reads the string safe array inside the Interfaces VARIANT.
///     It returns an empty list when the property holds no array,
///     as a fresh rule does.
/// Why:
///     A rule limited to named adapters stores those names in this variant array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function interfacesFromVariant(value: Variant): string[]
/// ```
pub(crate) fn interfaces_from_variant(value: &VARIANT) -> Result<Vec<String>, AccessError> {
    // `VT_EMPTY` is what Windows returns when no adapter limit is set.
    let header = unsafe { &value.Anonymous.Anonymous };
    let expected: u16 = VT_ARRAY.0 | VT_VARIANT.0;
    if header.vt.0 != expected {
        return Ok(Vec::new());
    }
    // SAFETY: the type tag above says this union field holds a safe-array pointer.
    let array = unsafe { header.Anonymous.parray };
    if array.is_null() {
        return Ok(Vec::new());
    }
    let low: i32 = unsafe { SafeArrayGetLBound(array, 1) }
        .map_err(|error| return windows_error("SafeArrayGetLBound(Interfaces)", &error))?;
    let high: i32 = unsafe { SafeArrayGetUBound(array, 1) }
        .map_err(|error| return windows_error("SafeArrayGetUBound(Interfaces)", &error))?;
    // `Vec::new()` starts an empty owned list of adapter names.
    let mut names: Vec<String> = Vec::new();
    for index in low..=high {
        // `VARIANT::default()` starts an empty variant that `SafeArrayGetElement` fills.
        let mut element: VARIANT = VARIANT::default();
        // SAFETY: the array is live and `index` lies between its bounds.
        let fetched = unsafe { SafeArrayGetElement(array, &index, (&raw mut element).cast()) };
        fetched.map_err(|error| return windows_error("SafeArrayGetElement(Interfaces)", &error))?;
        // `element` drops at the end of the loop and its VARIANT drop clears the BSTR copy.
        let inner = unsafe { &element.Anonymous.Anonymous };
        if inner.vt == VT_BSTR {
            // `bstr_text` copies the adapter name into owned text.
            let name: String = bstr_text(unsafe { &inner.Anonymous.bstrVal });
            names.push(name);
        }
    }
    return Ok(names);
}

/// What:
///     `set_interfaces` writes named network adapters into a fresh rule's Interfaces property.
///     `&[String]` lends the adapter names;
///     an empty slice leaves the property unset.
/// Why:
///     A deleted rule limited to adapters must be put back with its adapters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setInterfaces(rule: INetFwRule, names: string[]): void
/// ```
pub(crate) fn set_interfaces(
    rule: &INetFwRule,
    names: &[String],
) -> Result<(), AccessError> {
    if names.is_empty() {
        return Ok(());
    }
    // `names.len()` fits Windows' array length; a larger list would refuse the conversion.
    let count: u32 = match u32::try_from(names.len()) {
        Ok(value) => value,
        Err(_) => {
            return Err(AccessError::new(
                "setting rule interfaces",
                "too many adapter names for one rule".to_string(),
            ));
        }
    };
    // SAFETY: creates one empty safe array of text variants for `count` names.
    let array = unsafe { SafeArrayCreateVector(VT_VARIANT, 0, count) };
    if array.is_null() {
        return Err(AccessError::new(
            "setting rule interfaces",
            "Windows returned no safe array".to_string(),
        ));
    }
    // `array_variant` owns the safe array and clears it when dropped.
    let mut array_variant: VARIANT = VARIANT::default();
    // SAFETY: the variant is empty and gets the array's type tag and pointer once.
    unsafe {
        let header = &mut array_variant.Anonymous.Anonymous;
        header.vt = VARENUM(VT_ARRAY.0 | VT_VARIANT.0);
        header.Anonymous.parray = array;
    }
    for (index, name) in names.iter().enumerate() {
        // `BSTR::from` copies the adapter name into a COM string for the element.
        let text: BSTR = BSTR::from(name.as_str());
        // `element` owns the BSTR and clears it when dropped; the array keeps its own copy.
        let mut element: VARIANT = VARIANT::default();
        // SAFETY: the variant is empty and gets the BSTR type tag and owned string once.
        unsafe {
            let header = &mut element.Anonymous.Anonymous;
            header.vt = VT_BSTR;
            header.Anonymous.bstrVal = std::mem::ManuallyDrop::new(text);
        }
        let position: i32 = i32::try_from(index).unwrap_or(i32::MAX);
        // SAFETY: `array` is live, `position` is within its bounds and `element` is initialised.
        let put = unsafe { SafeArrayPutElement(array, &position, (&raw const element).cast()) };
        put.map_err(|error| return windows_error("SafeArrayPutElement(Interfaces)", &error))?;
    }
    // SAFETY: property setter on a live COM interface; `array_variant` lives through the call.
    unsafe { rule.SetInterfaces(&array_variant) }
        .map_err(|error| return windows_error("INetFwRule::SetInterfaces", &error))?;
    return Ok(());
}

/// What:
///     `write_account_properties` sets the Store app and account restrictions on `INetFwRule3`
///     when each wanted value is non-empty or non-zero.
/// Why:
///     Those properties live only on the newest rule interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAccountProperties(rule3: Result<INetFwRule3, Error>, wanted: FirewallRule): void
/// ```
pub(crate) fn write_account_properties(
    rule3: Result<INetFwRule3, windows::core::Error>,
    wanted: &FirewallRule,
) -> Result<(), AccessError> {
    let three: INetFwRule3 =
        rule3.map_err(|error| return windows_error("QueryInterface(INetFwRule3)", &error))?;
    // SAFETY: every call below is a property setter on the live newest rule interface.
    unsafe {
        if !wanted.package_id.is_empty() {
            let value: BSTR = BSTR::from(wanted.package_id.as_str());
            three.SetLocalAppPackageId(&value).map_err(|error| {
                return windows_error("INetFwRule3::SetLocalAppPackageId", &error);
            })?;
        }
        if !wanted.user_owner.is_empty() {
            let value: BSTR = BSTR::from(wanted.user_owner.as_str());
            three
                .SetLocalUserOwner(&value)
                .map_err(|error| return windows_error("INetFwRule3::SetLocalUserOwner", &error))?;
        }
        if !wanted.user_authorized.is_empty() {
            let value: BSTR = BSTR::from(wanted.user_authorized.as_str());
            three.SetLocalUserAuthorizedList(&value).map_err(|error| {
                return windows_error("INetFwRule3::SetLocalUserAuthorizedList", &error);
            })?;
        }
        if !wanted.remote_users_authorized.is_empty() {
            let value: BSTR = BSTR::from(wanted.remote_users_authorized.as_str());
            three.SetRemoteUserAuthorizedList(&value).map_err(|error| {
                return windows_error("INetFwRule3::SetRemoteUserAuthorizedList", &error);
            })?;
        }
        if !wanted.remote_machines_authorized.is_empty() {
            let value: BSTR = BSTR::from(wanted.remote_machines_authorized.as_str());
            three
                .SetRemoteMachineAuthorizedList(&value)
                .map_err(|error| {
                    return windows_error("INetFwRule3::SetRemoteMachineAuthorizedList", &error);
                })?;
        }
        if wanted.secure_flags != 0 {
            three
                .SetSecureFlags(wanted.secure_flags)
                .map_err(|error| return windows_error("INetFwRule3::SetSecureFlags", &error))?;
        }
    }
    return Ok(());
}
