//! Reading the memory samples back from a rented machine.

use crate::guest_options_backend::GuestBackend;
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
use crate::guest_options_guest_facts::GuestFacts;
use crate::remote_machine_log_pages::{peak_memory_of_samples, samples_read_line_of};
use crate::remote_machine_program_runner::RemoteMachineProgramRunner;
use crate::rented_options_timeline::MemoryPeak;
use std::io::Write;

/// The memory one action read at its highest,
/// with an injected reader.
pub fn peak_memory_of_the_machine_with<ReadSamples>(
    chosen: &GuestFacts,
    backend: &GuestBackend,
    mut read_samples: ReadSamples,
) -> MemoryPeak
where
    ReadSamples: FnMut(&GuestFacts, &GuestBackend) -> String,
{
    let text: String = read_samples(chosen, backend);
    return peak_memory_of_samples(text.as_str());
}

/// Read the samples through `mvm exec` and answer the highest reading.
pub fn peak_memory_of_the_machine<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
) -> MemoryPeak {
    let samples: String = read_the_samples(runner, chosen, backend);
    return peak_memory_of_samples(samples.as_str());
}

fn read_the_samples<R: RemoteMachineProgramRunner>(
    runner: &mut R,
    chosen: &GuestFacts,
    backend: &GuestBackend,
) -> String {
    let mut args: Vec<String> = backend.mvm_argument_words.clone();
    args.push(String::from("exec"));
    args.push(chosen.name.clone());
    args.push(String::from("--"));
    args.push(samples_read_line_of());
    let outcome = runner.run_command("mvm", args.as_slice(), HOST_COMMAND_TIMEOUT_MS);
    return outcome.stdout;
}

/// Write the machine's own lines to this call's standard output.
pub fn write_to_this_call(text: &str) {
    let mut stdout = std::io::stdout();
    let _ = stdout.write_all(text.as_bytes());
}
