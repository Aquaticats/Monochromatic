//! `FirewallBackend` over the real thing:
//! the `INetFwPolicy2` COM automation API
//! (`HNetCfg.FwPolicy2`),
//! reached through the `windows` crate.
//!
//! Why COM and not `netsh` or the `NetSecurity` PowerShell module:
//! no subprocess,
//! no output parsing,
//! no locale dependence,
//! and no ~1s process spawn on every call.
//! The cost is that this is the only file in the crate that is `unsafe`,
//! and that the API addresses rules by a non-unique display name — see `identity.rs` for how wfwc works around that.
//!
//! Enumeration lives in `backend_com_enum.rs`;
//! it is long enough to deserve its own file.

/// What:
///     `use std::marker::PhantomData;` imports `PhantomData` from Rust's standard marker-type module (`PhantomData`,
///     `Copy`,
///     `Send`).
/// Why:
///     This file needs `PhantomData` for its job:
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TypeScript's type system has no zero-sized marker type.
/// ```
use std::marker::PhantomData;
/// What:
///     `use std::mem::ManuallyDrop;` imports `ManuallyDrop` from Rust's standard low-level memory helpers (`ManuallyDrop`,
///     `replace`).
/// Why:
///     This file needs `ManuallyDrop` for its job:
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct TypeScript equivalent; values have no explicit destructor order.
/// ```
use std::mem::ManuallyDrop;

/// What:
///     `use windows::Win32::Foundation::VARIANT_BOOL;` imports `VARIANT_BOOL` from Microsoft's official `windows` crate binding for `windows::Win32::Foundation::VARIANT_BOOL`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `VARIANT_BOOL` for its job:
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::Foundation::VARIANT_BOOL;
/// What:
///     `use windows::Win32::NetworkManagement::WindowsFirewall::{ INetFwPolicy2, INetFwRule, INetFwRules, NET_FW_ACTION, NET_FW_MODIFY_STATE_GP_OVERRIDE, NET_FW_MODIFY_STATE_INBOUND_BLOCKED, NET_FW_PROFILE_TYPE2, NetFwPolicy2, NetFwRule, };` imports `INetFwPolicy2`,
///     `INetFwRule`,
///     `INetFwRules`,
///     `NET_FW_ACTION`,
///     `NET_FW_MODIFY_STATE_GP_OVERRIDE`,
///     `NET_FW_MODIFY_STATE_INBOUND_BLOCKED`,
///     `NET_FW_PROFILE_TYPE2`,
///     `NetFwPolicy2`,
///     `NetFwRule` from Microsoft's official `windows` crate binding for `windows::Win32::NetworkManagement::WindowsFirewall`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `INetFwPolicy2`,
///     `INetFwRule`,
///     `INetFwRules`,
///     `NET_FW_ACTION`,
///     `NET_FW_MODIFY_STATE_GP_OVERRIDE`,
///     `NET_FW_MODIFY_STATE_INBOUND_BLOCKED`,
///     `NET_FW_PROFILE_TYPE2`,
///     `NetFwPolicy2`,
///     `NetFwRule` for its job:
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::NetworkManagement::WindowsFirewall::{
    INetFwPolicy2,
    INetFwRule,
    INetFwRules,
    NET_FW_ACTION,
    NET_FW_MODIFY_STATE_GP_OVERRIDE,
    NET_FW_MODIFY_STATE_INBOUND_BLOCKED,
    NET_FW_PROFILE_TYPE2,
    NetFwPolicy2,
    NetFwRule,
};
/// What:
///     `use windows::Win32::System::Com::{ CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, };` imports `CLSCTX_INPROC_SERVER`,
///     `COINIT_MULTITHREADED`,
///     `CoCreateInstance`,
///     `CoInitializeEx`,
///     `CoUninitialize` from Microsoft's official `windows` crate binding for `windows::Win32::System::Com`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `CLSCTX_INPROC_SERVER`,
///     `COINIT_MULTITHREADED`,
///     `CoCreateInstance`,
///     `CoInitializeEx`,
///     `CoUninitialize` for its job:
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER,
    COINIT_MULTITHREADED,
    CoCreateInstance,
    CoInitializeEx,
    CoUninitialize,
};
/// What:
///     `use windows::core::BSTR;` imports `BSTR` from Microsoft's official `windows` crate binding for `windows::core::BSTR`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `BSTR` for its job:
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::core::BSTR;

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
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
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
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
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
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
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

