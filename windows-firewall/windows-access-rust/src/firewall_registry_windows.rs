//! What:
//!     Reading both Windows Firewall registry rule keys:
//!     the local rules and the policy rules of whoever manages the PC.
//! Why:
//!     The local COM store misses policy rules,
//!     and the event's `FilterOrigin` names a rule by its registry value name,
//!     so this reads the names and the policy rules without Windows in the parser.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readFirewallRegistry(): FirewallRegistry
//! ```

/// What:
///     `crate::blocking_rule_for_refusal::{BlockingRule, BlockingRuleName}` are the matcher's rule and name values.
/// Why:
///     This module returns policy rules and the registry-id to display-name map in those types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockingRule, BlockingRuleName } from './blocking_rule_for_refusal.ts';
/// ```
use crate::blocking_rule_for_refusal::{
    BlockingRule,
    BlockingRuleName,
};
/// What:
///     `crate::com::win32_error` turns a registry status into the crate's error value.
/// Why:
///     Registry calls return status numbers instead of a result type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { win32Error } from './com.ts';
/// ```
use crate::com::win32_error;
/// What:
///     `crate::error::AccessError` is the crate's one error value.
/// Why:
///     A failed registry read reports the operation and Windows' message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::firewall_rule::FirewallRule` is every property of one firewall rule as plain values.
/// Why:
///     The combined reader returns each local and policy rule in that plain shape with its policy flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from './firewall_rule.ts';
/// ```
/// What:
///     `crate::firewall_registry_rule` parses registry rule text
///     and `same_policy_rule` matches a local rule with its policy copy.
/// Why:
///     Policy rules are read from registry text and must not be listed twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { samePolicyRule } from './firewall_registry_rule.ts';
/// ```
use crate::firewall_registry_rule::same_policy_rule;
/// What:
///     `crate::firewall_registry_rule::{blocking_rule_from_registry_data, display_name_from_registry_data}`
///     turn one registry value's text into a rule or a display name.
/// Why:
///     The value's pipe-separated format is parsed in one tested place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { blockingRuleFromRegistryData, displayNameFromRegistryData } from './firewall_registry_rule.ts';
/// ```
use crate::firewall_registry_rule::{
    blocking_rule_from_registry_data,
    display_name_from_registry_data,
};
/// What:
///     `crate::firewall_rule::FirewallRule` is every property of one firewall rule as plain values.
/// Why:
///     The combined reader returns each local and policy rule in that plain shape with its policy flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from './firewall_rule.ts';
/// ```
use crate::firewall_rule::FirewallRule;
/// What:
///     `crate::registry_bytes::wide_text_from_bytes` decodes a UTF-16 registry string value.
/// Why:
///     Both firewall rule keys store each rule as a `REG_SZ` text value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wideTextFromBytes } from './registry_bytes.ts';
/// ```
use crate::registry_bytes::wide_text_from_bytes;
/// What:
///     `crate::version_value::string_from_wide_units` decodes UTF-16 units of a registry value name.
/// Why:
///     `RegEnumValueW` writes UTF-16 units that become owned rule id text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value::string_from_wide_units;
/// What:
///     `windows::Win32::Foundation::{ ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS, WIN32_ERROR }`
///     are the registry status codes this file compares.
/// Why:
///     A missing policy key is the normal answer on an unmanaged PC,
///     while another failure is an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI registry status constants.
/// ```
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND,
    ERROR_NO_MORE_ITEMS,
    ERROR_SUCCESS,
    WIN32_ERROR,
};
/// What:
///     `windows::Win32::System::Registry::{ HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY, REG_VALUE_TYPE, RegCloseKey, RegEnumValueW, RegOpenKeyExW, RegQueryValueExW }`
///     are the registry handle,
///     root,
///     flags and calls this file wraps.
/// Why:
///     Firewall rule keys live in the 64-bit machine view and are enumerated by value name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the Windows registry API.
/// ```
use windows::Win32::System::Registry::{
    HKEY,
    HKEY_LOCAL_MACHINE,
    KEY_READ,
    KEY_WOW64_64KEY,
    REG_VALUE_TYPE,
    RegCloseKey,
    RegEnumValueW,
    RegOpenKeyExW,
    RegQueryValueExW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR, PWSTR }` own and lend the wide strings the registry calls take or fill.
/// Why:
///     Registry names and values are UTF-16.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide-string types.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
    PWSTR,
};

/// What:
///     `LOCAL_RULES_KEY` is the registry subkey holding the local firewall rules.
/// Why:
///     Each local rule's value name is the id the event's `FilterOrigin` writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCAL_RULES_KEY = "SYSTEM\\CurrentControlSet\\Services\\SharedAccess\\Parameters\\FirewallPolicy\\FirewallRules";
/// ```
const LOCAL_RULES_KEY: &str =
    r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules";
