//! An in-memory `FirewallBackend` for tests.
//!
//! This is what makes the reconciler testable: ownership precedence, the diff
//! algorithm, and the guard rails are all pure logic, and none of them should
//! require an elevated shell or a real firewall to exercise. It also runs on
//! non-Windows hosts, so `cargo test` is not gated on the platform.
//!
//! It deliberately reproduces two hostile behaviours of the real API rather than
//! being a friendly idealisation — a fake that is nicer than reality hides
//! exactly the bugs it exists to catch:
//!
//! * duplicate display names are allowed;
//! * `remove_by_name` removes *all* matches.

use std::cell::RefCell;

use crate::backend::{FirewallBackend, ModifyState, NewRule, ProfilePolicy};
use crate::error::Result;
use crate::model::{Action, Direction, Profiles, Rule};

/// In-memory firewall.
///
/// What:   `RefCell<T>` moves borrow checking from compile time to run time,
///         so `&self` methods can still mutate the contents. Borrowing it
///         mutably twice at once panics instead of failing to compile.
/// Why:    `FirewallBackend` takes `&self` (the real backend mutates the OS, not
///         itself), so the fake needs interior mutability to record writes.
/// TS map: nothing — JS objects are always mutable through any reference. The
///         Rust default is the opposite, and RefCell is the opt-out.
pub struct FakeFirewall {
    rules: RefCell<Vec<Rule>>,
    policy: RefCell<Vec<ProfilePolicy>>,
    modify_state: ModifyState,
    /// Every call to `add_rule` / `remove_by_name`, in order. Tests assert on
    /// this to prove a dry run wrote nothing, or that a plan applied in the
    /// expected sequence.
    pub calls: RefCell<Vec<Call>>,
}

/// A recorded mutation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Call {
    Add(String),
    Remove(String),
    SetDefault(Profiles, Direction, Action),
}

impl FakeFirewall {
    /// An empty firewall with Windows' out-of-the-box posture: enabled on all
    /// three profiles, inbound blocked, outbound allowed. That last part is the
    /// default this project exists to help change, so it is the honest starting
    /// point for tests.
    pub fn new() -> Self {
        let profiles = [Profiles::DOMAIN, Profiles::PRIVATE, Profiles::PUBLIC]
            .into_iter()
            .map(|profile| ProfilePolicy {
                profile,
                enabled: true,
                default_inbound: Action::Block,
                default_outbound: Action::Allow,
            })
            .collect();

        Self {
            rules: RefCell::new(Vec::new()),
            policy: RefCell::new(profiles),
            modify_state: ModifyState::Ok,
            calls: RefCell::new(Vec::new()),
        }
    }

    /// Seed a rule without recording a call, for arranging test preconditions.
    pub fn seed(&self, rule: Rule) {
        self.rules.borrow_mut().push(rule);
    }

    /// Snapshot of current rules, for assertions.
    pub fn snapshot(&self) -> Vec<Rule> {
        self.rules.borrow().clone()
    }

    /// Simulate a Group Policy-managed machine, so the `doctor` path that warns
    /// about silently-ineffective local rules can be tested.
    pub fn with_modify_state(mut self, st: ModifyState) -> Self {
        self.modify_state = st;
        self
    }
}

impl Default for FakeFirewall {
    fn default() -> Self {
        Self::new()
    }
}

impl FirewallBackend for FakeFirewall {
    fn list_rules(&self) -> Result<Vec<Rule>> {
        Ok(self.rules.borrow().clone())
    }

    fn add_rule(&self, new: &NewRule) -> Result<()> {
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
        });
        Ok(())
    }

    fn remove_by_name(&self, name: &str) -> Result<usize> {
        self.calls
            .borrow_mut()
            .push(Call::Remove(name.to_string()));
        let mut rules = self.rules.borrow_mut();
        let before = rules.len();
        rules.retain(|r| r.name != name);
        Ok(before - rules.len())
    }

    fn policy(&self) -> Result<Vec<ProfilePolicy>> {
        Ok(self.policy.borrow().clone())
    }

    fn modify_state(&self) -> Result<ModifyState> {
        Ok(self.modify_state)
    }

    fn set_default_action(&self, profile: Profiles, dir: Direction, action: Action) -> Result<()> {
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
        Ok(())
    }
}

#[cfg(test)]
#[path = "backend_fake_tests.rs"]
mod tests;
