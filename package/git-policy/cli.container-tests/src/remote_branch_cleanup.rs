//! What:
//!  The cleanup one branch check runs after its steps:
//!  destroy both machine prefixes and list each prefix again to prove none stands.
//! Why:
//!  A machine bills until it is destroyed,
//!  and landing waits for both listings to name no machine of the round.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cleanup = machineCleanupOf({ ... }); // async dispose destroys and lists
//! ```

/// Import the branch command seam and request records.
use crate::remote_branch_commands::{
    BranchEnvironment,
    MachineSlot,
    PrefixListingRequest,
    RentedTaskRequest,
    RemoteBranchCommands,
};
/// Import the branch refusal type.
use crate::remote_branch_error::RemoteBranchError;
/// Import the backend record and kind word.
use crate::guest_options_backend::{
    GuestBackend,
    kind_word,
};
/// Import the prefix-listing name reader.
use crate::guest_options_listing::names_of_the_prefix_in_a_listing;
/// Import the state record for whether both listings proved the prefixes empty.
use crate::remote_branch_mask::mask_machine_text;
/// Import JavaScript UTF-16 slicing.
use crate::module_index_text_units::js_slice;
/// Import JavaScript whitespace trimming.
use crate::rented_options_javascript_text::trim_javascript_whitespace;

/// How many trailing characters of a prefix listing the check prints.
const LISTING_TAIL_WIDTH: isize = 160;

/// The state the cleanup leaves for the check's landing decision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CleanupState {
    /// Whether both listings answered and named no machine of either prefix.
    pub proved: bool,
}

/// One prefix's listing answer after the destroys.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PrefixListing {
    /// The command's exit status.
    pub status: i32,
    /// The raw combined output.
    pub output: String,
    /// Every distinct machine name under the prefix.
    pub names: Vec<String>,
}

/// The two machine slots' prefixed names.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MachineNames {
    /// The lint slot's machine name.
    pub r1: String,
    /// The test slot's machine name.
    pub r2: String,
}

/// One prefix's listing through the resolved backend.
pub fn list_prefix_of(
    commands: &dyn RemoteBranchCommands,
    prefix: &str,
    repository_root: &str,
    environment: &BranchEnvironment,
    backend: &GuestBackend,
) -> PrefixListing {
    // What: `request` carries the prefix, folder, backend and environment.
    // Why:  the command seam builds the backend words and backend variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = await runGateCommand({ program: 'mvm', args: [...backend.mvmArgumentWords, 'list', '--prefix', prefix], ... });
    // ```
    let request = PrefixListingRequest {
        prefix: prefix.to_owned(),
        repository_root: repository_root.to_owned(),
        backend: backend.clone(),
        environment: environment.clone(),
    };
    let answer = commands.list_prefix(&request);
    // What: `output` combines standard output and standard error.
    // Why:  the printed listing line shows both streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // output: `${answer.stdout}${answer.stderr}`
    // ```
    let output: String = format!("{}{}", answer.stdout, answer.stderr);
    // What: `names` reads machine names only from a successful listing's stdout.
    // Why:  a failed listing proves nothing and reports no names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // answer.status === 0 ? namesOfThePrefixInAListing({ listing: answer.stdout, prefix }) : []
    // ```
    let names: Vec<String> = if answer.status == 0 {
        names_of_the_prefix_in_a_listing(answer.stdout.as_str(), prefix)
    } else {
        Vec::new()
    };
    return PrefixListing {
        status: answer.status,
        output,
        names,
    };
}

/// Destroy both prefixes and list both prefixes after.
pub fn machine_cleanup_of(
    commands: &dyn RemoteBranchCommands,
    worktree: &str,
    repository_root: &str,
    machines: &MachineNames,
    letters: &str,
    test_letters: &str,
    environment: &BranchEnvironment,
    backend: &GuestBackend,
    print: &dyn Fn(String),
    state: &mut CleanupState,
) -> Result<(), RemoteBranchError> {
    // What: `slots` orders the two destroy calls r1 then r2.
    // Why:  each printed destroy line stands beside the slot it names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const slot of ['r1', 'r2']) { ... }
    // ```
    let slots: [MachineSlot; 2] = [MachineSlot::R1, MachineSlot::R2];
    for slot in slots {
        // What: `machine` is the prefixed machine name for this slot.
        // Why:  destroy names the round's machine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const machine = slot === 'r1' ? machines.r1 : machines.r2;
        // ```
        let machine: String = match slot {
            MachineSlot::R1 => machines.r1.clone(),
            MachineSlot::R2 => machines.r2.clone(),
        };
        // What: `request` is one rented destroy action for this slot.
        // Why:  the same runner destroys machines even when a step failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await runTask({ worktree, backend, action: 'destroy', slot, machine, filterWords: [], environment });
        // ```
        let request = RentedTaskRequest {
            worktree: worktree.to_owned(),
            backend: backend.clone(),
            action: String::from("destroy"),
            slot,
            machine,
            filter_words: Vec::new(),
            environment: environment.clone(),
        };
        let destroyed = commands.rented_task(&request)?;
        print(format!(
            "destroy {} exit {}",
            slot.word(),
            destroyed.status
        ));
    }
    // What: `prefixes` lists both letters prefixes after the destroys.
    // Why:  both listings must answer and name no machine before landing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const prefix of [`${letters}-`, `${testLetters}-`]) { ... }
    // ```
    let prefixes: [String; 2] = [format!("{letters}-"), format!("{test_letters}-")];
    for prefix in prefixes {
        // What: `listed` is the prefix's listing answer.
        // Why:  its masked tail is printed and its names decide `proved`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = await listPrefixOf({ prefix, repositoryRoot, environment, backend });
        // ```
        let listed: PrefixListing = list_prefix_of(
            commands,
            prefix.as_str(),
            repository_root,
            environment,
            backend,
        );
        // What: `masked` removes machine names, addresses and identifiers from the listing text.
        // Why:  the printed listing line must not leak such values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const masked = maskMachineText({ text: listed.output, letters, testLetters });
        // ```
        let masked: String = mask_machine_text(
            listed.output.as_str(),
            letters,
            test_letters,
        );
        // What: `tail` is the trimmed last part of the masked listing output.
        // Why:  the printed line keeps only the final listing text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // masked.trim().slice(-160)
        // ```
        let trimmed: &str = trim_javascript_whitespace(masked.as_str());
        let tail: String = js_slice(trimmed, -LISTING_TAIL_WIDTH, isize::MAX);
        print(format!(
            "listing after on the {} backend: {tail}",
            kind_word(backend.kind)
        ));
        if listed.status != 0 || !listed.names.is_empty() {
            state.proved = false;
        }
    }
    return Ok(());
}