/// What:
///     `POLICY_RULES_KEY` is the registry subkey holding the policy rules of whoever manages the PC.
/// Why:
///     These rules are absent from the local COM collection and still block connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLICY_RULES_KEY = "SOFTWARE\\Policies\\Microsoft\\WindowsFirewall\\FirewallRules";
/// ```
const POLICY_RULES_KEY: &str = r"SOFTWARE\Policies\Microsoft\WindowsFirewall\FirewallRules";
/// What:
///     `MAX_VALUE_NAME_UNITS` bounds one registry value name read by `RegEnumValueW`.
/// Why:
///     Rule ids are short GUIDs or names,
///     so a short name buffer avoids heap work per value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_VALUE_NAME_UNITS = 512;
/// ```
const MAX_VALUE_NAME_UNITS: usize = 512;

/// What:
///     `FirewallRegistry` is what one read of both registry keys produced:
///     the id-to-display-name map and the parsed policy rules.
/// Why:
///     The service refreshes this cache once instead of reading the registry on every refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirewallRegistry = { names: BlockingRuleName[]; policyRules: BlockingRule[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FirewallRegistry {
    /// Every local and policy rule value name with its display name and policy flag.
    pub names: Vec<BlockingRuleName>,
    /// Every policy rule parsed from the policy key.
    pub policy_rules: Vec<BlockingRule>,
}
/// What:
///     `RegKey` owns one open registry key and closes it when dropped.
/// Why:
///     A returned early error must not leak an open key handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RegKey { constructor(readonly handle: HKEY) {} [Symbol.dispose]() { RegCloseKey(this.handle); } }
/// ```
struct RegKey(
    /// The open key handle `RegCloseKey` releases.
    HKEY,
);
/// What:
///     `impl Drop for RegKey` closes the registry handle.
/// Why:
///     No code path may leave a registry handle open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Resource disposal through `[Symbol.dispose]`.
/// ```
impl Drop for RegKey {
    /// What:
    ///     `drop` closes the open key.
    /// Why:
    ///     The guard exists only to run this call when the key leaves scope.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dispose(): void { RegCloseKey(this.handle); }
    /// ```
    fn drop(&mut self) {
        // SAFETY: the handle came from RegOpenKeyExW and is closed once here.
        let _ = unsafe { RegCloseKey(self.0) };
    }
}

/// What:
///     `open_key` opens one optional registry subkey for reading.
///     `Option<RegKey>` is the key or `None` when the key is absent.
/// Why:
///     The policy key does not exist on every PC and its absence is not an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openKey(subkey: string): RegKey | undefined
/// ```
fn open_key(subkey: &str) -> Result<Option<RegKey>, AccessError> {
    let wide: HSTRING = HSTRING::from(subkey);
    // `HKEY::default()` starts the handle RegOpenKeyExW fills.
    let mut key: HKEY = HKEY::default();
    // SAFETY: the wide subkey outlives the call and the handle is closed by RegKey.
    let status: WIN32_ERROR = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(wide.as_ptr()),
            Some(0),
            KEY_READ | KEY_WOW64_64KEY,
            &mut key,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(win32_error("RegOpenKeyExW(FirewallRules)", status.0));
    }
    // `Some(RegKey(key))` wraps the open handle in its closing guard.
    return Ok(Some(RegKey(key)));
}

/// What:
///     `value_names` lists the value names of one open key.
///     `Vec<String>` owns the names;
///     its sibling `&[String]` could not outlive the temporary buffer.
/// Why:
///     Each value name is one rule id that `RegQueryValueExW` then reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valueNames(key: RegKey): string[]
/// ```
fn value_names(key: &RegKey) -> Result<Vec<String>, AccessError> {
    // `Vec::new()` starts the empty owned list of value names.
    let mut names: Vec<String> = Vec::new();
    // `u32` is the index the registry call takes; its sibling `usize` would need conversion each loop.
    let mut index: u32 = 0;
    loop {
        let mut buffer: [u16; MAX_VALUE_NAME_UNITS] = [0u16; MAX_VALUE_NAME_UNITS];
        // `u32` holds the name length in UTF-16 units.
        let mut length: u32 = MAX_VALUE_NAME_UNITS as u32;
        // SAFETY: the buffer holds MAX_VALUE_NAME_UNITS units and `length` receives the name length.
        let status: WIN32_ERROR = unsafe {
            RegEnumValueW(
                key.0,
                index,
                Some(PWSTR(buffer.as_mut_ptr())),
                &mut length,
                None,
                None,
                None,
                None,
            )
        };
        if status == ERROR_NO_MORE_ITEMS {
            break;
        }
        if status != ERROR_SUCCESS {
            return Err(win32_error("RegEnumValueW(FirewallRules)", status.0));
        }
        // `&buffer[..length as usize]` borrows exactly the units the call filled.
        let name: String = string_from_wide_units(&buffer[..length as usize]);
        names.push(name);
        index += 1;
    }
    return Ok(names);
}

