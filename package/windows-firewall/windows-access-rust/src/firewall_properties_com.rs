//! What:
//!     Reading and writing every property of one `INetFwRule` COM object.
//! Why:
//!     The plain `FirewallRule` holds every property,
//!     so reading one rule and writing one back uses these two functions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readRuleObject(rule: INetFwRule): FirewallRule
//! export function writeRuleProperties(rule: INetFwRule, wanted: FirewallRule): void
//! ```

/// What:
///     `crate::com::{ bool_from_vbool, bstr_text, vbool, windows_error }` convert COM values and errors.
/// Why:
///     Property getters return BSTRs and VARIANT_BOOLs,
///     and failures keep Windows' message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { boolFromVbool, bstrText, vbool, windowsError } from './com.ts';
/// ```
use crate::com::{
    bool_from_vbool,
    bstr_text,
    vbool,
    windows_error,
};
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     Each property getter or setter can fail with Windows' own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::firewall_rule::{ FirewallRule, PROTOCOL_ANY, networks_profile_mask }` are the plain rule,
///     its protocol sentinel and its profile mask helper.
/// Why:
///     The COM properties are copied to and from these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, PROTOCOL_ANY, networksProfileMask } from './firewall_rule.ts';
/// ```
use crate::firewall_interfaces_com::{
    interfaces_from_variant,
    set_interfaces,
    write_account_properties,
};
/// What:
///     `crate::firewall_rule::{ FirewallRule, PROTOCOL_ANY, networks_profile_mask }` are the plain rule,
///     its protocol sentinel and its profile mask helper.
/// Why:
///     The COM properties are copied to and from these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, PROTOCOL_ANY, networksProfileMask } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::{
    FirewallRule,
    PROTOCOL_ANY,
    networks_profile_mask,
};
/// What:
///     `wfwc_rule_core::{ Action, Direction }` are the rule core's action and direction values.
/// Why:
///     Windows reports numeric direction and action values that become these enum cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
};
/// What:
///     `windows::Win32::Foundation::VARIANT_BOOL` is the OLE boolean COM properties take.
/// Why:
///     Enabled and edge traversal are `VARIANT_BOOL` properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to the Win32 VARIANT_BOOL type.
/// ```
/// What:
///     `windows::Win32::NetworkManagement::WindowsFirewall::{ INetFwRule, INetFwRule2, INetFwRule3, NET_FW_ACTION, NET_FW_ACTION_ALLOW, NET_FW_ACTION_BLOCK, NET_FW_RULE_DIRECTION, NET_FW_RULE_DIR_IN, NET_FW_RULE_DIR_OUT }`
///     are the rule interface and its enum constants.
/// Why:
///     Every property getter and setter lives on the rule interface or its newer versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the Windows Firewall automation interfaces.
/// ```
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwRule,
    INetFwRule2,
    INetFwRule3,
    NET_FW_ACTION,
    NET_FW_ACTION_ALLOW,
    NET_FW_ACTION_BLOCK,
    NET_FW_RULE_DIR_IN,
    NET_FW_RULE_DIR_OUT,
    NET_FW_RULE_DIRECTION,
};
/// What:
///     `windows::Win32::System::Variant::VARIANT` carries the Interfaces safe array out of the getter.
/// Why:
///     `INetFwRule.Interfaces` returns one variant that the interface helper reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to the OLE VARIANT union.
/// ```
use windows::Win32::System::Variant::VARIANT;
/// What:
///     `windows::core::{ BSTR, HSTRING, Interface, PCWSTR }` own and lend COM strings and query newer rule interfaces.
/// Why:
///     Property setters take BSTRs,
///     interface casts borrow the interface trait,
///     and string arrays need PCWSTRs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI string and interface helpers.
/// ```
use windows::core::{
    BSTR,
    Interface,
};

/// What:
///     `read_text_property` runs one BSTR getter and copies its text into an owned `String`.
///     `windows::core::Result<BSTR>` is the getter's result;
///     its sibling `BSTR` would lose the failure code.
/// Why:
///     Every string getter needs the same error mapping and text copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTextProperty(operation: string, value: BSTR): string
/// ```
fn read_text_property(
    operation: &str,
    value: windows::core::Result<BSTR>,
) -> Result<String, AccessError> {
    // `.map_err` keeps Windows' message and operation for the caller.
    let text: BSTR = value.map_err(|error| return windows_error(operation, &error))?;
    return Ok(bstr_text(&text));
}

