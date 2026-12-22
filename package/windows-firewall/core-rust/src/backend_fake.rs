//! An in-memory `FirewallBackend` for tests.
//!
//! This is what makes the reconciler testable:
//! ownership precedence,
//! the diff algorithm,
//! and the guard rails are all pure logic,
//! and none of them should require an elevated shell or a real firewall to exercise.
//! It also runs on non-Windows hosts,
//! so `cargo test` is not gated on the platform.
//!
//! It deliberately reproduces two hostile behaviours of the real API rather than
//! being a friendly idealisation — a fake that is nicer than reality hides exactly the bugs it exists to catch:
//!
//! * duplicate display names are allowed;
//! * `remove_by_name` removes *all* matches.

/// What:
///     `use std::cell::RefCell;` imports `RefCell` from Rust's standard single-threaded interior-mutability types (`RefCell`,
///     `Cell`).
/// Why:
///     This file needs `RefCell` for its job:
///     An in-memory `FirewallBackend` for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in TypeScript equivalent; objects are mutable through any reference.
/// ```
use std::cell::RefCell;

/// What:
///     `use crate::backend::{ FirewallBackend, ModifyState, NewRule, ProfilePolicy, };` imports `FirewallBackend`,
///     `ModifyState`,
///     `NewRule`,
///     `ProfilePolicy` from the sibling module `crate::backend` inside this crate.
/// Why:
///     This file needs `FirewallBackend`,
///     `ModifyState`,
///     `NewRule`,
///     `ProfilePolicy` for its job:
///     An in-memory `FirewallBackend` for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallBackend, ModifyState, NewRule, ProfilePolicy } from './backend';
/// ```
use crate::backend::{
    FirewallBackend,
    ModifyState,
    NewRule,
    ProfilePolicy,
};
/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     An in-memory `FirewallBackend` for tests.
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
///     `use crate::model::{ Action, Direction, Profiles, Rule, };` imports `Action`,
///     `Direction`,
///     `Profiles`,
///     `Rule` from the sibling module `crate::model` inside this crate.
/// Why:
///     This file needs `Action`,
///     `Direction`,
///     `Profiles`,
///     `Rule` for its job:
///     An in-memory `FirewallBackend` for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Profiles, Rule } from './model';
/// ```
use crate::model::{
    Action,
    Direction,
    Profiles,
    Rule,
};

/// In-memory firewall.
///
/// What:
///           `RefCell<T>` moves borrow checking from compile time to run time,
///         so `&self` methods can still mutate the contents.
///         Borrowing it mutably twice at once panics instead of failing to compile.
/// Why:
///            `FirewallBackend` takes `&self` (the real backend mutates the OS,
///         not itself),
///         so the fake needs interior mutability to record writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing — JS objects are always mutable through any reference.
/// // The Rust default is the opposite, and RefCell is the opt-out.
/// ```
pub struct FakeFirewall {
    /// What:
    ///     `rules: RefCell<Vec<Rule>>` holds rules as a `RefCell<Vec<Rule>>` cell that moves Rust's borrow check to run time,
    ///     holding a growable owned list `Vec<Rule>` of a `Rule` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer) (its siblings are a borrowed `&[T]` slice and a fixed-size `[T; N]` array) (its sibling `Cell<T>` only works for `Copy` values).
    /// Why:
    ///     It records rules for `FakeFirewall`;
    ///     `RefCell<Vec<Rule>>` is used because the shared `&self` methods of the fake need to mutate the recorded data,
    ///     and `RefCell` permits that through a shared reference.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// Rule[]
    /// ```
    rules: RefCell<Vec<Rule>>,
    /// What:
    ///     `policy: RefCell<Vec<ProfilePolicy>>` holds policy as a `RefCell<Vec<ProfilePolicy>>` cell that moves Rust's borrow check to run time,
    ///     holding a growable owned list `Vec<ProfilePolicy>` of a `ProfilePolicy` value (its siblings are a borrowed `&[T]` slice and a fixed-size `[T; N]` array) (its sibling `Cell<T>` only works for `Copy` values).
    /// Why:
    ///     It records policy for `FakeFirewall`;
    ///     `RefCell<Vec<ProfilePolicy>>` is used because the shared `&self` methods of the fake need to mutate the recorded data,
    ///     and `RefCell` permits that through a shared reference.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ProfilePolicy[]
    /// ```
    policy: RefCell<Vec<ProfilePolicy>>,
    /// What:
    ///     `modify_state: ModifyState` holds modify state as a `ModifyState` value from this crate's model (its raw siblings would be a `bool`,
    ///     `String` or integer).
    /// Why:
    ///     It records modify state for `FakeFirewall`;
    ///     `ModifyState` is used because it names the domain choice the rest of the engine matches on instead of passing a raw value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ModifyState
    /// ```
    modify_state: ModifyState,
    /// Every call to `add_rule` / `remove_by_name`,
    /// in order.
    /// Tests assert on this to prove a dry run wrote nothing,
    /// or that a plan applied in the expected sequence.
    pub calls: RefCell<Vec<Call>>,
}

