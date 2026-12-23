//! Controls for translating between Windows Firewall rules and the rule core's exact Windows rules.

/// What:
///     `use super::*;` pulls every name of `firewall_rule.rs` into this test module,
///     including the translation functions,
///     the `FirewallRule` and `WindowsRule` types and the rule core's enums,
///     and any private helper.
/// Why:
///     The controls below round-trip and compare exact rules through those names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as firewallRule from './firewall_rule.ts';
/// ```
use super::*;

/// Build one exact outgoing Windows rule for a program file with a port limit.
fn outgoing_rule() -> WindowsRule {
    // What:     `WindowsRule { ... }` is a struct literal naming every field;
    //           `.to_string()` copies each borrowed text into owned `String` text,
    //           `Some(...)` wraps the two optional fields and `Networks::ALL` is the all-profiles value.
    // Why:      The controls need one complete expressible rule to translate both ways.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: 'wfwc 1 block app.exe', direction: Direction.Outgoing, program: 'C:\\Apps\\app.exe', action: Action.Block, protocol: Protocol.Tcp, localPort: undefined, remotePort: 443, address: undefined, networks: Networks.ALL };
    // ```
    return WindowsRule {
        name: "wfwc 1 block app.exe".to_string(),
        direction: Direction::Outgoing,
        program: Some(WindowsPath::new(r"C:\Apps\app.exe")),
        action: Action::Block,
        protocol: Protocol::Tcp,
        local_port: None,
        remote_port: Some(443),
        address: None,
        networks: Networks::ALL,
    };
}

/// Build the firewall rule translation makes for `outgoing_rule`.
fn translated_rule() -> FirewallRule {
    // `&outgoing_rule()` lends the freshly built exact rule to the translator,
    // and the empty text becomes the rule's description.
    return firewall_rule_from_windows_rule(&outgoing_rule(), "");
}

/// An outgoing program rule translates both ways with every exact field preserved.
#[test]
fn outgoing_rule_round_trips() {
    // What:     `translated_rule()` returns an owned `FirewallRule` snapshot of `outgoing_rule`.
    // Why:      Each property is checked on the Windows-shaped rule, then translated back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const translated = translatedRule();
    // ```
    let translated: FirewallRule = translated_rule();
    assert_eq!(translated.grouping, WFWC_GROUP);
    assert!(is_wfwc_rule(&translated));
    assert_eq!(translated.application_name, r"C:\Apps\app.exe");
    assert_eq!(translated.protocol, PROTOCOL_TCP);
    assert_eq!(translated.remote_ports, "443");
    assert_eq!(translated.local_ports, "");
    assert_eq!(translated.remote_addresses, DEFAULT_REMOTE_ADDRESSES);
    assert_eq!(translated.local_addresses, DEFAULT_LOCAL_ADDRESSES);
    assert_eq!(translated.interface_types, DEFAULT_INTERFACE_TYPES);
    assert!(translated.enabled);
    // `.expect("...")` unwraps the `Result` of the back-translation, panicking with that message on refusal.
    let back: WindowsRule =
        windows_rule_from_firewall_rule(&translated).expect("the translated rule is expressible");
    assert_eq!(back, outgoing_rule());
    let equal: bool = firewall_rule_matches_windows_rule(&translated, &outgoing_rule())
        .expect("the translated rule is expressible");
    assert!(equal);
}

/// An incoming visitors rule keeps its local port and home network set.
#[test]
fn incoming_visitors_rule_round_trips() {
    // `Networks::HOME` is the visitor-network value;
    // `program: None` and `remote_port: None` say those fields are unset.
    let wanted: WindowsRule = WindowsRule {
        name: "wfwc 2 allow port 25565 udp".to_string(),
        direction: Direction::Incoming,
        program: None,
        action: Action::Allow,
        protocol: Protocol::Udp,
        local_port: Some(25565),
        remote_port: None,
        address: Some("LocalSubnet".to_string()),
        networks: Networks::HOME,
    };
    let translated: FirewallRule = firewall_rule_from_windows_rule(&wanted, "");
    assert_eq!(translated.local_ports, "25565");
    assert_eq!(translated.remote_addresses, "LocalSubnet");
    assert_eq!(translated.application_name, "");
    let back: WindowsRule =
        windows_rule_from_firewall_rule(&translated).expect("the translated rule is expressible");
    assert_eq!(back, wanted);
}

/// The network set maps to Windows' profile bits and back,
/// including the all-profiles sentinel.
#[test]
fn networks_map_to_profile_bits_and_back() {
    // `networks_profile_mask(...)` turns the network set into Windows' bit mask;
    // `networks_from_profile_mask(...)` turns a mask back and `.expect("...")` unwraps the `Result`.
    assert_eq!(networks_profile_mask(Networks::ALL), PROFILE_ALL_BITS);
    assert_eq!(networks_profile_mask(Networks::HOME), PROFILE_PRIVATE_BIT);
    let all: Networks =
        networks_from_profile_mask(PROFILE_ALL_BITS).expect("all bits are expressible");
    assert_eq!(all, Networks::ALL);
    let mixed: Networks = networks_from_profile_mask(PROFILE_DOMAIN_BIT | PROFILE_PUBLIC_BIT)
        .expect("known bits are expressible");
    assert!(mixed.domain);
    assert!(!mixed.private);
    assert!(mixed.public);
    let unknown: RuleNotExpressible = networks_from_profile_mask(PROFILE_PUBLIC_BIT | 8)
        .expect_err("an unknown profile bit is refused");
    // `.expect_err("...")` above unwraps the `Err` value; the annotation names its `RuleNotExpressible` type.
    assert_eq!(unknown.property(), "profiles");
}