/// A live connection to the host firewall.
///
/// # Threading
///
/// COM apartments are per-thread state,
/// so this type is deliberately **not** `Send`:
/// the `PhantomData<*const ()>` field makes the compiler reject any attempt to move it to another thread.
/// `CoInitializeEx` is called in `new`
/// and `CoUninitialize` in `Drop`,
/// and those must happen on the same thread — without the marker,
/// moving the value would unbalance them and leak the apartment.
///
/// The service therefore confines every firewall call to one dedicated worker thread and talks to it over a channel,
/// rather than sharing this value.
pub struct ComFirewall {
    /// Wrapped in `ManuallyDrop` to control drop ORDER,
    /// not to leak it.
    ///
    /// Rust runs `Drop::drop` for the struct first and only then drops the struct's fields.
    /// Releasing the COM apartment in that body would therefore
    /// happen *before* this interface pointer's own `Release` call — a
    /// use-after-free that shows up as an 0xC0000005 access violation at exit,
    /// after the program has already printed correct output.
    ///
    /// `ManuallyDrop` suppresses the automatic field drop so `Drop` below can release the interface explicitly,
    /// in the right order.
    /// It still `Deref`s to `INetFwPolicy2`,
    /// so method calls read unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // No analogue. GC languages have no drop order to get wrong;
    /// // the nearest cousin is remembering to close a handle before tearing
    /// // down the library that issued it.
    /// ```
    policy: ManuallyDrop<INetFwPolicy2>,
    /// A raw pointer is `!Send` and `!Sync`,
    /// and `PhantomData<T>` inherits those properties without occupying any space.
    /// This is the standard way to opt a struct out of auto-traits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // No analogue — TS has no concept of thread affinity in the type system,
    /// // so this invariant would have to live in a comment.
    /// ```
    _not_send: PhantomData<*const ()>,
}

/// What:
///     `impl ComFirewall` adds the inherent methods and constants of `ComFirewall`.
/// Why:
///     It gives `ComFirewall` the operations it needs for its job in this file:
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `ComFirewall`
/// ```
impl ComFirewall {
    /// Initialise COM on the current thread and bind to the firewall policy.
    pub fn new() -> Result<Self> {
        // SAFETY: CoInitializeEx is safe to call on any thread; calling it more
        // than once on the same thread is explicitly permitted (it refcounts)
        // as long as each call is matched by a CoUninitialize, which Drop does.
        unsafe {
            // Returns an HRESULT rather than a Result. S_FALSE means "already
            // initialised on this thread", which is a success, not an error —
            // treating it as failure would break any caller that had already
            // initialised COM for its own reasons.
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            if hr.is_err() {
                return Err(WfwcError::Com {
                    operation: "CoInitializeEx".into(),
                    hresult: hr.0,
                    message: "could not initialise COM on this thread".into(),
                });
            }
        }

        // SAFETY: NetFwPolicy2 is a documented in-process coclass; passing None
        // for the aggregate outer object is correct for a non-aggregated create.
        let policy: INetFwPolicy2 =
            unsafe { CoCreateInstance(&NetFwPolicy2, None, CLSCTX_INPROC_SERVER) }.map_err(
                |e| {
                    // A failure here almost always means the Windows Firewall
                    // service is stopped, which has a specific remedy, so it gets
                    // the specific error variant rather than the generic one.
                    return WfwcError::FirewallUnavailable(format!(
                        "CoCreateInstance(NetFwPolicy2) failed: {} (HRESULT 0x{:08X})",
                        e.message(),
                        e.code().0
                    ));
                },
            )?;

        return Ok(Self {
            policy: ManuallyDrop::new(policy),
            _not_send: PhantomData,
        });
    }

    /// The rule collection.
    /// Fetched per call rather than cached:
    /// the collection is a live view,
    /// and holding it across a mutation is asking for trouble.
    pub(crate) fn rules(&self) -> Result<INetFwRules> {
        return unsafe { self.policy.Rules() }
            .map_err(|e| return com_err("INetFwPolicy2::Rules", &e));
    }
}

