//! What:
//!  The image a rented gate's machine is made from and the two lines a call prints about it.
//! Why:
//!  A gate's containers run on the machine's own kernel,
//!  so OVHcloud boots the catalogue Ubuntu 26.04 while the other backends keep their Ubuntu 24.04 defaults.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateMachineCreateWords, gateMachineImageLineOf, gateMachineKernelLineOf } from './native-rented-gate-machine-image.ts';
//! ```

/// What:
///  `GuestBackendKind` is the typed backend kind choosing the image words and line.
/// Why:
///  The TypeScript image functions read only `backend.kind`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { GuestBackendKind } from './rented_options_guest_backend_kind.rs';
/// ```
use crate::rented_options_guest_backend_kind::GuestBackendKind;
/// What:
///  `gate_machine_size_words` supplies the size flags appended after any image word.
/// Why:
///  The recipe reads image words and size words in the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gate_machine_size_words } from './rented_options_machine_size.rs';
/// ```
use crate::rented_options_machine_size::gate_machine_size_words;
/// What:
///  `gate_machine_delete_after_words` supplies the `--delete-after` words Google Cloud's create takes.
/// Why:
///  the create words combine image,
///  size and the provider deletion option,
///  and the deletion time depends on the call's checks deadline and whether it keeps the machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gate_machine_delete_after_words } from './rented_options_machine_size.rs';
/// ```
use crate::rented_options_machine_size::gate_machine_delete_after_words;
/// What:
///  `DEFAULT_CHECKS_DEADLINE_SECONDS` is the checks deadline a call gets when the line names none.
/// Why:
///  the one-argument create words builder stands for a default call,
///  so it uses the parser's own default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_CHECKS_DEADLINE_SECONDS } from './rented_options_command_line.rs';
/// ```
use crate::rented_options_command_line::DEFAULT_CHECKS_DEADLINE_SECONDS;

/// What:
///  `RENTED_GATE_GUEST_IMAGE` is the OVHcloud catalogue image the gate's kernel controls need.
/// Why:
///  Its kernel answers `NS_GET_ID` and `statmount(2)`'s source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RENTED_GATE_GUEST_IMAGE = 'Ubuntu 26.04';
/// ```
pub const RENTED_GATE_GUEST_IMAGE: &str = "Ubuntu 26.04";
/// What:
///  `RENTED_GATE_GCLOUD_GUEST_IMAGE` is Google Cloud's default Ubuntu 24.04 image family.
/// Why:
///  A GCloud gate machine boots this family from `ubuntu-os-cloud`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RENTED_GATE_GCLOUD_GUEST_IMAGE = 'ubuntu-2404-lts-amd64';
/// ```
pub const RENTED_GATE_GCLOUD_GUEST_IMAGE: &str = "ubuntu-2404-lts-amd64";

/// What:
///  `gate_machine_create_words_with` builds the image,
///  size and deletion words for the guest recipe's create step.
/// Why:
///  Only OVHcloud takes `--guest-image`;
///  every backend then takes the direct size floors where it has no flavor environment;
///  and only Google Cloud takes `--delete-after` with a time derived from the call's own deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateMachineCreateWordsWith({ backend, checksDeadlineSeconds, keepMachine }) {
///   return [
///     ...(backend.kind === 'ovh' ? ['--guest-image', RENTED_GATE_GUEST_IMAGE] : []),
///     ...gateMachineSizeWords({ backend }),
///     ...gateMachineDeleteAfterWords({ backend, checksDeadlineSeconds, keepMachine }),
///   ];
/// }
/// ```
pub fn gate_machine_create_words_with(
    backend: GuestBackendKind,
    checks_deadline_seconds: f64,
    keep_machine: bool,
) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    if backend == GuestBackendKind::Ovh {
        words.push("--guest-image".to_string());
        words.push(RENTED_GATE_GUEST_IMAGE.to_string());
    }
    let size_words: Vec<String> = gate_machine_size_words(backend);
    for word in size_words {
        words.push(word);
    }
    let delete_after_words: Vec<String> = gate_machine_delete_after_words(
        backend,
        checks_deadline_seconds,
        keep_machine,
    );
    for word in delete_after_words {
        words.push(word);
    }
    return words;
}

/// What:
///  `gate_machine_create_words` builds the create words for a call that names no deadline and keeps no machine.
/// Why:
///  old callers and reference fixtures pass only the backend kind,
///  and they get the parser's default checks deadline and the destroy-at-end choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateMachineCreateWords({ backend }) {
///   return gateMachineCreateWordsWith({ backend, checksDeadlineSeconds: DEFAULT_CHECKS_DEADLINE_SECONDS, keepMachine: false });
/// }
/// ```
pub fn gate_machine_create_words(backend: GuestBackendKind) -> Vec<String> {
    return gate_machine_create_words_with(
        backend,
        DEFAULT_CHECKS_DEADLINE_SECONDS as f64,
        false,
    );
}

/// What:
///  `gate_machine_image_line_of` returns the line stating the image a call made or met its machine with.
/// Why:
///  The line is printed on every call because every call's containers run on that machine's kernel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateMachineImageLineOf({ backend, name }) { /* one sentence per backend kind */ }
/// ```
pub fn gate_machine_image_line_of(
    backend: GuestBackendKind,
    name: &str,
) -> String {
    return match backend {
        GuestBackendKind::Ovh => format!(
            "git-policy rented gate: '{name}' is made from the catalogue's {RENTED_GATE_GUEST_IMAGE}, the image whose kernel answers NS_GET_ID and statmount(2)'s source; its procfs rule still refuses a procfs of a namespace's own (the measurements are in package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md)"
        ),
        GuestBackendKind::Beam => format!(
            "git-policy rented gate: '{name}' is made from Beam's own default Ubuntu 24.04 image, and its containers run on the guest kernel this call reads and prints below; controls that need a filesystem the kernel lacks are named as not run in the verdict (the measurements are in package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md)"
        ),
        GuestBackendKind::Gcloud => format!(
            "git-policy rented gate: '{name}' is made from Google Cloud's {RENTED_GATE_GCLOUD_GUEST_IMAGE} Ubuntu 24.04 image family, and its containers run on the guest kernel this call reads and prints below; controls that need a filesystem the kernel lacks are named as not run in the verdict (the measurements are in package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md)"
        ),
        GuestBackendKind::LocalBeamGcloud => format!(
            "git-policy rented gate: '{name}' is made from the Ubuntu 24.04 image of the provider the virtual provider chooses: libvirt's default, Beam's own default, or Google Cloud's {RENTED_GATE_GCLOUD_GUEST_IMAGE} family, and its containers run on the guest kernel this call reads and prints below; controls that need a filesystem the kernel lacks are named as not run in the verdict (the measurements are in package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md)"
        ),
        GuestBackendKind::Libvirt => format!(
            "git-policy rented gate: '{name}' is made from the libvirt default Ubuntu 24.04 image, and its containers run on the guest kernel this call reads and prints below"
        ),
    };
}

/// What:
///  `gate_machine_kernel_line_of` returns the line printing the kernel release the machine answered.
/// Why:
///  A provider may move a catalogue image,
///  so the call prints the kernel actually booted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateMachineKernelLineOf({ release }) {
///   return `git-policy rented gate: the machine boots kernel ${release}, which is the kernel its containers run on and the one the gate's controls ask`;
/// }
/// ```
pub fn gate_machine_kernel_line_of(release: &str) -> String {
    return format!(
        "git-policy rented gate: the machine boots kernel {release}, which is the kernel its containers run on and the one the gate's controls ask"
    );
}