/// A recorded mutation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    /// What:
    ///     `Add` is the `Call` variant with a payload for add.
    /// Why:
    ///     It names one allowed case of `Call`,
    ///     so code that matches on `Call` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Add" }
    /// ```
    Add(/** added rule's name */ String),
    /// What:
    ///     `Remove` is the `Call` variant with a payload for remove.
    /// Why:
    ///     It names one allowed case of `Call`,
    ///     so code that matches on `Call` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "Remove" }
    /// ```
    Remove(/** removed rule's name */ String),
    /// What:
    ///     `SetDefault` is the `Call` variant with a payload for set default.
    /// Why:
    ///     It names one allowed case of `Call`,
    ///     so code that matches on `Call` must handle it explicitly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "SetDefault" }
    /// ```
    SetDefault(
        /** profile mask */ Profiles,
        /** direction */ Direction,
        /** action */ Action,
    ),
    /// A rule was switched on or off.
    SetEnabled(/** rule name */ String, /** on or off */ bool),
    /// One specific rule was deleted.
    Delete(/** deleted rule's name */ String),
    /// A profile's firewall was switched on or off.
    SetProfileEnabled(/** profile mask */ Profiles, /** on or off */ bool),
}

/// Error for a rule that is no longer there.
fn missing(rule: &Rule) -> WfwcError {
    return WfwcError::Invalid(format!("the rule {:?} no longer exists", rule.name));
}

/// What:
///     `impl FakeFirewall` adds the inherent methods and constants of `FakeFirewall`.
/// Why:
///     It gives `FakeFirewall` the operations it needs for its job in this file:
///     An in-memory `FirewallBackend` for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `FakeFirewall`
/// ```
impl FakeFirewall {
    /// An empty firewall with Windows' out-of-the-box posture:
    /// enabled on all three profiles,
    /// inbound blocked,
    /// outbound allowed.
    /// That last part is the default this project exists to help change,
    /// so it is the honest starting point for tests.
    pub fn new() -> Self {
        let profiles = [Profiles::DOMAIN, Profiles::PRIVATE, Profiles::PUBLIC]
            .into_iter()
            .map(|profile| {
                return ProfilePolicy {
                    profile,
                    enabled: true,
                    default_inbound: Action::Block,
                    default_outbound: Action::Allow,
                };
            })
            .collect();

        return Self {
            rules: RefCell::new(Vec::new()),
            policy: RefCell::new(profiles),
            modify_state: ModifyState::Ok,
            calls: RefCell::new(Vec::new()),
        };
    }

    /// Seed a rule without recording a call,
    /// for arranging test preconditions.
    pub fn seed(
        &self,
        rule: Rule,
    ) {
        self.rules.borrow_mut().push(rule);
    }

    /// Snapshot of current rules,
    /// for assertions.
    pub fn snapshot(&self) -> Vec<Rule> {
        return self.rules.borrow().clone();
    }

