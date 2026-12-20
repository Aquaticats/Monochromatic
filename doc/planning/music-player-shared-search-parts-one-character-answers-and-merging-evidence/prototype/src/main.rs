//! Command-line entry of the shared Search parts measuring program.

/// Import an item used by this module.
use shared_search_parts_measuring_program::alloc::CountingAllocator;
/// Import an item used by this module.
use shared_search_parts_measuring_program::measure_merge::run_merge;
/// Import an item used by this module.
use shared_search_parts_measuring_program::measure_onechar::run_onechar;
/// Import an item used by this module.
use shared_search_parts_measuring_program::measure_small::run_small;

/// Global allocator that counts live and peak bytes for the merge measurements.
#[global_allocator]
static GLOBAL_ALLOCATOR: CountingAllocator = CountingAllocator;

/// Run one measurement mode:
/// `onechar`,
/// `merge` or `small`,
/// with a run number.
fn main() {
    let arguments: Vec<String> = std::env::args().collect();
    if arguments.len() != 3 {
        eprintln!("usage: measuring-program <onechar|merge|small> <run-number>");
        std::process::exit(2);
    }
    let mode: &str = arguments[1].as_str();
    let run: usize = arguments[2].parse().expect("run number is a positive integer");
    match mode {
        "onechar" => run_onechar(run),
        "merge" => run_merge(run),
        "small" => run_small(run),
        other => {
            eprintln!("unknown mode {other}");
            std::process::exit(2);
        }
    }
}
