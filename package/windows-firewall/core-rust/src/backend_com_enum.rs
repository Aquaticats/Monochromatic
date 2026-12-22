//! Enumerating `INetFwRules`.
//!
//! This is its own file because the `windows` crate ships no `Iterator` impl for
//! COM collections (windows-rs#2260), so reading the rule list means driving
//! `IEnumVARIANT` by hand — the same four-step dance Microsoft's own C++ sample
//! does: `_NewEnum` -> `QueryInterface(IEnumVARIANT)` -> `Next` -> coerce the
//! `VARIANT` to `IDispatch` -> `QueryInterface(INetFwRule)`.
//!
//! Two traps are worth naming up front:
//!
//! * `IEnumVARIANT` is in `Win32::System::Ole`, not `Win32::System::Com`.
//! * `Next` returns a bare `HRESULT`, not a `Result`. It yields `S_FALSE` (a
//!   *success* code) when it runs short, so `hr.is_ok()` is true at the end of
//!   the collection and cannot be the loop's exit condition.

use windows::Win32::Foundation::S_OK;
use windows::Win32::NetworkManagement::WindowsFirewall::INetFwRule;
use windows::Win32::System::Ole::IEnumVARIANT;
use windows::Win32::System::Variant::VARIANT;
use windows::core::{IUnknown, Interface};

use crate::backend_com::{ComFirewall, com_err, opt_string, vbool_to_bool};
use crate::error::{Result, WfwcError};
use crate::model::{Action, Direction, Profiles, Rule};

/// Read every rule in the local policy store.
///
/// Returns rules in the order the firewall yields them, which is not documented
/// to be stable — callers that care about order must sort.
pub(crate) fn enumerate(firewall: &ComFirewall) -> Result<Vec<Rule>> {
    let rules = firewall.rules()?;

    // Count() is advisory: it is read before iteration and the collection can
    // change underneath us. Used only to size the Vec, never as a loop bound.
    let hint = unsafe { rules.Count() }.unwrap_or(0).max(0) as usize;
    let mut out = Vec::with_capacity(hint);

    // Step 1: the collection's enumerator, as IUnknown.
    let unk: IUnknown =
        unsafe { rules._NewEnum() }.map_err(|e| com_err("INetFwRules::_NewEnum", &e))?;

    // Step 2: QueryInterface it to IEnumVARIANT. `cast` is windows-rs's safe
    // wrapper over QueryInterface — it AddRefs on success and returns a typed
    // handle, so there is no manual refcounting to get wrong here.
    let en: IEnumVARIANT = unk
        .cast()
        .map_err(|e| com_err("QueryInterface(IEnumVARIANT)", &e))?;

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
            .map_err(|e| com_err("VARIANT -> IDispatch", &e))?;
        let rule: INetFwRule = disp
            .cast()
            .map_err(|e| com_err("QueryInterface(INetFwRule)", &e))?;

        out.push(read_rule(&rule)?);
    }

    Ok(out)
}

/// Copy one `INetFwRule`'s properties into our plain-data [`Rule`].
///
/// Every getter is a COM call that can fail independently, so this is verbose by
/// necessity. Note that it reads only the properties wfwc models — ports,
/// protocols, and address lists are deliberately ignored, because wfwc never
/// writes them and never diffs on them.
fn read_rule(r: &INetFwRule) -> Result<Rule> {
    let name = unsafe { r.Name() }
        .map_err(|e| com_err("INetFwRule::Name", &e))?
        .display()
        .to_string();

    // Description and Grouping are optional in the API and commonly empty on
    // third-party rules, so an empty BSTR is normal, not an error.
    let description = unsafe { r.Description() }
        .map(|b| b.display().to_string())
        .unwrap_or_default();
    let grouping = unsafe { r.Grouping() }
        .map(|b| b.display().to_string())
        .unwrap_or_default();

    let program = unsafe { r.ApplicationName() }.ok().and_then(opt_string);
    let service = unsafe { r.ServiceName() }.ok().and_then(opt_string);

    let dir_raw = unsafe { r.Direction() }.map_err(|e| com_err("INetFwRule::Direction", &e))?;
    let act_raw = unsafe { r.Action() }.map_err(|e| com_err("INetFwRule::Action", &e))?;
    let profiles = unsafe { r.Profiles() }.map_err(|e| com_err("INetFwRule::Profiles", &e))?;
    let enabled = unsafe { r.Enabled() }.map_err(|e| com_err("INetFwRule::Enabled", &e))?;

    // A rule whose direction or action we cannot interpret is a hard error
    // rather than a skipped entry: silently dropping rules from `rule list`
    // would make the count disagree with `wf.msc` for no visible reason.
    let direction = Direction::from_com(dir_raw.0).ok_or_else(|| WfwcError::Malformed {
        what: "rule direction".into(),
        detail: format!("rule {name:?} reported NET_FW_RULE_DIRECTION {}", dir_raw.0),
    })?;
    let action = Action::from_com(act_raw.0).ok_or_else(|| WfwcError::Malformed {
        what: "rule action".into(),
        detail: format!("rule {name:?} reported NET_FW_ACTION {}", act_raw.0),
    })?;

    Ok(Rule {
        // Identity is decoded from the name by `identity.rs`, not here — this
        // module's job is a faithful transcription of what COM reported.
        id: None,
        name,
        description,
        grouping,
        program,
        service,
        direction,
        action,
        profiles: Profiles(profiles),
        enabled: vbool_to_bool(enabled),
    })
}