    /// Simulate a Group Policy-managed machine,
    /// so the `doctor` path that warns about silently-ineffective local rules can be tested.
    pub fn with_modify_state(
        mut self,
        st: ModifyState,
    ) -> Self {
        self.modify_state = st;
        return self;
    }
}

/// What:
///     `impl Default for FakeFirewall` provides the `Default` behavior for `FakeFirewall`.
/// Why:
///     It supplies the default value `FakeFirewall::default()` returns when callers omit one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeFirewall implements Default { /* methods */ }
/// ```
impl Default for FakeFirewall {
    /// What:
    ///     `fn default() -> Self` computes `default` as part of this file.
    /// Why:
    ///     This file needs `default` to default as part of its job:
    ///     An in-memory `FirewallBackend` for tests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function default(): Self;
    /// ```
    fn default() -> Self {
        return Self::new();
    }
}

/// What:
///     `impl FirewallBackend for FakeFirewall` provides the `FirewallBackend` behavior for `FakeFirewall`.
/// Why:
///     It implements the firewall backend methods the reconciler calls so `FakeFirewall` can stand in for a real firewall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FakeFirewall implements FirewallBackend { /* methods */ }
/// ```
impl FirewallBackend for FakeFirewall {
    /// What:
    ///     `fn list_rules(&self) -> Result<Vec<Rule>>` implements the `FirewallBackend` method `list_rules` for this backend.
    /// Why:
    ///     The reconciler calls `list_rules` through the backend trait,
    ///     so this implementation supplies that operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Inside the backend class:
    /// list_rules(this): Rule[] { ... }
    /// ```
    fn list_rules(&self) -> Result<Vec<Rule>> {
        return Ok(self.rules.borrow().clone());
    }

    /// What:
    ///     `fn add_rule( &self, new: &NewRule, ) -> Result<()>` implements the `FirewallBackend` method `add_rule` for this backend.
    /// Why:
    ///     The reconciler calls `add_rule` through the backend trait,
    ///     so this implementation supplies that operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Inside the backend class:
    /// add_rule(this, new: NewRule,): void { ... }
    /// ```
    fn add_rule(
        &self,
        new: &NewRule,
    ) -> Result<()> {
        self.calls.borrow_mut().push(Call::Add(new.name.clone()));
        // No duplicate-name check, matching the real API: Windows will happily
        // hold several rules with the same display name, and code that assumes
        // otherwise is what `identity.rs` exists to prevent.
        self.rules.borrow_mut().push(Rule {
            id: None,
            name: new.name.clone(),
            description: new.description.clone(),
            grouping: new.grouping.clone(),
            program: new.program.clone(),
            service: new.service.clone(),
            direction: new.direction,
            action: new.action,
            profiles: new.profiles,
            enabled: new.enabled,
            detail: new.detail.clone(),
        });
        return Ok(());
    }

    /// What:
    ///     `fn remove_by_name( &self, name: &str, ) -> Result<usize>` implements the `FirewallBackend` method `remove_by_name` for this backend.
    /// Why:
    ///     The reconciler calls `remove_by_name` through the backend trait,
    ///     so this implementation supplies that operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Inside the backend class:
    /// remove_by_name(this, name: str,): number { ... }
    /// ```
    fn remove_by_name(
        &self,
        name: &str,
    ) -> Result<usize> {
        self.calls.borrow_mut().push(Call::Remove(name.to_string()));
        let mut rules = self.rules.borrow_mut();
        let before = rules.len();
        rules.retain(|r| return r.name != name);
        return Ok(before - rules.len());
    }

    /// What:
    ///     `fn set_enabled( &self, rule: &Rule, enabled: bool, ) -> Result<()>` implements the `FirewallBackend` method `set_enabled` for this backend.
    /// Why:
    ///     The reconciler calls `set_enabled` through the backend trait,
    ///     so this implementation supplies that operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Inside the backend class:
    /// set_enabled(this, rule: Rule, enabled: bool,): void { ... }
    /// ```
    fn set_enabled(
        &self,
        rule: &Rule,
        enabled: bool,
    ) -> Result<()> {
        self.calls
            .borrow_mut()
            .push(Call::SetEnabled(rule.name.clone(), enabled));
        let mut rules = self.rules.borrow_mut();
        let found = rules
            .iter_mut()
            .find(|r| return *r == rule)
            .ok_or_else(|| return missing(rule))?;
        found.enabled = enabled;
        return Ok(());
    }

