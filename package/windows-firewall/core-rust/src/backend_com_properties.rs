//! Reading and writing every property of one `INetFwRule`.

/// What:
///     `use windows::Win32::NetworkManagement::WindowsFirewall::{ INetFwRule, INetFwRule2, INetFwRule3, NET_FW_ACTION, NET_FW_RULE_DIRECTION, };` imports `INetFwRule`,
///     `INetFwRule2`,
///     `INetFwRule3`,
///     `NET_FW_ACTION`,
///     `NET_FW_RULE_DIRECTION` from Microsoft's official `windows` crate binding for `windows::Win32::NetworkManagement::WindowsFirewall`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `INetFwRule`,
///     `INetFwRule2`,
///     `INetFwRule3`,
///     `NET_FW_ACTION`,
///     `NET_FW_RULE_DIRECTION` for its job:
///     Reading and writing every property of one `INetFwRule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwRule,
    INetFwRule2,
    INetFwRule3,
    NET_FW_ACTION,
    NET_FW_RULE_DIRECTION,
};
/// What:
///     `use windows::Win32::System::Com::SAFEARRAY;` imports `SAFEARRAY` from Microsoft's official `windows` crate binding for `windows::Win32::System::Com::SAFEARRAY`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `SAFEARRAY` for its job:
///     Reading and writing every property of one `INetFwRule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::System::Com::SAFEARRAY;
/// What:
///     `use windows::Win32::System::Ole::{ SafeArrayGetElement, SafeArrayGetLBound, SafeArrayGetUBound, };` imports `SafeArrayGetElement`,
///     `SafeArrayGetLBound`,
///     `SafeArrayGetUBound` from Microsoft's official `windows` crate binding for `windows::Win32::System::Ole`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `SafeArrayGetElement`,
///     `SafeArrayGetLBound`,
///     `SafeArrayGetUBound` for its job:
///     Reading and writing every property of one `INetFwRule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::System::Ole::{
    SafeArrayGetElement,
    SafeArrayGetLBound,
    SafeArrayGetUBound,
};
/// What:
///     `use windows::Win32::System::Variant::{ VARIANT, VT_ARRAY, VT_BSTR, VT_VARIANT, };` imports `VARIANT`,
///     `VT_ARRAY`,
///     `VT_BSTR`,
///     `VT_VARIANT` from Microsoft's official `windows` crate binding for `windows::Win32::System::Variant`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `VARIANT`,
///     `VT_ARRAY`,
///     `VT_BSTR`,
///     `VT_VARIANT` for its job:
///     Reading and writing every property of one `INetFwRule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::System::Variant::{
    VARIANT,
    VT_ARRAY,
    VT_BSTR,
    VT_VARIANT,
};
/// What:
///     `use windows::core::{ BSTR, Interface, };` imports `BSTR`,
///     `Interface` from Microsoft's official `windows` crate binding for `windows::core`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `BSTR`,
///     `Interface` for its job:
///     Reading and writing every property of one `INetFwRule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::core::{
    BSTR,
    Interface,
};