/// What:
///     `read_rule_object` copies every property of one COM rule object into `FirewallRule`.
///     `&INetFwRule` lends the COM object without taking ownership.
/// Why:
///     Reading all rules lets wfwc tell its own rules from others and restore a deleted one exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRuleObject(rule: INetFwRule): FirewallRule
/// ```
pub(crate) fn read_rule_object(rule: &INetFwRule) -> Result<FirewallRule, AccessError> {
    // SAFETY: every call is a property getter on this live COM interface.
    let name: String = read_text_property("INetFwRule::Name", unsafe { rule.Name() })?;
    let description: String =
        read_text_property("INetFwRule::Description", unsafe { rule.Description() })?;
    let grouping: String = read_text_property("INetFwRule::Grouping", unsafe { rule.Grouping() })?;
    let application_name: String = read_text_property("INetFwRule::ApplicationName", unsafe {
        rule.ApplicationName()
    })?;
    let service_name: String =
        read_text_property("INetFwRule::ServiceName", unsafe { rule.ServiceName() })?;
    let protocol: i32 = unsafe { rule.Protocol() }
        .map_err(|error| return windows_error("INetFwRule::Protocol", &error))?;
    // `normalize_port_limit` turns Windows' any-port marker into the empty text a fresh rule has.
    let local_ports: String =
        normalize_port_limit(read_text_property("INetFwRule::LocalPorts", unsafe {
            rule.LocalPorts()
        })?);
    let remote_ports: String =
        normalize_port_limit(read_text_property("INetFwRule::RemotePorts", unsafe {
            rule.RemotePorts()
        })?);
    let local_addresses: String = read_text_property("INetFwRule::LocalAddresses", unsafe {
        rule.LocalAddresses()
    })?;
    // Windows may return an address in another spelling; `canonical_address` gives the spelling written.
    let remote_addresses: String = crate::firewall_address::canonical_address(
        read_text_property("INetFwRule::RemoteAddresses", unsafe {
            rule.RemoteAddresses()
        })?
        .as_str(),
    );
    let icmp_types_and_codes: String =
        read_text_property("INetFwRule::IcmpTypesAndCodes", unsafe {
            rule.IcmpTypesAndCodes()
        })?;
    let interface_types: String = read_text_property("INetFwRule::InterfaceTypes", unsafe {
        rule.InterfaceTypes()
    })?;
    let interfaces_variant: VARIANT = unsafe { rule.Interfaces() }
        .map_err(|error| return windows_error("INetFwRule::Interfaces", &error))?;
    let interfaces: Vec<String> = interfaces_from_variant(&interfaces_variant)?;
    let direction: Direction = direction_from_windows(
        unsafe { rule.Direction() }
            .map_err(|error| return windows_error("INetFwRule::Direction", &error))?,
    )?;
    let action: Action = action_from_windows(
        unsafe { rule.Action() }
            .map_err(|error| return windows_error("INetFwRule::Action", &error))?,
    )?;
    let profiles_mask: i32 = unsafe { rule.Profiles() }
        .map_err(|error| return windows_error("INetFwRule::Profiles", &error))?;
    let networks = crate::firewall_rule::networks_from_profile_mask(profiles_mask)
        .map_err(|error| return AccessError::new("INetFwRule::Profiles", error.to_string()))?;
    let enabled: bool = bool_from_vbool(
        unsafe { rule.Enabled() }
            .map_err(|error| return windows_error("INetFwRule::Enabled", &error))?,
    );
    let edge_traversal: bool = bool_from_vbool(
        unsafe { rule.EdgeTraversal() }
            .map_err(|error| return windows_error("INetFwRule::EdgeTraversal", &error))?,
    );
    let rule2: INetFwRule2 = rule
        .cast()
        .map_err(|error| return windows_error("QueryInterface(INetFwRule2)", &error))?;
    let edge_traversal_options: i32 = unsafe { rule2.EdgeTraversalOptions() }
        .map_err(|error| return windows_error("INetFwRule2::EdgeTraversalOptions", &error))?;
    let rule3: INetFwRule3 = rule
        .cast()
        .map_err(|error| return windows_error("QueryInterface(INetFwRule3)", &error))?;
    let package_id: String = read_text_property("INetFwRule3::LocalAppPackageId", unsafe {
        rule3.LocalAppPackageId()
    })?;
    let user_owner: String = read_text_property("INetFwRule3::LocalUserOwner", unsafe {
        rule3.LocalUserOwner()
    })?;
    let user_authorized: String =
        read_text_property("INetFwRule3::LocalUserAuthorizedList", unsafe {
            rule3.LocalUserAuthorizedList()
        })?;
    let remote_users_authorized: String =
        read_text_property("INetFwRule3::RemoteUserAuthorizedList", unsafe {
            rule3.RemoteUserAuthorizedList()
        })?;
    let remote_machines_authorized: String =
        read_text_property("INetFwRule3::RemoteMachineAuthorizedList", unsafe {
            rule3.RemoteMachineAuthorizedList()
        })?;
    let secure_flags: i32 = unsafe { rule3.SecureFlags() }
        .map_err(|error| return windows_error("INetFwRule3::SecureFlags", &error))?;
    // `interfaces_variant` drops at the end of this function and its VARIANT drop clears the COM array.
    return Ok(FirewallRule {
        name,
        description,
        grouping,
        application_name,
        service_name,
        protocol,
        local_ports,
        remote_ports,
        local_addresses,
        remote_addresses,
        icmp_types_and_codes,
        interface_types,
        interfaces,
        direction,
        action,
        networks,
        enabled,
        edge_traversal,
        edge_traversal_options,
        package_id,
        user_owner,
        user_authorized,
        remote_users_authorized,
        remote_machines_authorized,
        secure_flags,
    });
}