/// What:
///     `value_text` reads one `REG_SZ` value of an open key as owned text.
///     `Option<String>` is the text or `None` when the value vanished or has another type.
/// Why:
///     Rule values are text and one disappeared between listing and reading must not fail the refresh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function valueText(key: RegKey, name: string): string | undefined
/// ```
fn value_text(
    key: &RegKey,
    name: &str,
) -> Result<Option<String>, AccessError> {
    let wide: HSTRING = HSTRING::from(name);
    let mut value_type: REG_VALUE_TYPE = REG_VALUE_TYPE(0);
    // `u32` holds the value's byte size.
    let mut size: u32 = 0;
    // SAFETY: a null buffer asks only for the value's type and byte count.
    let first: WIN32_ERROR = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(wide.as_ptr()),
            None,
            Some(&mut value_type),
            None,
            Some(&mut size),
        )
    };
    if first == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if first != ERROR_SUCCESS {
        return Err(win32_error("RegQueryValueExW(FirewallRules)", first.0));
    }
    // `vec![0u8; ...]` allocates the byte buffer the second query fills.
    let mut bytes: Vec<u8> = vec![0u8; size as usize];
    // SAFETY: the buffer has the reported size and the name outlives the call.
    let second: WIN32_ERROR = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR(wide.as_ptr()),
            None,
            Some(&mut value_type),
            Some(bytes.as_mut_ptr()),
            Some(&mut size),
        )
    };
    if second != ERROR_SUCCESS {
        return Err(win32_error("RegQueryValueExW(FirewallRules)", second.0));
    }
    bytes.truncate(size as usize);
    // `wide_text_from_bytes` decodes the UTF-16 bytes and refuses odd lengths.
    let text: String = wide_text_from_bytes(bytes.as_slice())?;
    // `Some(text)` returns the present optional string.
    return Ok(Some(text));
}

/// What:
///     `read_firewall_registry` reads the local rule names and parses the policy rules.
///     `FirewallRegistry` holds both lists for one refresh.
/// Why:
///     The event's origin resolves through the names and policy rules match in the fallback search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFirewallRegistry(): FirewallRegistry
/// ```
pub fn read_firewall_registry() -> Result<FirewallRegistry, AccessError> {
    let mut registry: FirewallRegistry = FirewallRegistry::default();
    // `Some(key)` runs the local block only when the key exists.
    if let Some(key) = open_key(LOCAL_RULES_KEY)? {
        for name in value_names(&key)? {
            // `Some(text)` uses the value text; a vanished value is skipped.
            if let Some(text) = value_text(&key, name.as_str())? {
                registry.names.push(BlockingRuleName {
                    unique_name: name.clone(),
                    display_name: display_name_from_registry_data(name.as_str(), text.as_str()),
                    managed: false,
                });
            }
        }
    }
    if let Some(key) = open_key(POLICY_RULES_KEY)? {
        for name in value_names(&key)? {
            if let Some(text) = value_text(&key, name.as_str())? {
                // `Some(display)` uses the display name the policy rule value holds.
                registry.names.push(BlockingRuleName {
                    unique_name: name.clone(),
                    display_name: display_name_from_registry_data(name.as_str(), text.as_str()),
                    managed: true,
                });
                registry.policy_rules.push(blocking_rule_from_registry_data(
                    name.as_str(),
                    text.as_str(),
                    true,
                ));
            }
        }
    }
    return Ok(registry);
}

/// What:
///     `firewall_rules_with_policy` reads every local rule and every policy rule,
///     marking each with whether policy owns it.
/// Why:
///     Policy rules are absent from the local COM collection on the probed build,
///     and commands must name them and refuse to change them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firewallRulesWithPolicy(): [FirewallRule, boolean][]
/// ```
pub fn firewall_rules_with_policy() -> Result<Vec<(FirewallRule, bool)>, AccessError> {
    let local: Vec<FirewallRule> = crate::firewall_windows::firewall_rules()?;
    let registry: FirewallRegistry = read_firewall_registry()?;
    // What: `Vec::new()` starts the empty owned list of rule and policy-flag pairs.
    // Why: Every local rule comes first and missing policy rules follow once.
    let mut rules: Vec<(FirewallRule, bool)> = Vec::new();
    for rule in local {
        let managed: bool = registry
            .policy_rules
            .iter()
            .any(|policy| return same_policy_rule(&policy.firewall_rule, &rule));
        rules.push((rule, managed));
    }
    for policy in registry.policy_rules {
        let listed: bool = rules
            .iter()
            .any(|(rule, _)| return same_policy_rule(&policy.firewall_rule, rule));
        if !listed {
            rules.push((policy.firewall_rule, true));
        }
    }
    return Ok(rules);
}