/// A foreign group is not wfwc's,
/// and a different exact rule is not equal.
#[test]
fn foreign_group_and_different_rule_are_not_equal() {
    // `let mut foreign` makes the copy changeable, then `.to_string()` assigns an owned group text.
    let mut foreign: FirewallRule = translated_rule();
    foreign.grouping = "@FirewallAPI.dll,-1".to_string();
    assert!(!is_wfwc_rule(&foreign));
    let mut changed: WindowsRule = outgoing_rule();
    changed.action = Action::Allow;
    let equal: bool = firewall_rule_matches_windows_rule(&translated_rule(), &changed)
        .expect("the rule is expressible");
    assert!(!equal);
}

/// Every property `WindowsRule` cannot express is refused with its property name.
#[test]
fn unexpressible_properties_are_refused() {
    // What:     `base.clone()` makes an owned copy of the firewall rule;
    //           each `rule = base.clone()` restores a clean rule before one property changes,
    //           and `.expect_err("...").property()` unwraps the refusal and reads its property name.
    // Why:      Every property needs its own probe, so a refused one cannot hide another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rule = { ...base, enabled: false };
    // assert.equal(windowsRuleFromFirewallRule(rule).error.property, 'enabled');
    // ```
    let base: FirewallRule = translated_rule();
    let mut rule: FirewallRule = base.clone();
    rule.enabled = false;
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("disabled is refused")
            .property(),
        "enabled"
    );
    rule = base.clone();
    rule.service_name = "Dnscache".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("service is refused")
            .property(),
        "service_name"
    );
    rule = base.clone();
    rule.protocol = 1;
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("ICMP is refused")
            .property(),
        "protocol"
    );
    rule = base.clone();
    rule.local_ports = "80,443".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("a port list is refused")
            .property(),
        "local_ports"
    );
    rule = base.clone();
    rule.remote_ports = "80-90".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("a port range is refused")
            .property(),
        "remote_ports"
    );
    rule = base.clone();
    rule.local_addresses = "10.0.0.1".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("local address is refused")
            .property(),
        "local_addresses"
    );
    rule = base.clone();
    rule.remote_addresses = "10.0.0.1,10.0.0.2".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("an address list is refused")
            .property(),
        "remote_addresses"
    );
    rule = base.clone();
    rule.icmp_types_and_codes = "8:0".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("ICMP types are refused")
            .property(),
        "icmp_types_and_codes"
    );
    rule = base.clone();
    rule.interface_types = "Wireless".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("interface kinds are refused")
            .property(),
        "interface_types"
    );
    rule = base.clone();
    // `vec!["Ethernet".to_string()]` gives the rule one named adapter.
    rule.interfaces = vec!["Ethernet".to_string()];
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("named adapters are refused")
            .property(),
        "interfaces"
    );
    rule = base.clone();
    rule.edge_traversal = true;
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("edge traversal is refused")
            .property(),
        "edge_traversal"
    );
    rule = base.clone();
    rule.edge_traversal_options = 1;
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("edge options are refused")
            .property(),
        "edge_traversal"
    );
    rule = base.clone();
    rule.package_id = "pkg".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("package is refused")
            .property(),
        "package_id"
    );
    rule = base.clone();
    rule.user_owner = "S-1-5-18".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("user owner is refused")
            .property(),
        "user_owner"
    );
    rule = base.clone();
    rule.user_authorized = "D:(A;;CC;;;SY)".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("authorized users are refused")
            .property(),
        "user_authorized"
    );
    rule = base.clone();
    rule.remote_users_authorized = "D:(A;;CC;;;SY)".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("remote users are refused")
            .property(),
        "remote_users_authorized"
    );
    rule = base.clone();
    rule.remote_machines_authorized = "D:(A;;CC;;;SY)".to_string();
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("remote machines are refused")
            .property(),
        "remote_machines_authorized"
    );
    rule = base;
    rule.secure_flags = 1;
    assert_eq!(
        windows_rule_from_firewall_rule(&rule)
            .expect_err("secure flags are refused")
            .property(),
        "secure_flags"
    );
}

/// Comparing an unexpressible rule with a desired one refuses instead of answering false.
#[test]
fn comparing_unexpressible_rule_is_refused() {
    let mut rule: FirewallRule = translated_rule();
    rule.interfaces = vec!["Ethernet".to_string()];
    // `&rule` and `&outgoing_rule()` lend both sides to the comparison.
    let missing: RuleNotExpressible = firewall_rule_matches_windows_rule(&rule, &outgoing_rule())
        .expect_err("a named adapter is not expressible");
    assert_eq!(missing.property(), "interfaces");
    // `.to_string()` renders the error through its `Display` text, then `.contains(...)` checks the wording.
    assert!(missing.to_string().contains("WindowsRule cannot express"));
}
