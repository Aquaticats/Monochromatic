//! What:
//!     Reads the floors in effect for a Google Cloud sizes listing and describes them in today's words.
//! Why:
//!     The listing filters machine types by these floors and prints the same words a create uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/size-request.ts and memory-for-a-rented-machine.ts
//! ```

/// Import the floors record and the fixed numbers the defaults use.
/// What:
///     `Floors` holds the vCPU,
///     memory and disk floors and whether the default set them;
///     `DEFAULT_FLOOR_VCPUS`,
///     `DEFAULT_FLOOR_MEMORY_GIB` and `MEMORY_GIB_PER_VCPU` are the numbers a create defaults to.
///     Their sibling is the caller's raw option values,
///which this module receives as arguments.
/// Why:
///     The defaults and the ratio are written once for every backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_FLOOR_VCPUS, DEFAULT_FLOOR_MEMORY_GIB, MEMORY_GIB_PER_VCPU } from './size-request.ts';
/// ```
use crate::prices_and_sizes::sizes_settings::{
    DEFAULT_FLOOR_MEMORY_GIB,
    DEFAULT_FLOOR_VCPUS,
    Floors,
    MEMORY_GIB_PER_VCPU,
};

/// Import the kept machine type record the floors test.
/// What:
///     `KeptMachineType` holds the vCPUs and memory one offered type carries.
///     Its sibling is the floors record that the type is compared against.
/// Why:
///     The floors filter compares each type's numbers with the floors in effect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GcloudMachineType } from './types.ts';
/// ```
use crate::files_and_records_of_this_computer::kept_machine_types_file::KeptMachineType;

/// Convert one caller's whole-number option to the float the floors read.
/// What:
///     `fn count_as_f64(count: u64) -> f64` widens an unsigned 64-bit count to a float.
///     Its sibling is the optional floors the caller's numbers become.
/// Why:
///     Every floor and description option converts its number the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countAsF64(count: number): number { return count; }
/// ```
fn count_as_f64(count: u64) -> f64 {
    return count as f64;
}

/// Read the floors in effect from the numbers the caller wrote.
/// What:
///     `fn floors_in_effect(vcpus_option, memory_option, disk_option) -> Floors` fills the default
///     4 vCPUs and 8 GiB only when neither vCPUs nor memory was written,
///     and fills memory as two GiB per vCPU when vCPUs was written alone.
///     Its sibling is today's `floorsInEffect`.
/// Why:
///     The listing filters and describes the same floors a create would use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function floorsInEffect({ named: false, request }): SizeFloors { ... }
/// ```
pub(crate) fn floors_in_effect(
    vcpus_option: Option<u64>,
    memory_option: Option<u64>,
    disk_option: Option<u64>,
) -> Floors {
    // The caller's vCPU floor, converted when they named one.
    let vcpus: Option<f64> = vcpus_option.map(count_as_f64);
    // The disk floor, converted from the caller's number when they named one.
    let disk: Option<f64> = disk_option.map(count_as_f64);
    if vcpus_option.is_some() || memory_option.is_some() {
        // What: processors in effect, which default to four only to read the memory ratio.
        // Why:  a caller who wrote memory alone leaves the vCPU floor unset.
        //
        // In TS you'd write (pseudocode):
        // const vcpus = request.vcpus ?? DEFAULT_FLOOR_VCPUS;
        let processors_for_ratio: f64 = match vcpus_option {
            // The caller named the processors.
            Some(count) => count as f64,
            // Memory alone was named, so the ratio reads four processors.
            None => DEFAULT_FLOOR_VCPUS,
        };
        // What: the memory floor, the caller's own or two GiB per processor.
        // Why:  today's create asks for memory per processor when none was written.
        //
        // In TS you'd write (pseudocode):
        // const memoryGiB = memoryGiBForProcessors({ memoryGiB: request.memoryGiB, vcpus });
        let memory_gib: f64 = match memory_option {
            // The caller named the memory.
            Some(count) => count as f64,
            // The ratio fills memory from the processors.
            None => processors_for_ratio * MEMORY_GIB_PER_VCPU,
        };
        return Floors {
            vcpus,
            memory_gib: Some(memory_gib),
            disk_gib: disk,
            from_default: false,
        };
    }
    return Floors {
        vcpus: Some(DEFAULT_FLOOR_VCPUS),
        memory_gib: Some(DEFAULT_FLOOR_MEMORY_GIB),
        disk_gib: disk,
        from_default: true,
    };
}

