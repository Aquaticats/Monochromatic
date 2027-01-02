//! What:
//!     What one `run-commit --keep-machine` call asks of its machine,
//!     and the
//!     one plain line naming the first field that differs from what a kept
//!     machine was made for.
//! Why:
//!     A kept machine is taken only for the same ask,
//!     so the ask and its first
//!     difference must be exact.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keep-machine-ask.ts: keepMachineAskOf and keepMachineAskDifferenceOf
//! ```

/// What:
///     Why each thing the machine carries was asked for,
///     by kind.
/// Why:
///     The ask turns a non-empty reason list into one need name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NeedReasons = { android: string[]; npm: string[]; pinnedTools: string[]; rust: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NeedReasons {
    /// Reasons the command asked for the Android SDK.
    pub android: Vec<String>,
    /// Reasons the command asked for the Android NDK.
    pub android_ndk: Vec<String>,
    /// Reasons the command asked for the desktop,
    /// font,
    /// media and accessibility packages.
    pub desktop: Vec<String>,
    /// Reasons the command asked for only the JDK.
    pub java: Vec<String>,
    /// Reasons the command asked for the workspace's JavaScript dependencies.
    pub npm: Vec<String>,
    /// Reasons the command asked for the pinned tools.
    pub pinned_tools: Vec<String>,
    /// Reasons the command asked for the Qt QML runtime.
    pub qml: Vec<String>,
    /// Reasons the command asked for the Rust toolchain and C compiler.
    pub rust: Vec<String>,
    /// Reasons the command asked for the Windows Rust target and linker.
    pub windows_target: Vec<String>,
}

/// What:
///     The defaults one resolved call fills when it names no value.
/// Why:
///     The defaults live outside this folder,
///     so the caller hands them in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeepMachineDefaults = { defaultImage: string; defaultVcpus: number; gibPerVcpu: number; normalAccount: string };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct KeepMachineAskDefaults {
    /// Image a call that named none asks for.
    pub default_image: String,
    /// Processors a call that named none asks for.
    pub default_vcpus: f64,
    /// Memory in gibibytes each requested processor asks for.
    pub gib_per_vcpu: f64,
    /// Account a call that asked for the normal user runs as.
    pub normal_account: String,
}

/// What:
///     The resolved pieces of one call an ask is built from.
/// Why:
///     The call's parser leaves some values absent,
///     and the ask fills them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeepMachineCall = { asNormalUser?: boolean; image?: string; memoryGiB?: number; needs: RunCommitNeeds; vcpus?: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct KeepMachineCall {
    /// Whether the command runs as the normal account.
    pub as_normal_user: Option<bool>,
    /// Image the call named,
    /// or absent for the default.
    pub image: Option<String>,
    /// Memory the call named,
    /// or absent for the ratio's number.
    pub memory_gib: Option<f64>,
    /// What the command needs prepared.
    pub needs: NeedReasons,
    /// Processors the call named,
    /// or absent for the default floor.
    pub vcpus: Option<f64>,
}

/// What:
///     What one call asks of the machine it keeps.
/// Why:
///     Two calls take the same kept machine only when every field matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeepMachineAsk = { commandUser: string; image: string; memoryGiB: number; needs: readonly string[]; vcpus: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct KeepMachineAsk {
    /// Account the command runs as.
    pub command_user: String,
    /// Image the machine starts from.
    pub image: String,
    /// Memory in gibibytes the machine asks for.
    pub memory_gib: f64,
    /// Need names,
    /// sorted and without repeats.
    pub needs: Vec<String>,
    /// Processors the machine asks for.
    pub vcpus: f64,
}

/// What:
///     Sorts the need names by JavaScript's string order and drops each one
///     named twice.
/// Why:
///     The kept-machine lines compare and print needs in one stable order,
///     and
///     the TypeScript used `toSorted`,
///     which orders UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sortedNeedNamesOf(names: readonly string[]): readonly string[] {
///   return [...new Set(names)].toSorted();
/// }
/// ```
fn sorted_need_names_of(names: &[String]) -> Vec<String> {
    let mut unique: Vec<String> = Vec::new();
    for name in names {
        if !unique.contains(name) {
            unique.push(name.clone());
        }
    }
    unique.sort_by(|left, right| {
        return left.encode_utf16().cmp(right.encode_utf16());
    });
    return unique;
}

