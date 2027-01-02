//! What:
//!     Builds the sizes and the `podman create` words both programs give Podman.
//! Why:
//!     The create answer and the words it sends stay apart so each file stays short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/podman/create.ts: podmanAllocation and the args array
//! ```

/// Import the shared disk-weight arguments.
/// What:
///     `disk_weight_arguments` builds the two weight options or none when the machine lacks `io.weight`.
///     Its sibling is `diskWeightArguments` in `package/container-limit/core`.
/// Why:
///     Every started container carries the shared bounds and both programs pass the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { diskWeightArguments } from '@monochromatic-dev/container-limit-core/ts';
/// ```
use crate::podman::podman_create_disk_weight::disk_weight_arguments;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and standard error destination.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The shared disk-weight arguments read the caller's switch and write its absence note there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Container allocation floor for vCPUs when the caller wrote none,
/// copied from `DEFAULT_FLOOR_VCPUS` in `package/mvm/cli/src/backend/size-request.ts:198`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_CONTAINER_VCPUS = 4;
/// ```
pub(crate) const DEFAULT_CONTAINER_VCPUS: u64 = 4;

/// Container allocation floor for memory in GiB when the caller wrote none,
/// copied from `DEFAULT_FLOOR_MEMORY_GIB` in `package/mvm/cli/src/backend/size-request.ts:214`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_CONTAINER_MEMORY_GIB = 8;
/// ```
pub(crate) const DEFAULT_CONTAINER_MEMORY_GIB: u64 = 8;

/// Smallest memory a Podman container gets in MiB,
/// copied from `MINIMUM_PODMAN_MEMORY_MIB` in `package/mvm/cli/src/backend/podman/create.ts:42`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_PODMAN_MEMORY_MIB = 128;
/// ```
const MINIMUM_PODMAN_MEMORY_MIB: f64 = 128.0;

/// Mebibytes in one gibibyte,
/// copied from `MEBIBYTES_PER_GIBIBYTE` in `package/mvm/cli/src/backend/podman/create.ts:38`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEBIBYTES_PER_GIBIBYTE = 1024;
/// ```
const MEBIBYTES_PER_GIBIBYTE: f64 = 1024.0;

/// Format a Podman memory size in MiB as today's program writes it,
/// including the `m` suffix.
/// What:
///     `fn memory_word(memory_gib: u64) -> String` multiplies the GiB by 1024,
///     rounds as JavaScript's `Math.round` does,
///     keeps at least the minimum MiB,
///     and appends `m`.
///     Its sibling is `podmanAllocation` in today's program.
/// Why:
///     Podman is given exactly the memory word today's program gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const memoryWord = (gib) => `${String(Math.max(128, Math.round(gib * 1024)))}m`;
/// ```
pub(crate) fn memory_word(memory_gib: u64) -> String {
    let raw_mib: f64 = (memory_gib as f64 * MEBIBYTES_PER_GIBIBYTE).round();
    let chosen_mib: f64 = raw_mib.max(MINIMUM_PODMAN_MEMORY_MIB);
    return format!("{chosen_mib:.0}m");
}

/// Word today's program prints for a command status,
/// or `without a status` when the program died by a signal.
/// What:
///     `fn status_word(status: Option<i32>) -> String` reads the status or substitutes today's phrase.
///     Its sibling is the deadline phrase for a timed out command.
/// Why:
///     Both failed create and failed start messages print the same status phrase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statusWord = (status) => String(status ?? 'without a status');
/// ```
pub(crate) fn status_word(status: Option<i32>) -> String {
    return match status {
        Some(code) => format!("{code}"),
        None => String::from("without a status"),
    };
}

/// Build the `podman create` words today's program asks for.
/// What:
///     `fn create_words(...) -> Vec<String>` builds the labels,
///     sizes,
///     shared disk-weight arguments,
///     image and idle command in today's order.
///     Its sibling is today's `args` array inside `podmanCreate`.
/// Why:
///     Podman receives the same words word for word from both programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = ['create', '--name', fullName, '--label', 'mvm=true', '--label', `mvm-name=${name}`, '--cpus', String(processors), '--memory', `${memoryMiB}m`, ...diskWeightArguments(), image, 'sleep', 'infinity'];
/// ```
pub(crate) fn create_words(
    who: &WhoAsked,
    name: &str,
    full_name: &str,
    vcpus: u64,
    memory_gib: u64,
    image: &str,
) -> Vec<String> {
    let mut words: Vec<String> = vec![
        String::from("create"),
        String::from("--name"),
        String::from(full_name),
        String::from("--label"),
        String::from("mvm=true"),
        String::from("--label"),
        format!("mvm-name={name}"),
        String::from("--cpus"),
        format!("{vcpus}"),
        String::from("--memory"),
        memory_word(memory_gib),
    ];
    let weight_arguments: Vec<String> = disk_weight_arguments(who);
    for argument in weight_arguments {
        words.push(argument);
    }
    words.push(String::from(image));
    words.push(String::from("sleep"));
    words.push(String::from("infinity"));
    return words;
}