/// Whether a machine size meets the floors in effect.
/// What:
///     `fn meets_floors(floors: &Floors, type: &KeptMachineType) -> bool` requires each present floor
///     to be met by the type's numbers.
///     Its sibling is today's `meetsFloors`.
/// Why:
///     A type below a floor is left out of the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function meetsFloors({ request, type }) {
///   if (request.vcpus !== undefined && type.vcpus < request.vcpus) return false;
///   if (request.memoryGiB !== undefined && type.memoryGiB < request.memoryGiB) return false;
///   return true;
/// }
/// ```
pub(crate) fn meets_floors(
    floors: &Floors,
    machine_type: &KeptMachineType,
) -> bool {
    if let Some(vcpus) = floors.vcpus
        && machine_type.vcpus < vcpus
    {
        return false;
    }
    if let Some(memory_gib) = floors.memory_gib
        && machine_type.memory_gib < memory_gib
    {
        return false;
    }
    return true;
}

/// Describe the floors in effect in today's words.
/// What:
///     `fn describe_floors(floors: &Floors) -> String` answers the clauses of the floors,
///     saying before them that they are the default's when the default set them.
///     Its sibling is today's `describeFloors`.
/// Why:
///     The header and the nothing-fits refusal use this phrase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeFloors({ fromDefault, request }) {
///   const asked = describeSizeRequest({ request });
///   if (!fromDefault) return asked;
///   return `the default's floors of ${asked} (${request.diskGiB === undefined ? 'the caller wrote no number' : 'the caller wrote no vCPUs or memory'})`;
/// }
/// ```
pub(crate) fn describe_floors(floors: &Floors) -> String {
    // What: the three floor clauses with `nothing` when none applies.
    // Why:  every floor is read back in the same words.
    //
    // In TS you'd write (pseudocode):
    // const asked = describeSizeRequest({ request });
    let asked: String = describe_request(floors.vcpus, floors.memory_gib, floors.disk_gib);
    if !floors.from_default {
        return asked;
    }
    // What: why the default set the floors, naming a disk the caller may have written.
    // Why:  today's phrase says whether the caller wrote a disk number beside the other two.
    //
    // In TS you'd write (pseudocode):
    // const why = request.diskGiB === undefined ? 'the caller wrote no number' : 'the caller wrote no vCPUs or memory';
    let why: &str = match floors.disk_gib {
        // No disk was written either.
        None => "the caller wrote no number",
        // A disk was written but neither vCPUs nor memory.
        Some(_) => "the caller wrote no vCPUs or memory",
    };
    return format!("the default's floors of {asked} ({why})");
}

/// Describe the numbers a caller wrote,
/// in today's refusal wording.
/// What:
///     `fn describe_size_request(vcpus, memory, disk) -> String` joins the given numbers' clauses with ` and `,
///     or answers `nothing` when none was given.
///     Its sibling is today's `describeSizeRequest`.
/// Why:
///     The named-type-beside-floors refusal quotes the numbers back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeSizeRequest({ request }): string { ... }
/// ```
pub(crate) fn describe_size_request(
    vcpus_option: Option<u64>,
    memory_option: Option<u64>,
    disk_option: Option<u64>,
) -> String {
    // The three caller numbers, each converted to the float the description reads.
    let vcpus: Option<f64> = vcpus_option.map(count_as_f64);
    let memory: Option<f64> = memory_option.map(count_as_f64);
    let disk: Option<f64> = disk_option.map(count_as_f64);
    return describe_request(vcpus, memory, disk);
}

/// Describe an optional vCPU,
///memory and disk floor,
/// or answer `nothing` when all three are absent.
/// What:
///     `fn describe_request(vcpus, memory_gib, disk_gib) -> String` builds the clauses in today's order.
///     Its sibling is the named-type refusal's reader of raw options.
/// Why:
///     Both the floor description and the refusal share these words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function describeRequest(vcpus, memoryGiB, diskGiB): string {
///   const clauses = [];
///   if (vcpus !== undefined) clauses.push(`at least ${vcpus} vCPUs`);
///   ...
///   return clauses.length === 0 ? 'nothing' : clauses.join(' and ');
/// }
/// ```
fn describe_request(
    vcpus: Option<f64>,
    memory_gib: Option<f64>,
    disk_gib: Option<f64>,
) -> String {
    // What: `Vec::new()` starts the clauses in the order a person reads them.
    // Why:  the sentence reads vCPUs,
    // memory then disk.
    //
    // In TS you'd write (pseudocode):
    // const clauses = [];
    let mut clauses: Vec<String> = Vec::new();
    if let Some(amount) = vcpus {
        clauses.push(format!("at least {amount} vCPUs"));
    }
    if let Some(amount) = memory_gib {
        clauses.push(format!("at least {amount} GiB of memory"));
    }
    if let Some(amount) = disk_gib {
        clauses.push(format!("at least {amount} GiB of disk"));
    }
    if clauses.is_empty() {
        return String::from("nothing");
    }
    return clauses.join(" and ");
}