/// What:
///     Builds the ask of one resolved call,
///     filling the defaults its parser
///     leaves.
/// Why:
///     The ask shape is compared and stored for a kept machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepMachineAskOf(call: KeepMachineCall): KeepMachineAsk
/// ```
pub fn keep_machine_ask_of(
    call: &KeepMachineCall,
    defaults: &KeepMachineAskDefaults,
) -> KeepMachineAsk {
    // What: processors the call asks for, the default floor when it wrote none.
    // Why: memory and the stored ask both read this number.
    let processors = call.vcpus.unwrap_or(defaults.default_vcpus);
    // What: need names the command's reasons asked for, in kind order.
    // Why: sorting and deduplication happen after all kinds are collected.
    let mut need_names: Vec<String> = Vec::new();
    if !call.needs.android.is_empty() {
        need_names.push(String::from("android"));
    }
    if !call.needs.android_ndk.is_empty() {
        need_names.push(String::from("android-ndk"));
    }
    if !call.needs.desktop.is_empty() {
        need_names.push(String::from("desktop"));
    }
    if !call.needs.java.is_empty() {
        need_names.push(String::from("java"));
    }
    if !call.needs.npm.is_empty() {
        need_names.push(String::from("npm"));
    }
    if !call.needs.pinned_tools.is_empty() {
        need_names.push(String::from("pinned-tools"));
    }
    if !call.needs.qml.is_empty() {
        need_names.push(String::from("qml"));
    }
    if !call.needs.rust.is_empty() {
        need_names.push(String::from("rust"));
    }
    if !call.needs.windows_target.is_empty() {
        need_names.push(String::from("windows-target"));
    }
    return KeepMachineAsk {
        command_user: if call.as_normal_user == Some(true) {
            defaults.normal_account.clone()
        } else {
            String::from("root")
        },
        image: call
            .image
            .clone()
            .unwrap_or_else(|| return defaults.default_image.clone()),
        memory_gib: call
            .memory_gib
            .unwrap_or(processors * defaults.gib_per_vcpu),
        needs: sorted_need_names_of(need_names.as_slice()),
        vcpus: processors,
    };
}

/// What:
///     The one plain line naming the first field that differs between two asks.
/// Why:
///     A caller sees why this call rents a new machine instead of taking the
///     kept one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepMachineAskDifferenceOf({ asked, kept, name }): string
/// ```
pub fn keep_machine_ask_difference_of(
    asked: &KeepMachineAsk,
    kept: &KeepMachineAsk,
    name: &str,
) -> String {
    if kept.vcpus != asked.vcpus {
        return format!(
            "mvm: the machine kept for {name} has {} processors and this call asks for {}, so this call rents a new one",
            kept.vcpus, asked.vcpus
        );
    }
    if kept.memory_gib != asked.memory_gib {
        return format!(
            "mvm: the machine kept for {name} has {} GiB of memory and this call asks for {} GiB, so this call rents a new one",
            kept.memory_gib, asked.memory_gib
        );
    }
    if kept.image != asked.image {
        return format!(
            "mvm: the machine kept for {name} has image {} and this call asks for image {}, so this call rents a new one",
            kept.image, asked.image
        );
    }
    if kept.command_user != asked.command_user {
        return format!(
            "mvm: the machine kept for {name} runs the command as {} and this call asks for {}, so this call rents a new one",
            kept.command_user, asked.command_user
        );
    }
    // What: need names of the kept machine, sorted and without repeats.
    // Why: two asks with the same needs in another order are the same.
    let kept_needs = sorted_need_names_of(kept.needs.as_slice());
    // What: need names of this call, sorted and without repeats.
    // Why: two asks with the same needs in another order are the same.
    let asked_needs = sorted_need_names_of(asked.needs.as_slice());
    if kept_needs != asked_needs {
        // What: kept needs as the line lists them.
        // Why: an empty kept list is called "no needs", not an empty list.
        let kept_words = if kept_needs.is_empty() {
            String::from("no needs")
        } else {
            format!("the needs {}", kept_needs.join(", "))
        };
        // What: asked needs as the line lists them.
        // Why: an empty asked list is called "none".
        let asked_words = if asked_needs.is_empty() {
            String::from("none")
        } else {
            asked_needs.join(", ")
        };
        return format!(
            "mvm: the machine kept for {name} has {kept_words} and this call asks for {asked_words}, so this call rents a new one"
        );
    }
    return String::from("the same");
}