/// What:
///     `use crate::backend::NewRule;` imports `NewRule` from the sibling module `crate::backend::NewRule` inside this crate.
/// Why:
///     This file needs `NewRule` for its job:
///     Reading and writing every property of one `INetFwRule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NewRule } from './backend';
/// ```
use crate::backend::NewRule;
/// What:
///     `use crate::backend_com::{ com_err, opt_string, vbool, vbool_to_bool, };` imports `com_err`,
///     `opt_string`,
///     `vbool`,
///     `vbool_to_bool` from the sibling module `crate::backend_com` inside this crate.
/// Why:
///     This file needs `com_err`,
///     `opt_string`,
///     `vbool`,
///     `vbool_to_bool` for its job:
///     Reading and writing every property of one `INetFwRule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { com_err, opt_string, vbool, vbool_to_bool } from './backend_com';
/// ```
use crate::backend_com::{
    com_err,
    opt_string,
    vbool,
    vbool_to_bool,
};
/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     Reading and writing every property of one `INetFwRule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};
/// What:
///     `use crate::model::{ Action, Direction, PROTOCOL_ANY, Profiles, Rule, RuleDetail, };` imports `Action`,
///     `Direction`,
///     `PROTOCOL_ANY`,
///     `Profiles`,
///     `Rule`,
///     `RuleDetail` from the sibling module `crate::model` inside this crate.
/// Why:
///     This file needs `Action`,
///     `Direction`,
///     `PROTOCOL_ANY`,
///     `Profiles`,
///     `Rule`,
///     `RuleDetail` for its job:
///     Reading and writing every property of one `INetFwRule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, PROTOCOL_ANY, Profiles, Rule, RuleDetail } from './model';
/// ```
use crate::model::{
    Action,
    Direction,
    PROTOCOL_ANY,
    Profiles,
    Rule,
    RuleDetail,
};

/// An optional text property as a plain `String`,
/// empty when unset or unreadable.
fn text(value: windows::core::Result<BSTR>) -> String {
    return value
        .map(|b| return b.display().to_string())
        .unwrap_or_default();
}

/// Copy one rule's properties into the plain-data [`Rule`].
pub(crate) fn read_rule(r: &INetFwRule) -> Result<Rule> {
    // SAFETY: every call below is a property getter on a live interface.
    unsafe {
        let name = r
            .Name()
            .map_err(|e| return com_err("INetFwRule::Name", &e))?
            .display()
            .to_string();
        let dir_raw = r
            .Direction()
            .map_err(|e| return com_err("INetFwRule::Direction", &e))?;
        let act_raw = r
            .Action()
            .map_err(|e| return com_err("INetFwRule::Action", &e))?;
        let direction = Direction::from_com(dir_raw.0).ok_or_else(|| {
            return WfwcError::Malformed {
                what: "rule direction".into(),
                detail: format!("rule {name:?} reported direction {}", dir_raw.0),
            };
        })?;
        let action = Action::from_com(act_raw.0).ok_or_else(|| {
            return WfwcError::Malformed {
                what: "rule action".into(),
                detail: format!("rule {name:?} reported action {}", act_raw.0),
            };
        })?;
        let two = r.cast::<INetFwRule2>().ok();
        let three = r.cast::<INetFwRule3>().ok();
        let detail = RuleDetail {
            protocol: r.Protocol().unwrap_or(PROTOCOL_ANY),
            local_ports: text(r.LocalPorts()),
            remote_ports: text(r.RemotePorts()),
            local_addresses: text(r.LocalAddresses()),
            remote_addresses: text(r.RemoteAddresses()),
            icmp: text(r.IcmpTypesAndCodes()),
            interface_types: text(r.InterfaceTypes()),
            interfaces: r
                .Interfaces()
                .map(|v| return string_array(&v))
                .unwrap_or_default(),
            edge_traversal: r.EdgeTraversal().map(vbool_to_bool).unwrap_or(false),
            edge_traversal_options: two
                .as_ref()
                .and_then(|t| return t.EdgeTraversalOptions().ok())
                .unwrap_or(0),
            package_id: three
                .as_ref()
                .map(|t| return text(t.LocalAppPackageId()))
                .unwrap_or_default(),
            user_owner: three
                .as_ref()
                .map(|t| return text(t.LocalUserOwner()))
                .unwrap_or_default(),
            user_authorized: three
                .as_ref()
                .map(|t| return text(t.LocalUserAuthorizedList()))
                .unwrap_or_default(),
            remote_users_authorized: three
                .as_ref()
                .map(|t| return text(t.RemoteUserAuthorizedList()))
                .unwrap_or_default(),
            remote_machines_authorized: three
                .as_ref()
                .map(|t| return text(t.RemoteMachineAuthorizedList()))
                .unwrap_or_default(),
            secure_flags: three
                .as_ref()
                .and_then(|t| return t.SecureFlags().ok())
                .unwrap_or(0),
        };
        return Ok(Rule {
            id: None,
            name,
            description: text(r.Description()),
            grouping: text(r.Grouping()),
            program: r.ApplicationName().ok().and_then(opt_string),
            service: r.ServiceName().ok().and_then(opt_string),
            direction,
            action,
            profiles: Profiles(
                r.Profiles()
                    .map_err(|e| return com_err("INetFwRule::Profiles", &e))?,
            ),
            enabled: vbool_to_bool(
                r.Enabled()
                    .map_err(|e| return com_err("INetFwRule::Enabled", &e))?,
            ),
            detail,
        });
    }
}

