//! What:
//! the shapes that `--json` prints for rules,
//! networks and reachability.
//! Why:
//! scripts read these field names,
//! so they need stable named records separate from terminal output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export interface Created { name: string; ... }
//! ```

/// What:
/// imports `Serialize`,
/// the serde trait whose derive macro generates JSON field serializers.
/// Why:
/// every struct in this file is printed by serde_json,
/// so each one needs the derive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Serialize } from 'serde';
/// ```
use serde::Serialize;

/// What:
/// imports `ProfilePolicy`,
/// the engine record holding one network profile's firewall settings.
/// Why:
/// `ProfileState::from` converts that engine record into the JSON shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProfilePolicy } from './backend';
/// ```
use wfwc_core::backend::ProfilePolicy;

/// What:
/// imports `Action`,
/// the allow-or-block enum whose siblings are `Direction` and `Profiles`.
/// Why:
/// JSON reports carry the same allow-or-block value that rules use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Action } from './model';
/// ```
use wfwc_core::model::Action;

/// What:
/// `struct Created` is the JSON record for one rule that `allow` or `block` created,
/// or would create.
/// Why:
/// a script needs the chosen name,
/// direction,
/// action,
/// profiles and whether the change happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Created {
///   name: string; direction: string; action: Action;
///   profiles: string; program: string | null; applied: boolean;
/// }
/// ```
#[derive(Serialize)]
pub struct Created {
    /// What:
    /// `name: String` is the rule name Windows stores;
    /// its sibling `&str` would borrow the rule.
    /// Why:
    /// the report is built from temporary rule objects and must own its strings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name: string;
    /// ```
    pub name: String,
    /// What:
    /// `direction: &'static str` is a borrowed fixed text `"in"` or `"out"`;
    /// its sibling `String` would allocate.
    /// Why:
    /// the words are constants baked into the binary,
    /// so borrowing them avoids copies.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// direction: 'in' | 'out';
    /// ```
    pub direction: &'static str,
    /// What:
    /// `action: Action` is the allow-or-block value from the core model.
    /// Why:
    /// the JSON field must use the same serialized tokens scripts already know.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// action: Action;
    /// ```
    pub action: Action,
    /// What:
    /// `profiles: String` is the human-readable network profile list;
    /// its sibling `&str` would borrow.
    /// Why:
    /// the label is formatted for this report and the report owns its output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// profiles: string;
    /// ```
    pub profiles: String,
    /// What:
    /// `program: Option<String>` is an optional owned program path;
    /// `Some` carries a path and `None` omits it.
    /// Why:
    /// port rules have no program,
    /// while program rules do.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// program: string | null;
    /// ```
    pub program: Option<String>,
    /// What:
    /// `applied: bool` is false for a preview and true after the rule was created.
    /// Why:
    /// a dry-run script must tell a preview from a real change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applied: boolean;
    /// ```
    pub applied: bool,
}

/// What:
/// `struct ProfileState` is the JSON record for one network profile's firewall state.
/// Why:
/// `status` and `firewall` print these rows for scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ProfileState { profile: string; on: boolean; incoming: Action; outgoing: Action }
/// ```
#[derive(Serialize)]
pub struct ProfileState {
    /// What:
    /// `profile: String` is the network profile label;
    /// its sibling `&str` would borrow.
    /// Why:
    /// the label is produced by a method call and owned by the report.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// profile: string;
    /// ```
    pub profile: String,
    /// What:
    /// `on: bool` says whether the firewall is enabled for this profile.
    /// Why:
    /// scripts need to detect a disabled firewall without parsing words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// on: boolean;
    /// ```
    pub on: bool,
    /// What:
    /// `incoming: Action` is the default action for incoming connections.
    /// Why:
    /// the report shows what happens to traffic no rule covers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// incoming: Action;
    /// ```
    pub incoming: Action,
    /// What:
    /// `outgoing: Action` is the default action for outgoing connections.
    /// Why:
    /// the report shows what happens to traffic no rule covers in the other direction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outgoing: Action;
    /// ```
    pub outgoing: Action,
}

