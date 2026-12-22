//! Enumerating `INetFwRules`.
//!
//! This is its own file because the `windows` crate ships no `Iterator` impl for
//! COM collections (windows-rs#2260),
//! so reading the rule list means driving
//! `IEnumVARIANT` by hand — the same four-step dance Microsoft's own C++ sample
//! does:
//! `_NewEnum` -> `QueryInterface(IEnumVARIANT)` -> `Next` -> coerce the
//! `VARIANT` to `IDispatch` -> `QueryInterface(INetFwRule)`.
//!
//! Two traps are worth naming up front:
//!
//! * `IEnumVARIANT` is in `Win32::System::Ole`,
//!   not `Win32::System::Com`.
//! * `Next` returns a bare `HRESULT`,
//!   not a `Result`.
//!   It yields `S_FALSE` (a
//!   *success* code) when it runs short,
//!   so `hr.is_ok()` is true at the end of
//!   the collection and cannot be the loop's exit condition.

use windows::Win32::Foundation::S_OK;
use windows::Win32::NetworkManagement::WindowsFirewall::INetFwRule;
use windows::Win32::System::Ole::IEnumVARIANT;
use windows::Win32::System::Variant::VARIANT;
use windows::core::{
    IUnknown,
    Interface,
};

use crate::backend_com::{
    ComFirewall,
    com_err,
};
use crate::backend_com_properties::read_rule;
use crate::error::{
    Result,
    WfwcError,
};
use crate::model::Rule;

/// Read every rule in the local policy store.
///
/// Returns rules in the order the firewall yields them,
/// which is not documented
/// to be stable — callers that care about order must sort.
pub(crate) fn enumerate(firewall: &ComFirewall) -> Result<Vec<Rule>> {
    return Ok(objects(firewall)?
        .into_iter()
        .map(|(_, rule)| return rule)
        .collect());
}

/// Every rule with the COM object it was read from,
/// so one of several same-named rules can be changed.
pub(crate) fn objects(firewall: &ComFirewall) -> Result<Vec<(INetFwRule, Rule)>> {
    let rules = firewall.rules()?;

    // Count() is advisory: it is read before iteration and the collection can
    // change underneath us. Used only to size the Vec, never as a loop bound.
    let hint = unsafe { rules.Count() }.unwrap_or(0).max(0) as usize;
    let mut out = Vec::with_capacity(hint);

    // Step 1: the collection's enumerator, as IUnknown.
    let unk: IUnknown =
        unsafe { rules._NewEnum() }.map_err(|e| return com_err("INetFwRules::_NewEnum", &e))?;

    // Step 2: QueryInterface it to IEnumVARIANT. `cast` is windows-rs's safe
    // wrapper over QueryInterface — it AddRefs on success and returns a typed
    // handle, so there is no manual refcounting to get wrong here.
    let en: IEnumVARIANT = unk
        .cast()
        .map_err(|e| return com_err("QueryInterface(IEnumVARIANT)", &e))?;

    // Step 3: pull one at a time. Batching would mean a fixed-size VARIANT array
    // and tracking the fetched count against it; at ~500 rules the extra COM
    // round-trips are not worth that complexity.
    loop {
        // A fresh VARIANT each iteration. `Next` writes into it and transfers
        // ownership of whatever it contains to us; VARIANT's Drop calls
        // VariantClear, so the contained IDispatch is released when this goes
        // out of scope at the end of the iteration.
        let mut item = [VARIANT::default()];
        let mut fetched: u32 = 0;

        let hr = unsafe { en.Next(&mut item, &mut fetched) };

        // S_FALSE (1) means "fewer than requested" i.e. end of collection, and
        // it is a SUCCESS code — `hr.is_ok()` would be true here. Comparing
        // against S_OK explicitly is the only correct exit test.
        if hr != S_OK || fetched == 0 {
            // A genuine failure (negative HRESULT) is worth surfacing; a clean
            // S_FALSE is just the end.
            if hr.is_err() {
                return Err(WfwcError::Com {
                    operation: "IEnumVARIANT::Next".into(),
                    hresult: hr.0,
                    message: "enumerating firewall rules failed".into(),
                });
            }
            break;
        }

        // Step 4: VARIANT -> IDispatch -> INetFwRule. windows-rs provides
        // TryFrom<&VARIANT> for IDispatch, which handles the VT_DISPATCH check
        // and the union access, so we never touch VARIANT's `Anonymous` field.
        let disp = windows::Win32::System::Com::IDispatch::try_from(&item[0])
            .map_err(|e| return com_err("VARIANT -> IDispatch", &e))?;
        let rule: INetFwRule = disp
            .cast()
            .map_err(|e| return com_err("QueryInterface(INetFwRule)", &e))?;

        let read = read_rule(&rule)?;
        out.push((rule, read));
    }

    return Ok(out);
}