/// The adapter names held in the `Interfaces` variant,
/// which is an array of text variants.
fn string_array(value: &VARIANT) -> Vec<String> {
    let mut names = Vec::new();
    // SAFETY: the union is only read as an array after its type tag says it is one.
    unsafe {
        let header = &value.Anonymous.Anonymous;
        if header.vt.0 != (VT_ARRAY.0 | VT_VARIANT.0) {
            return names;
        }
        let array: *mut SAFEARRAY = header.Anonymous.parray;
        let (Ok(low), Ok(high)) = (SafeArrayGetLBound(array, 1), SafeArrayGetUBound(array, 1))
        else {
            return names;
        };
        for index in low..=high {
            let mut item = VARIANT::default();
            if SafeArrayGetElement(array, &index, (&raw mut item).cast()).is_ok() {
                let element = &item.Anonymous.Anonymous;
                if element.vt == VT_BSTR {
                    names.push(element.Anonymous.bstrVal.display().to_string());
                }
            }
        }
    }
    return names;
}

/// Set every property of a freshly created rule object.
///
/// The firewall validates on every property set,
/// so the order matters:
/// protocol before ports,
/// and ports before anything that depends on them.
pub(crate) fn write_rule(
    rule: &INetFwRule,
    new: &NewRule,
) -> Result<()> {
    let detail = &new.detail;
    // SAFETY: every call below is a property setter on a live interface.
    unsafe {
        rule.SetName(&BSTR::from(new.name.as_str()))
            .map_err(|e| return com_err("INetFwRule::SetName", &e))?;
        rule.SetDescription(&BSTR::from(new.description.as_str()))
            .map_err(|e| return com_err("INetFwRule::SetDescription", &e))?;
        rule.SetGrouping(&BSTR::from(new.grouping.as_str()))
            .map_err(|e| return com_err("INetFwRule::SetGrouping", &e))?;
        if let Some(p) = &new.program {
            rule.SetApplicationName(&BSTR::from(p.as_str()))
                .map_err(|e| return com_err("INetFwRule::SetApplicationName", &e))?;
        }
        if let Some(s) = &new.service {
            rule.SetServiceName(&BSTR::from(s.as_str()))
                .map_err(|e| return com_err("INetFwRule::SetServiceName", &e))?;
        }
        if detail.protocol != PROTOCOL_ANY {
            rule.SetProtocol(detail.protocol)
                .map_err(|e| return com_err("INetFwRule::SetProtocol", &e))?;
        }
        if !detail.local_ports.is_empty() {
            rule.SetLocalPorts(&BSTR::from(detail.local_ports.as_str()))
                .map_err(|e| return com_err("INetFwRule::SetLocalPorts", &e))?;
        }
        if !detail.remote_ports.is_empty() {
            rule.SetRemotePorts(&BSTR::from(detail.remote_ports.as_str()))
                .map_err(|e| return com_err("INetFwRule::SetRemotePorts", &e))?;
        }
        if !detail.local_addresses.is_empty() {
            rule.SetLocalAddresses(&BSTR::from(detail.local_addresses.as_str()))
                .map_err(|e| return com_err("INetFwRule::SetLocalAddresses", &e))?;
        }
        if !detail.remote_addresses.is_empty() {
            rule.SetRemoteAddresses(&BSTR::from(detail.remote_addresses.as_str()))
                .map_err(|e| return com_err("INetFwRule::SetRemoteAddresses", &e))?;
        }
        if !detail.icmp.is_empty() {
            rule.SetIcmpTypesAndCodes(&BSTR::from(detail.icmp.as_str()))
                .map_err(|e| return com_err("INetFwRule::SetIcmpTypesAndCodes", &e))?;
        }
        if !detail.interface_types.is_empty() {
            rule.SetInterfaceTypes(&BSTR::from(detail.interface_types.as_str()))
                .map_err(|e| return com_err("INetFwRule::SetInterfaceTypes", &e))?;
        }
        rule.SetDirection(NET_FW_RULE_DIRECTION(new.direction.as_com()))
            .map_err(|e| return com_err("INetFwRule::SetDirection", &e))?;
        rule.SetAction(NET_FW_ACTION(new.action.as_com()))
            .map_err(|e| return com_err("INetFwRule::SetAction", &e))?;
        rule.SetProfiles(new.profiles.0)
            .map_err(|e| return com_err("INetFwRule::SetProfiles", &e))?;
        rule.SetEnabled(vbool(new.enabled))
            .map_err(|e| return com_err("INetFwRule::SetEnabled", &e))?;
        if detail.edge_traversal {
            rule.SetEdgeTraversal(vbool(true))
                .map_err(|e| return com_err("INetFwRule::SetEdgeTraversal", &e))?;
        }
        if detail.edge_traversal_options != 0
            && let Ok(two) = rule.cast::<INetFwRule2>()
        {
            two.SetEdgeTraversalOptions(detail.edge_traversal_options)
                .map_err(|e| return com_err("INetFwRule2::SetEdgeTraversalOptions", &e))?;
        }
        write_rule_accounts(rule, detail)?;
    }
    return Ok(());
}

