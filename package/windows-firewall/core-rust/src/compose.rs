//! Turning an intent ("block this program outbound") into a [`NewRule`].
//!
//! One place builds rules,
//! so the identity scheme,
//! the group tag,
//! and the description metadata cannot drift between the manual path (`wfwc rule add`)
//! and the watch path (the reconciler).

use crate::backend::NewRule;
use crate::error::Result;
use crate::identity::{
    Meta,
    make_name,
    new_id,
};
use crate::model::{
    Action,
    Direction,
    Origin,
    Profiles,
    RuleDetail,
};
use crate::scan_path::program_stem;

/// Everything needed to create one rule.
#[derive(Debug, Clone)]
pub struct RuleSpec {
    /// Absolute,
    /// plain (non-verbatim) path to the executable.
    pub program: String,
    pub direction: Direction,
    pub action: Action,
    pub profiles: Profiles,
    pub origin: Origin,
    /// Optional human label,
    /// appended to the generated name.
    /// Purely cosmetic —
    /// nothing parses it back out.
    pub label: Option<String>,
}

/// Build a rule,
/// generating a fresh identity for it.
pub fn build(spec: &RuleSpec) -> Result<NewRule> {
    return build_with_id(spec, &new_id()?);
}

/// Build a rule reusing an existing id.
///
/// This is what makes `wfwc rule update` work.
/// The COM API has no in-place
/// update addressable by anything stable,
/// so an update is a remove followed by
/// an add — and carrying the id across is what makes that a *modification*
/// rather than a delete-and-create with a new identity that any script holding
/// the old id would no longer find.
pub fn build_with_id(
    spec: &RuleSpec,
    id: &str,
) -> Result<NewRule> {
    let stem = match &spec.label {
        Some(l) => l.clone(),
        None => program_stem(&spec.program),
    };

    let meta = Meta::new(spec.origin.clone(), Some(spec.program.clone()));

    return Ok(NewRule {
        name: make_name(id, &stem, spec.direction, spec.action),
        description: meta.encode()?,
        grouping: crate::GROUP.to_string(),
        program: Some(spec.program.clone()),
        service: None,
        direction: spec.direction,
        action: spec.action,
        profiles: spec.profiles,
        enabled: true,
        detail: Default::default(),
    });
}

/// A rule a person asked for,
/// which may name a program,
/// a port,
/// or both.
///
/// `what` is the readable part of the rule's name.
pub fn build_manual(
    what: &str,
    program: Option<String>,
    direction: Direction,
    action: Action,
    profiles: Profiles,
    detail: RuleDetail,
) -> Result<NewRule> {
    let meta = Meta::new(Origin::Manual, program.clone());
    return Ok(NewRule {
        name: make_name(&new_id()?, what, direction, action),
        description: meta.encode()?,
        grouping: crate::GROUP.to_string(),
        program,
        service: None,
        direction,
        action,
        profiles,
        enabled: true,
        detail,
    });
}

/// A service-scoped rule,
/// used only by `wfwc policy bootstrap`.
///
/// These carry a `ServiceName` and no program of their own beyond the host
/// process,
/// which is how DHCP can be allowed without allowing every other
/// service that happens to share an `svchost.exe`.
pub fn build_service_rule(
    program: &str,
    service: &str,
    direction: Direction,
    action: Action,
    id: &str,
) -> Result<NewRule> {
    let meta = Meta::new(Origin::Manual, Some(program.to_string()));
    return Ok(NewRule {
        name: make_name(id, service, direction, action),
        description: meta.encode()?,
        grouping: crate::GROUP.to_string(),
        program: Some(program.to_string()),
        service: Some(service.to_string()),
        direction,
        action,
        profiles: Profiles::ALL,
        enabled: true,
        detail: Default::default(),
    });
}

#[cfg(test)]
#[path = "compose_tests.rs"]
mod tests;