/// What:
///     `normalize_port_limit` turns Windows' `*` any-port marker into empty text.
/// Why:
///     Windows stores `*` after adding an empty port limit,
///     while a fresh rule and a translated `WindowsRule` hold no port limit as empty text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizePortLimit(text: string): string {
///   return text === "*" ? "" : text;
/// }
/// ```
fn normalize_port_limit(text: String) -> String {
    if text == "*" {
        return String::new();
    }
    return text;
}

/// What:
///     `direction_from_windows` maps Windows' numeric rule direction to `Direction`.
/// Why:
///     Windows reports 1 for incoming and 2 for outgoing,
///     while wfwc uses named cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directionFromWindows(value: number): Direction
/// ```
fn direction_from_windows(value: NET_FW_RULE_DIRECTION) -> Result<Direction, AccessError> {
    if value == NET_FW_RULE_DIR_IN {
        return Ok(Direction::Incoming);
    }
    if value == NET_FW_RULE_DIR_OUT {
        return Ok(Direction::Outgoing);
    }
    // `format!` names the reported number in the validation failure.
    return Err(AccessError::new(
        "reading a rule direction",
        format!("Windows reported direction value {}", value.0),
    ));
}

/// What:
///     `action_from_windows` maps Windows' numeric rule action to `Action`.
/// Why:
///     Windows reports 0 for block and 1 for allow,
///     while wfwc uses named cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function actionFromWindows(value: number): Action
/// ```
fn action_from_windows(value: NET_FW_ACTION) -> Result<Action, AccessError> {
    if value == NET_FW_ACTION_BLOCK {
        return Ok(Action::Block);
    }
    if value == NET_FW_ACTION_ALLOW {
        return Ok(Action::Allow);
    }
    // `format!` names the reported number in the validation failure.
    return Err(AccessError::new(
        "reading a rule action",
        format!("Windows reported action value {}", value.0),
    ));
}