/// Set the store app and account restrictions,
/// which live on the newest rule interface.
fn write_rule_accounts(
    rule: &INetFwRule,
    detail: &RuleDetail,
) -> Result<()> {
    let Ok(three) = rule.cast::<INetFwRule3>() else {
        return Ok(());
    };
    // SAFETY: property setters on a live interface.
    unsafe {
        if !detail.package_id.is_empty() {
            three
                .SetLocalAppPackageId(&BSTR::from(detail.package_id.as_str()))
                .map_err(|e| return com_err("INetFwRule3::SetLocalAppPackageId", &e))?;
        }
        if !detail.user_owner.is_empty() {
            three
                .SetLocalUserOwner(&BSTR::from(detail.user_owner.as_str()))
                .map_err(|e| return com_err("INetFwRule3::SetLocalUserOwner", &e))?;
        }
        if !detail.user_authorized.is_empty() {
            three
                .SetLocalUserAuthorizedList(&BSTR::from(detail.user_authorized.as_str()))
                .map_err(|e| return com_err("INetFwRule3::SetLocalUserAuthorizedList", &e))?;
        }
        if !detail.remote_users_authorized.is_empty() {
            three
                .SetRemoteUserAuthorizedList(&BSTR::from(detail.remote_users_authorized.as_str()))
                .map_err(|e| return com_err("INetFwRule3::SetRemoteUserAuthorizedList", &e))?;
        }
        if !detail.remote_machines_authorized.is_empty() {
            three
                .SetRemoteMachineAuthorizedList(&BSTR::from(
                    detail.remote_machines_authorized.as_str(),
                ))
                .map_err(|e| return com_err("INetFwRule3::SetRemoteMachineAuthorizedList", &e))?;
        }
        if detail.secure_flags != 0 {
            three
                .SetSecureFlags(detail.secure_flags)
                .map_err(|e| return com_err("INetFwRule3::SetSecureFlags", &e))?;
        }
    }
    return Ok(());
}