/// What:
/// `impl From<&ProfilePolicy> for ProfileState` converts an engine policy into the JSON report shape.
/// Why:
/// a command can map its policy list directly into printable rows with one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profileStateFrom(policy: ProfilePolicy): ProfileState;
/// ```
impl From<&ProfilePolicy> for ProfileState {
    /// What:
    /// `fn from` copies the profile label,
    /// enabled flag and both default actions out of the borrowed policy.
    /// Why:
    /// JSON serialization needs owned fields while the backend policy list stays untouched.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { profile: policy.profile.label(), on: policy.enabled, incoming: policy.defaultInbound, outgoing: policy.defaultOutbound };
    /// ```
    fn from(policy: &ProfilePolicy) -> Self {
        // `Self { ... }` is the struct literal for `ProfileState`; `policy` is a `&ProfilePolicy` borrowed read-only here.
        return Self {
            profile: policy.profile.label(),
            on: policy.enabled,
            incoming: policy.default_inbound,
            outgoing: policy.default_outbound,
        };
    }
}

/// What:
/// `struct Reach` is the JSON answer of `why` for one question on one network type.
/// Why:
/// scripts need the port,
/// program,
/// profile,
/// whether the profile is in use,
/// the action and deciding rule ids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Reach { port: number | null; program: string | null; profile: string; inUse: boolean; action: Action; rules: string[] }
/// ```
#[derive(Serialize)]
pub struct Reach {
    /// What:
    /// `port: Option<u16>` is an optional 16-bit port number;
    /// `Option` is the present-or-missing wrapper whose sibling is `Result`.
    /// Why:
    /// a question about a program alone has no single port.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// port: number | null;
    /// ```
    pub port: Option<u16>,
    /// What:
    /// `program: Option<String>` is an optional owned program path.
    /// Why:
    /// a question about a port may have no program holding it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// program: string | null;
    /// ```
    pub program: Option<String>,
    /// What:
    /// `profile: String` is the network type label;
    /// its sibling `&str` would borrow.
    /// Why:
    /// the JSON row owns the label it prints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// profile: string;
    /// ```
    pub profile: String,
    /// What:
    /// `in_use: bool` says whether a connected network currently has this profile.
    /// Why:
    /// an unused profile's answer does not affect current traffic.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// inUse: boolean;
    /// ```
    pub in_use: bool,
    /// What:
    /// `action: Action` is the deciding allow-or-block result.
    /// Why:
    /// the answer must say whether traffic is allowed without reading the words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// action: Action;
    /// ```
    pub action: Action,
    /// What:
    /// `rules: Vec<String>` is a growable list of owned rule ids;
    /// its siblings are `&[String]` and `[String; N]`.
    /// Why:
    /// the list length varies with how many rules decide the answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rules: string[];
    /// ```
    pub rules: Vec<String>,
}

/// What:
/// `struct NetworkReach` is one network's reachability result for a listening port.
/// Why:
/// `ports` prints one such row per connected network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface NetworkReach { network: string; action: Action; limited: boolean }
/// ```
#[derive(Serialize)]
pub struct NetworkReach {
    /// What:
    /// `network: String` is the connected network's name;
    /// its sibling `&str` would borrow.
    /// Why:
    /// the network list is owned by the caller and the JSON row copies its name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// network: string;
    /// ```
    pub network: String,
    /// What:
    /// `action: Action` is the allow-or-block result for this network.
    /// Why:
    /// scripts compare reachability across networks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// action: Action;
    /// ```
    pub action: Action,
    /// What:
    /// `limited: bool` is true when only some addresses may connect.
    /// Why:
    /// a limited allow is different from an open allow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// limited: boolean;
    /// ```
    pub limited: bool,
}

/// What:
/// `struct Port` is one row of the `ports` report.
/// Why:
/// scripts need the port,
/// protocol word,
/// owning program and per-network reachability together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Port { port: number; protocol: string; program: string; networks: NetworkReach[] }
/// ```
#[derive(Serialize)]
pub struct Port {
    /// What:
    /// `port: u16` is the listening port number;
    /// its siblings are `u32` and `u64`.
    /// Why:
    /// network ports are 16-bit values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// port: number;
    /// ```
    pub port: u16,
    /// What:
    /// `protocol: String` is `"TCP"` or `"UDP"`;
    /// its sibling `&str` would borrow.
    /// Why:
    /// the protocol word comes from a formatting helper that returns an owned string.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// protocol: string;
    /// ```
    pub protocol: String,
    /// What:
    /// `program: String` is the full program path holding the port;
    /// its sibling `&str` would borrow.
    /// Why:
    /// the listener record is cloned into the report.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// program: string;
    /// ```
    pub program: String,
    /// What:
    /// `networks: Vec<NetworkReach>` is the per-network reachability list;
    /// its siblings are `&[NetworkReach]` and `[NetworkReach; N]`.
    /// Why:
    /// the number of connected networks varies at runtime.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// networks: NetworkReach[];
    /// ```
    pub networks: Vec<NetworkReach>,
}