/// What:
///     `write_rule_properties` sets every property of a fresh `INetFwRule` from `FirewallRule`.
///     `&FirewallRule` lends the wanted values without taking ownership.
/// Why:
///     Adding a rule and putting a deleted rule back use the same property writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRuleProperties(rule: INetFwRule, wanted: FirewallRule): void
/// ```
pub(crate) fn write_rule_properties(
    rule: &INetFwRule,
    wanted: &FirewallRule,
) -> Result<(), AccessError> {
    let name: BSTR = BSTR::from(wanted.name.as_str());
    let description: BSTR = BSTR::from(wanted.description.as_str());
    let grouping: BSTR = BSTR::from(wanted.grouping.as_str());
    // SAFETY: every call is a property setter on this fresh live COM interface.
    unsafe { rule.SetName(&name) }
        .map_err(|error| return windows_error("INetFwRule::SetName", &error))?;
    unsafe { rule.SetDescription(&description) }
        .map_err(|error| return windows_error("INetFwRule::SetDescription", &error))?;
    unsafe { rule.SetGrouping(&grouping) }
        .map_err(|error| return windows_error("INetFwRule::SetGrouping", &error))?;
    if !wanted.application_name.is_empty() {
        let application: BSTR = BSTR::from(wanted.application_name.as_str());
        unsafe { rule.SetApplicationName(&application) }
            .map_err(|error| return windows_error("INetFwRule::SetApplicationName", &error))?;
    }
    if !wanted.service_name.is_empty() {
        let service: BSTR = BSTR::from(wanted.service_name.as_str());
        unsafe { rule.SetServiceName(&service) }
            .map_err(|error| return windows_error("INetFwRule::SetServiceName", &error))?;
    }
    if wanted.protocol != PROTOCOL_ANY {
        unsafe { rule.SetProtocol(wanted.protocol) }
            .map_err(|error| return windows_error("INetFwRule::SetProtocol", &error))?;
    }
    if !wanted.local_ports.is_empty() {
        let value: BSTR = BSTR::from(wanted.local_ports.as_str());
        unsafe { rule.SetLocalPorts(&value) }
            .map_err(|error| return windows_error("INetFwRule::SetLocalPorts", &error))?;
    }
    if !wanted.remote_ports.is_empty() {
        let value: BSTR = BSTR::from(wanted.remote_ports.as_str());
        unsafe { rule.SetRemotePorts(&value) }
            .map_err(|error| return windows_error("INetFwRule::SetRemotePorts", &error))?;
    }
    if !wanted.local_addresses.is_empty() {
        let value: BSTR = BSTR::from(wanted.local_addresses.as_str());
        unsafe { rule.SetLocalAddresses(&value) }
            .map_err(|error| return windows_error("INetFwRule::SetLocalAddresses", &error))?;
    }
    if !wanted.remote_addresses.is_empty() {
        let value: BSTR = BSTR::from(wanted.remote_addresses.as_str());
        unsafe { rule.SetRemoteAddresses(&value) }
            .map_err(|error| return windows_error("INetFwRule::SetRemoteAddresses", &error))?;
    }
    if !wanted.icmp_types_and_codes.is_empty() {
        let value: BSTR = BSTR::from(wanted.icmp_types_and_codes.as_str());
        unsafe { rule.SetIcmpTypesAndCodes(&value) }
            .map_err(|error| return windows_error("INetFwRule::SetIcmpTypesAndCodes", &error))?;
    }
    if !wanted.interface_types.is_empty() {
        let value: BSTR = BSTR::from(wanted.interface_types.as_str());
        unsafe { rule.SetInterfaceTypes(&value) }
            .map_err(|error| return windows_error("INetFwRule::SetInterfaceTypes", &error))?;
    }
    set_interfaces(rule, wanted.interfaces.as_slice())?;
    let direction: NET_FW_RULE_DIRECTION = match wanted.direction {
        Direction::Incoming => NET_FW_RULE_DIR_IN,
        Direction::Outgoing => NET_FW_RULE_DIR_OUT,
    };
    let action: NET_FW_ACTION = match wanted.action {
        Action::Allow => NET_FW_ACTION_ALLOW,
        Action::Block => NET_FW_ACTION_BLOCK,
    };
    unsafe { rule.SetDirection(direction) }
        .map_err(|error| return windows_error("INetFwRule::SetDirection", &error))?;
    unsafe { rule.SetAction(action) }
        .map_err(|error| return windows_error("INetFwRule::SetAction", &error))?;
    let profiles: i32 = networks_profile_mask(wanted.networks);
    unsafe { rule.SetProfiles(profiles) }
        .map_err(|error| return windows_error("INetFwRule::SetProfiles", &error))?;
    unsafe { rule.SetEnabled(vbool(wanted.enabled)) }
        .map_err(|error| return windows_error("INetFwRule::SetEnabled", &error))?;
    if wanted.edge_traversal {
        unsafe { rule.SetEdgeTraversal(vbool(true)) }
            .map_err(|error| return windows_error("INetFwRule::SetEdgeTraversal", &error))?;
    }
    let rule2: Result<INetFwRule2, _> = rule.cast();
    if wanted.edge_traversal_options != 0 {
        let two: INetFwRule2 =
            rule2.map_err(|error| return windows_error("QueryInterface(INetFwRule2)", &error))?;
        unsafe { two.SetEdgeTraversalOptions(wanted.edge_traversal_options) }.map_err(|error| {
            return windows_error("INetFwRule2::SetEdgeTraversalOptions", &error);
        })?;
    }
    let rule3: Result<INetFwRule3, _> = rule.cast();
    write_account_properties(rule3, wanted)?;
    return Ok(());
}