/// What:
///     `impl Drop for ComFirewall` provides the `Drop` behavior for `ComFirewall`.
/// Why:
///     It releases the resources `ComFirewall` holds when a value of that type goes out of scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ComFirewall implements Drop { /* methods */ }
/// ```
impl Drop for ComFirewall {
    /// What:
    ///     `fn drop(&mut self)` computes `drop` as part of this file.
    /// Why:
    ///     This file needs `drop` to drop as part of its job:
    ///     `FirewallBackend` over the real thing:
    ///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
    ///     reached through the `windows` crate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function drop(this): void;
    /// ```
    fn drop(&mut self) {
        // Order is the whole point of this impl, and getting it backwards is not
        // a hypothetical: the first version of this code called CoUninitialize
        // here and left `policy` to drop afterwards, which crashed the process
        // with 0xC0000005 on exit *after* printing correct output.
        //
        // SAFETY (first call): `policy` is never touched again — this is the
        // last use of the field, and `ManuallyDrop::drop` is called exactly
        // once because `Drop::drop` itself runs at most once.
        //
        // SAFETY (second call): balances the `CoInitializeEx` in `new`, on the
        // same thread, because `ComFirewall` is `!Send` and so cannot have moved.
        // By this point no interface pointer derived from the apartment is live.
        unsafe {
            ManuallyDrop::drop(&mut self.policy);
            CoUninitialize();
        }
    }
}

/// What:
///     `impl ComFirewall` adds the inherent methods and constants of `ComFirewall`.
/// Why:
///     It gives `ComFirewall` the operations it needs for its job in this file:
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `ComFirewall`
/// ```
impl ComFirewall {
    /// The COM object behind one rule,
    /// matched on every property.
    fn object(
        &self,
        rule: &Rule,
    ) -> Result<INetFwRule> {
        return crate::backend_com_enum::objects(self)?
            .into_iter()
            .find(|(_, read)| return read == rule)
            .map(|(object, _)| return object)
            .ok_or_else(|| {
                return WfwcError::Invalid(format!("the rule {:?} no longer exists", rule.name));
            });
    }
}

/// "Run as administrator" for an access error,
/// otherwise the COM error itself.
fn denied_or(
    doing: &'static str,
    operation: &str,
    error: &windows::core::Error,
) -> WfwcError {
    if error.code().0 == HRESULT_ACCESS_DENIED {
        return WfwcError::NotElevated(doing);
    }
    return com_err(operation, error);
}

/// Fold a `windows::core::Error` into our error type,
/// tagging it with the operation that produced it.
/// Without the tag,
/// an `E_ACCESSDENIED` is uninterpretable:
/// from `Rules.Add` it means "not elevated",
/// from `CoCreateInstance` it means something far stranger.
pub(crate) fn com_err(
    operation: &str,
    e: &windows::core::Error,
) -> WfwcError {
    return WfwcError::Com {
        operation: operation.to_string(),
        hresult: e.code().0,
        message: e.message(),
    };
}

/// `VARIANT_BOOL` is the OLE automation boolean:
/// -1 is true,
/// 0 is false.
/// Not a Rust `bool`,
/// and notably not "nonzero is true" — writing 1 into one of these
/// is a real bug that some APIs accept and others reject.
pub(crate) const fn vbool(b: bool) -> VARIANT_BOOL {
    return VARIANT_BOOL(if b { -1 } else { 0 });
}

/// What:
///     `pub(crate) const fn vbool_to_bool(v: VARIANT_BOOL) -> bool` computes `vbool to bool` as part of this file.
/// Why:
///     This file needs `vbool_to_bool` to vbool to bool as part of its job:
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function vbool_to_bool(v: VARIANT_BOOL): boolean;
/// ```
pub(crate) const fn vbool_to_bool(v: VARIANT_BOOL) -> bool {
    return v.0 != 0;
}

/// `BSTR` -> `String`,
/// mapping the empty string to `None`.
///
/// The firewall returns an empty BSTR rather than a null one for unset optional properties like `ApplicationName`,
/// so "" and "absent" are the same thing and the model should not pretend otherwise.
pub(crate) fn opt_string(b: BSTR) -> Option<String> {
    let s = b.display().to_string();
    if s.is_empty() {
        return None;
    } else {
        return Some(s);
    }
}

