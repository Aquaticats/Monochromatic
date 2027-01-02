//! Reading the memory samples back from a rented machine.

/// Import the guest backend record that spells the backend's `mvm` words for the sample read.
use git_policy_rented_try::guest_options_backend::GuestBackend;
/// Import the host command bound the sample read runs under.
use crate::guest_options_bounds::HOST_COMMAND_TIMEOUT_MS;
/// Import the guest facts record naming the guest whose samples are read.
use crate::guest_options_guest_facts::GuestFacts;
/// Import the sample readers:
/// one turns the sample text into the highest reading,
/// the other spells the guest command that prints the samples.
use crate::remote_machine_log_pages::{
    peak_memory_of_samples,
    samples_read_line_of,
};
/// Import the injectable program runner trait the sample command runs through.
use git_policy_rented_try::remote_machine_program_runner::RemoteMachineProgramRunner;
/// Import the memory peak record the sample text yields and the caller prints.
use crate::rented_options_timeline::MemoryPeak;
/// Import the `Write` trait:
/// the machine's own lines are written to this call's standard output through its `write_all` method.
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

/// What:
///  `fn read_the_samples` runs the backend's `mvm exec` with the sample read line inside the guest and answers its standard output.
/// Why:
///  the peaks are printed by the guest's own awk line,
///  and only its standard output is parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTheSamples(runner, chosen, backend): string { return runner.runCommand('mvm', [...backend.mvmArgumentWords, 'exec', chosen.name, '--', samplesReadLineOf()], HOST_COMMAND_TIMEOUT_MS).stdout; }
/// ```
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