    /// What:
    ///     `fn delete_rule( &self, rule: &Rule, ) -> Result<()>` implements the `FirewallBackend` method `delete_rule` for this backend.
    /// Why:
    ///     The reconciler calls `delete_rule` through the backend trait,
    ///     so this implementation supplies that operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Inside the backend class:
    /// delete_rule(this, rule: Rule,): void { ... }
    /// ```
    fn delete_rule(
        &self,
        rule: &Rule,
    ) -> Result<()> {
        self.calls
            .borrow_mut()
            .push(Call::Delete(rule.name.clone()));
        let mut rules = self.rules.borrow_mut();
        let index = rules
            .iter()
            .position(|r| return r == rule)
            .ok_or_else(|| return missing(rule))?;
        rules.remove(index);
        return Ok(());
    }

    /// What:
    ///     `fn set_profile_enabled( &self, profile: Profiles, enabled: bool, ) -> Result<()>` implements the `FirewallBackend` method `set_profile_enabled` for this backend.
    /// Why:
    ///     The reconciler calls `set_profile_enabled` through the backend trait,
    ///     so this implementation supplies that operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Inside the backend class:
    /// set_profile_enabled(this, profile: Profiles, enabled: bool,): void { ... }
    /// ```
    fn set_profile_enabled(
        &self,
        profile: Profiles,
        enabled: bool,
    ) -> Result<()> {
        self.calls
            .borrow_mut()
            .push(Call::SetProfileEnabled(profile, enabled));
        for p in self.policy.borrow_mut().iter_mut() {
            if p.profile == profile {
                p.enabled = enabled;
            }
        }
        return Ok(());
    }

    /// What:
    ///     `fn policy(&self) -> Result<Vec<ProfilePolicy>>` implements the `FirewallBackend` method `policy` for this backend.
    /// Why:
    ///     The reconciler calls `policy` through the backend trait,
    ///     so this implementation supplies that operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Inside the backend class:
    /// policy(this): ProfilePolicy[] { ... }
    /// ```
    fn policy(&self) -> Result<Vec<ProfilePolicy>> {
        return Ok(self.policy.borrow().clone());
    }

    /// What:
    ///     `fn modify_state(&self) -> Result<ModifyState>` implements the `FirewallBackend` method `modify_state` for this backend.
    /// Why:
    ///     The reconciler calls `modify_state` through the backend trait,
    ///     so this implementation supplies that operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Inside the backend class:
    /// modify_state(this): ModifyState { ... }
    /// ```
    fn modify_state(&self) -> Result<ModifyState> {
        return Ok(self.modify_state);
    }

    /// What:
    ///     `fn set_default_action( &self, profile: Profiles, dir: Direction, action: Action, ) -> Result<()>` implements the `FirewallBackend` method `set_default_action` for this backend.
    /// Why:
    ///     The reconciler calls `set_default_action` through the backend trait,
    ///     so this implementation supplies that operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Inside the backend class:
    /// set_default_action(this, profile: Profiles, dir: Direction, action: Action,): void { ... }
    /// ```
    fn set_default_action(
        &self,
        profile: Profiles,
        dir: Direction,
        action: Action,
    ) -> Result<()> {
        self.calls
            .borrow_mut()
            .push(Call::SetDefault(profile, dir, action));
        for p in self.policy.borrow_mut().iter_mut() {
            if p.profile == profile {
                match dir {
                    Direction::In => p.default_inbound = action,
                    Direction::Out => p.default_outbound = action,
                }
            }
        }
        return Ok(());
    }
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `backend_fake.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "backend_fake_tests.rs"]
mod tests;