/// What:
///     `impl FirewallBackend for ComFirewall` provides the `FirewallBackend` behavior for `ComFirewall`.
/// Why:
///     It implements the firewall backend methods the reconciler calls so `ComFirewall` can stand in for a real firewall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ComFirewall implements FirewallBackend { /* methods */ }
/// ```
impl FirewallBackend for ComFirewall {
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
        // Enumeration is involved enough to live next door.
        return crate::backend_com_enum::enumerate(self);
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
        // SAFETY: NetFwRule is a documented coclass; the returned interface is
        // owned by us until it is handed to Rules.Add, which AddRefs it.
        let rule: INetFwRule = unsafe { CoCreateInstance(&NetFwRule, None, CLSCTX_INPROC_SERVER) }
            .map_err(|e| return com_err("CoCreateInstance(NetFwRule)", &e))?;

        crate::backend_com_properties::write_rule(&rule, new)?;

        let rules = self.rules()?;
        return unsafe { rules.Add(&rule) }.map_err(|e| {
            // E_ACCESSDENIED here is overwhelmingly "not running elevated", and
            // that deserves the actionable message rather than a raw HRESULT.
            if e.code().0 == HRESULT_ACCESS_DENIED {
                return WfwcError::NotElevated("adding a firewall rule");
            } else {
                return com_err("INetFwRules::Add", &e);
            }
        });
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
        let rules = self.rules()?;
        let bstr = BSTR::from(name);
        let mut removed = 0usize;

        // Loop, do not call once. The COM API permits duplicate display names,
        // and the documentation for Remove says nothing about what happens when
        // several rules match — empirically it removes one per call. The trait
        // contract is "make no rule with this name exist", so the only correct
        // implementation is to remove until lookup fails.
        //
        // The bound is a safety net against a pathological Remove that reports
        // success without removing anything, which would otherwise spin forever.
        /// What:
        ///     `const MAX_DUPLICATES: usize = 1024` is a safety bound on how many rules `remove_by_name` removes in one call;
        ///     `usize` is the count type the `removed` counter uses.
        /// Why:
        ///     It stops the remove loop from spinning forever if a pathological `Remove` reports success without removing anything.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const MAX_DUPLICATES = 1024;
        /// ```
        const MAX_DUPLICATES: usize = 1024;
        while removed < MAX_DUPLICATES {
            // Item() is the existence probe. It returns an error (not a null)
            // when nothing matches, which is the loop's exit condition.
            if unsafe { rules.Item(&bstr) }.is_err() {
                return Ok(removed);
            }
            unsafe { rules.Remove(&bstr) }.map_err(|e| {
                if e.code().0 == HRESULT_ACCESS_DENIED {
                    return WfwcError::NotElevated("removing a firewall rule");
                } else {
                    return com_err("INetFwRules::Remove", &e);
                }
            })?;
            removed += 1;
        }

        return Err(WfwcError::Malformed {
            what: "rule set".into(),
            detail: format!(
                "more than {MAX_DUPLICATES} rules named {name:?} — refusing to keep removing"
            ),
        });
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
        let object = self.object(rule)?;
        // SAFETY: property setter on a live interface.
        return unsafe { object.SetEnabled(vbool(enabled)) }.map_err(|e| {
            return denied_or("changing a firewall rule", "INetFwRule::SetEnabled", &e);
        });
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
        // The collection deletes by display name only, and names repeat.
        // Renaming this one object to a name nothing else has makes the delete hit it alone.
        let object = self.object(rule)?;
        let temporary =
            BSTR::from(format!("wfwc-deleting-{}", crate::identity::new_id()?).as_str());
        // SAFETY: property setter on a live interface.
        unsafe { object.SetName(&temporary) }
            .map_err(|e| return denied_or("removing a firewall rule", "INetFwRule::SetName", &e))?;
        let rules = self.rules()?;
        // SAFETY: removal by name from the live collection.
        if let Err(error) = unsafe { rules.Remove(&temporary) } {
            // SAFETY: restores the name changed above.
            unsafe { object.SetName(&BSTR::from(rule.name.as_str())) }
                .map_err(|e| return com_err("INetFwRule::SetName", &e))?;
            return Err(denied_or(
                "removing a firewall rule",
                "INetFwRules::Remove",
                &error,
            ));
        }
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
        // SAFETY: parameterised property setter for one concrete profile.
        return unsafe {
            self.policy
                .put_FirewallEnabled(NET_FW_PROFILE_TYPE2(profile.0), vbool(enabled))
        }
        .map_err(|e| {
            return denied_or(
                "turning the firewall on or off",
                "INetFwPolicy2::put_FirewallEnabled",
                &e,
            );
        });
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
        // Enumerated explicitly rather than via NET_FW_PROFILE2_ALL: the
        // sentinel is valid when *writing* a rule's Profiles mask, but these
        // getters take one concrete profile at a time.
        /// What:
        ///     `const PROFILES: [Profiles; 3]` lists the three concrete profiles (`DOMAIN`,
        ///     `PRIVATE`,
        ///     `PUBLIC`) as a fixed-size array rather than a `Vec`.
        /// Why:
        ///     The policy getters take one concrete profile at a time,
        ///     so the loop needs exactly these three in a fixed order.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const PROFILES = [Profiles.DOMAIN, Profiles.PRIVATE, Profiles.PUBLIC];
        /// ```
        const PROFILES: [Profiles; 3] = [Profiles::DOMAIN, Profiles::PRIVATE, Profiles::PUBLIC];
        let mut out = Vec::with_capacity(PROFILES.len());

