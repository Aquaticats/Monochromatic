//! An in-memory `FirewallBackend` for tests.
//!
//! This is what makes the reconciler testable:
//! ownership precedence,
//! the diff algorithm,
//! and the guard rails are all pure logic,
//! and none of them should
//! require an elevated shell or a real firewall to exercise.
//! It also runs on
//! non-Windows hosts,
//! so `cargo test` is not gated on the platform.
//!
//! It deliberately reproduces two hostile behaviours of the real API rather than
//! being a friendly idealisation — a fake that is nicer than reality hides
//! exactly the bugs it exists to catch:
//!
//! * duplicate display names are allowed;
//! * `remove_by_name` removes *all* matches.

use std::cell::RefCell;

use crate::backend::{
    FirewallBackend,
    ModifyState,
    NewRule,
    ProfilePolicy,
};
use crate::error::{
    Result,
    WfwcError,
};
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
/// TS map:
///         nothing — JS objects are always mutable through any reference.
///         The Rust default is the opposite,
///         and RefCell is the opt-out.
pub struct FakeFirewall {
    rules: RefCell<Vec<Rule>>,
    policy: RefCell<Vec<ProfilePolicy>>,
    modify_state: ModifyState,
    /// Every call to `add_rule` / `remove_by_name`,
    /// in order.
    /// Tests assert on
    /// this to prove a dry run wrote nothing,
    /// or that a plan applied in the
    /// expected sequence.
    pub calls: RefCell<Vec<Call>>,
}

/// A recorded mutation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    Add(String),
    Remove(String),
    SetDefault(Profiles, Direction, Action),
    /// A rule was switched on or off.
    SetEnabled(String, bool),
    /// One specific rule was deleted.
    Delete(String),
    /// A profile's firewall was switched on or off.
    SetProfileEnabled(Profiles, bool),
}

/// Error for a rule that is no longer there.
fn missing(rule: &Rule) -> WfwcError {
    return WfwcError::Invalid(format!("the rule {:?} no longer exists", rule.name));
}

impl FakeFirewall {
    /// An empty firewall with Windows' out-of-the-box posture:
    /// enabled on all
    /// three profiles,
    /// inbound blocked,
    /// outbound allowed.
    /// That last part is the
    /// default this project exists to help change,
    /// so it is the honest starting
    /// point for tests.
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
    /// so the `doctor` path that warns
    /// about silently-ineffective local rules can be tested.
    pub fn with_modify_state(
        mut self,
        st: ModifyState,
    ) -> Self {
        self.modify_state = st;
        return self;
    }
}

impl Default for FakeFirewall {
    fn default() -> Self {
        return Self::new();
    }
}

impl FirewallBackend for FakeFirewall {
    fn list_rules(&self) -> Result<Vec<Rule>> {
        return Ok(self.rules.borrow().clone());
    }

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

    fn policy(&self) -> Result<Vec<ProfilePolicy>> {
        return Ok(self.policy.borrow().clone());
    }

    fn modify_state(&self) -> Result<ModifyState> {
        return Ok(self.modify_state);
    }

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

#[cfg(test)]
#[path = "backend_fake_tests.rs"]
mod tests;
