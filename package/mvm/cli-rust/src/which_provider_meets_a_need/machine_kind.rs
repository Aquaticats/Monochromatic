//! What:
//!     The kind of machine a job runs in,
//!     from the needs it declares.
//! Why:
//!     A job that declares no need runs in a container;
//!     any declared need keeps it on a virtual machine,
//!     and an unknown need is refused by name.

/// Every need a job may declare,
/// in the order a refusal lists them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const VIRTUAL_MACHINE_NEEDS = ['own-kernel', 'kernel-modules', 'kvm', 'graphics-card', 'nested-podman', 'container-kernel-missing-system-call'];
/// ```
pub const VIRTUAL_MACHINE_NEEDS: &[&str] = &[
    "own-kernel",
    "kernel-modules",
    "kvm",
    "graphics-card",
    "nested-podman",
    "container-kernel-missing-system-call",
];

/// The kind of machine a job runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MachineKind = 'container' | 'virtual-machine';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MachineKind {
    /// A container on a host that offers one.
    Container,
    /// A virtual machine,
    /// asked for by a declared need.
    VirtualMachine,
}

/// The words today's program prints for each machine kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// kind === 'container' ? 'container' : 'virtual-machine'
/// ```
impl MachineKind {
    /// The word today's program gives this kind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kind === 'container' ? 'container' : 'virtual-machine'
    /// ```
    #[must_use]
    pub fn as_str(self) -> &'static str {
        // What: `match` picks the word for the one kind given.
        // Why:  callers print and compare today's words, not Rust names.
        return match self {
            MachineKind::Container => "container",
            MachineKind::VirtualMachine => "virtual-machine",
        };
    }
}

/// Whether `value` names a virtual-machine need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isVirtualMachineNeed('kvm'); // true
/// ```
#[must_use]
pub fn is_virtual_machine_need(value: &str) -> bool {
    // What: `contains` asks whether the need list holds this word,
    //       with `&value` lending the word without handing over its text.
    // Why:  validation reads the same list the refusal names.
    return VIRTUAL_MACHINE_NEEDS.contains(&value);
}

/// Validate every declared need,
/// refusing the first unknown word by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// validateVirtualMachineNeeds(['kvm']); // ['kvm']
/// ```
pub fn validate_virtual_machine_needs(needs: &[&str]) -> Result<Vec<String>, String> {
    // What: each declared word is checked in turn and borrowed into an owned list.
    // Why:  the first unknown word stops the job with today's sentence.
    let mut valid: Vec<String> = Vec::new();
    for need in needs {
        // What: `need` is one declared word, lent by the loop.
        // Why:  the refusal names this word exactly as the caller wrote it.
        if !is_virtual_machine_need(need) {
            // What: `Err(format!(...))` builds the failure sentence as owned text;
            //       `join` writes the six known words with ', ' between them.
            // Why:  a wrong need word must say which words are accepted.
            return Err(format!(
                "unknown machine need \"{need}\": declare one of {}, or none to run in a container",
                VIRTUAL_MACHINE_NEEDS.join(", ")
            ));
        }
        // What: `push` adds this word to the answer list.
        // Why:  a fully declared list comes back unchanged.
        valid.push(String::from(*need));
    }
    // What: `Ok(valid)` hands back the checked words as the success case.
    // Why:  the caller keeps the needs it declared, now known.
    return Ok(valid);
}

/// The machine kind a job's declared needs ask for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// machineKindForNeeds(['kvm']); // 'virtual-machine'
/// ```
#[must_use]
pub fn machine_kind_for_needs(needs: &[&str]) -> MachineKind {
    // What: `is_empty` asks whether the caller declared no need at all.
    // Why:  today's rule asks for a virtual machine only when a need was declared,
    //       and does not check the words here; validation does that.
    return if needs.is_empty() {
        MachineKind::Container
    } else {
        MachineKind::VirtualMachine
    };
}