        for p in PROFILES {
            let t = NET_FW_PROFILE_TYPE2(p.0);
            let enabled = unsafe { self.policy.get_FirewallEnabled(t) }
                .map_err(|e| return com_err("INetFwPolicy2::get_FirewallEnabled", &e))?;
            let inbound = unsafe { self.policy.get_DefaultInboundAction(t) }
                .map_err(|e| return com_err("INetFwPolicy2::get_DefaultInboundAction", &e))?;
            let outbound = unsafe { self.policy.get_DefaultOutboundAction(t) }
                .map_err(|e| return com_err("INetFwPolicy2::get_DefaultOutboundAction", &e))?;

            out.push(ProfilePolicy {
                profile: p,
                enabled: vbool_to_bool(enabled),
                default_inbound: Action::from_com(inbound.0)
                    .ok_or_else(|| return unknown_action(inbound.0))?,
                default_outbound: Action::from_com(outbound.0)
                    .ok_or_else(|| return unknown_action(outbound.0))?,
            });
        }
        return Ok(out);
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
        let st = unsafe { self.policy.LocalPolicyModifyState() }
            .map_err(|e| return com_err("INetFwPolicy2::LocalPolicyModifyState", &e))?;

        return Ok(if st == NET_FW_MODIFY_STATE_GP_OVERRIDE {
            ModifyState::GroupPolicyOverride
        } else if st == NET_FW_MODIFY_STATE_INBOUND_BLOCKED {
            ModifyState::InboundBlocked
        } else {
            ModifyState::Ok
        });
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
        let t = NET_FW_PROFILE_TYPE2(profile.0);
        let a = NET_FW_ACTION(action.as_com());
        // `put_`, not `Set`. windows-rs names a COM property setter `SetX` only
        // when the property takes no index argument; a *parameterised* property
        // like this one (indexed by profile) becomes `get_X` / `put_X`. Compare
        // `INetFwRule::SetName` above, which is unparameterised.
        let r = match dir {
            Direction::In => unsafe { self.policy.put_DefaultInboundAction(t, a) },
            Direction::Out => unsafe { self.policy.put_DefaultOutboundAction(t, a) },
        };
        return r.map_err(|e| {
            if e.code().0 == HRESULT_ACCESS_DENIED {
                return WfwcError::NotElevated("changing the firewall default action");
            } else {
                return com_err("INetFwPolicy2::put_Default*Action", &e);
            }
        });
    }
}

/// `E_ACCESSDENIED`.
/// Spelled out rather than imported because the `windows`
/// crate exposes it as an `HRESULT` newtype and we compare against the raw i32.
const HRESULT_ACCESS_DENIED: i32 = -2147024891; // 0x80070005

/// What:
///     `fn unknown_action(v: i32) -> WfwcError` computes `unknown action` as part of this file.
/// Why:
///     This file needs `unknown_action` to unknown action as part of its job:
///     `FirewallBackend` over the real thing:
///     the `INetFwPolicy2` COM automation API (`HNetCfg.FwPolicy2`),
///     reached through the `windows` crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unknown_action(v: i32): WfwcError;
/// ```
fn unknown_action(v: i32) -> WfwcError {
    return WfwcError::Malformed {
        what: "default action".into(),
        detail: format!("firewall reported NET_FW_ACTION value {v}, which wfwc does not model"),
    };
}
