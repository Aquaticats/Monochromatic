//! Turning an intent ("block this program outbound") into a [`NewRule`].
//!
//! One place builds rules,
//! so the identity scheme,
//! the group tag,
//! and the description metadata cannot drift between the manual path (`wfwc allow` and `wfwc block`)
//! and the watch path (the reconciler).

/// What:
///     `use crate::backend::NewRule;` imports `NewRule` from the sibling module `crate::backend::NewRule` inside this crate.
/// Why:
///     This file needs `NewRule` for its job:
///     Turning an intent ("block this program outbound") into a [`NewRule`].
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NewRule } from './backend';
/// ```
use crate::backend::NewRule;
/// What:
///     `use crate::error::Result;` imports `Result` from the sibling module `crate::error::Result` inside this crate.
/// Why:
///     This file needs `Result` for its job:
///     Turning an intent ("block this program outbound") into a [`NewRule`].
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result } from './error';
/// ```
use crate::error::Result;
/// What:
///     `use crate::identity::{ Meta, make_name, new_id, };` imports `Meta`,
///     `make_name`,
///     `new_id` from the sibling module `crate::identity` inside this crate.
/// Why:
///     This file needs `Meta`,
///     `make_name`,
///     `new_id` for its job:
///     Turning an intent ("block this program outbound") into a [`NewRule`].
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Meta, make_name, new_id } from './identity';
/// ```
use crate::identity::{
    Meta,
    make_name,
    new_id,
};
/// What:
///     `use crate::model::{ Action, Direction, Origin, Profiles, RuleDetail, };` imports `Action`,
///     `Direction`,
///     `Origin`,
///     `Profiles`,
///     `RuleDetail` from the sibling module `crate::model` inside this crate.
/// Why:
///     This file needs `Action`,
///     `Direction`,
///     `Origin`,
///     `Profiles`,
///     `RuleDetail` for its job:
///     Turning an intent ("block this program outbound") into a [`NewRule`].
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Origin, Profiles, RuleDetail } from './model';
/// ```
use crate::model::{
    Action,
    Direction,
    Origin,
    Profiles,
    RuleDetail,
};
/// What:
///     `use crate::scan_path::program_stem;` imports `program_stem` from the sibling module `crate::scan_path::program_stem` inside this crate.
/// Why:
///     This file needs `program_stem` for its job:
///     Turning an intent ("block this program outbound") into a [`NewRule`].
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { program_stem } from './scan_path';
/// ```
use crate::scan_path::program_stem;

/// Everything needed to create one rule.
#[derive(Debug, Clone)]
pub struct RuleSpec {
    /// Absolute,
    /// plain (non-verbatim) path to the executable.
    pub program: String,
    /// What:
    ///     `direction: Direction` holds direction as a `Direction` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records direction for `RuleSpec`;
    ///     `Direction` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Direction
    /// ```
    pub direction: Direction,
    /// What:
    ///     `action: Action` holds action as a `Action` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records action for `RuleSpec`;
    ///     `Action` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Action
    /// ```
    pub action: Action,
    /// What:
    ///     `profiles: Profiles` holds profiles as a `Profiles` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records profiles for `RuleSpec`;
    ///     `Profiles` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Profiles
    /// ```
    pub profiles: Profiles,
    /// What:
    ///     `origin: Origin` holds origin as a `Origin` value.
    /// Why:
    ///     It records origin for `RuleSpec`;
    ///     `Origin` is used because it carries the `Origin` data this code needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Origin
    /// ```
    pub origin: Origin,
    /// Optional human label,
    /// appended to the generated name.
    /// Purely cosmetic — nothing parses it back out.
    pub label: Option<String>,
}

/// Build a rule,
/// generating a fresh identity for it.
pub fn build(spec: &RuleSpec) -> Result<NewRule> {
    return build_with_id(spec, &new_id()?);
}

/// Build a rule reusing an existing id.
///
/// This is what makes `wfwc edit` work.
/// The COM API has no in-place update addressable by anything stable,
/// so an update is a remove followed by an add — and carrying the id across is what makes that a *modification*
/// rather than a delete-and-create with a new identity that any script holding the old id would no longer find.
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
/// used only by `wfwc lockdown`.
///
/// These carry a `ServiceName` and no program of their own beyond the host process,
/// which is how DHCP can be allowed without allowing every other service that happens to share an `svchost.exe`.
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

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `compose.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "compose_tests.rs"]
mod tests;
