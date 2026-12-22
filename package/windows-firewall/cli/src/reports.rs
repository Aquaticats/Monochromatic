//! The shapes of `--json` output.
//! Field names are what scripts rely on.

use serde::Serialize;
use wfwc_core::backend::ProfilePolicy;
use wfwc_core::model::Action;

/// One rule `allow` or `block` created,
/// or would create.
#[derive(Serialize)]
pub struct Created {
    /// Name Windows stores.
    pub name: String,
    /// "in" or "out".
    pub direction: &'static str,
    /// Allow or block.
    pub action: Action,
    /// Network types.
    pub profiles: String,
    /// Program,
    /// when the rule names one.
    pub program: Option<String>,
    /// False for a preview.
    pub applied: bool,
}

/// The state of one network type.
#[derive(Serialize)]
pub struct ProfileState {
    /// Network type.
    pub profile: String,
    /// Whether the firewall is on.
    pub on: bool,
    /// Default for incoming connections.
    pub incoming: Action,
    /// Default for outgoing connections.
    pub outgoing: Action,
}

impl From<&ProfilePolicy> for ProfileState {
    fn from(policy: &ProfilePolicy) -> Self {
        return Self {
            profile: policy.profile.label(),
            on: policy.enabled,
            incoming: policy.default_inbound,
            outgoing: policy.default_outbound,
        };
    }
}

/// The answer of `why` for one question on one network type.
#[derive(Serialize)]
pub struct Reach {
    /// Port asked about.
    pub port: Option<u16>,
    /// Program asked about,
    /// or holding the port.
    pub program: Option<String>,
    /// Network type.
    pub profile: String,
    /// Whether a connected network has this type.
    pub in_use: bool,
    /// Allow or block.
    pub action: Action,
    /// Ids of the deciding rules.
    pub rules: Vec<String>,
}

/// Whether one listening port can be reached on one network.
#[derive(Serialize)]
pub struct NetworkReach {
    /// Network name.
    pub network: String,
    /// Allow or block.
    pub action: Action,
    /// True when only some addresses may connect.
    pub limited: bool,
}

/// One row of `ports`.
#[derive(Serialize)]
pub struct Port {
    /// Port number.
    pub port: u16,
    /// "TCP" or "UDP".
    pub protocol: String,
    /// Program holding it.
    pub program: String,
    /// Reachability per connected network.
    pub networks: Vec<NetworkReach>,
}
