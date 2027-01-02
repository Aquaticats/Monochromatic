//! What:
//!     Answers `mvm --backend beam create <name>` from Beam's create answers,
//!     the kept price list and the account's stored templates,
//!     keeping today's lines,
//!     tier fallbacks,
//!     quota wait,
//!     cleanup on failure and interruption,
//!     and hands every other form over before Beam is asked.
//! Why:
//!     A plain create is the first step most jobs need,
//!     and a create that fails or is stopped must leave no machine behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/cli.ts 'create', backend/beam/create.ts, create-failure.ts, create-interruption.ts and quota-wait.ts
//! ```

/// Import clap's parsed option values of the `create` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The options and name word were validated by clap and are read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the stdout writer trait for the interruption's error line.
/// What:
///     `std::io::Write` gives `write_all` and `flush` to stderr's locked handle.
///     Its sibling `std::fmt::Write` writes into a `String` instead of a stream.
/// Why:
///     Today's program writes the interruption sentence before it raises the signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(`mvm: the create of ${fullName} was interrupted by ${signal}.${suffix}\n`);
/// ```
use std::io::Write;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
///     which this one becomes when create answers.
/// Why:
///     The dispatcher prints the streams and status this answer carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the info-line writer and the refusal builder.
/// What:
///     `say_info_line` prints one line with today's logger timestamp and tags and flushes it,
///     and `refused` builds exit status one with `mvm: ` and the message on standard error.
///     Their sibling is the answered create with status zero.
/// Why:
///     Every line and refusal of a create has today's shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tagged } from '@monochromatic-dev/logger-core/ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::{
    refused,
    say_info_line,
};

/// Import the plan of one create call.
/// What:
///     `CreatePlan`,
/// `CreatePlanReady` and `plan` decide hand-over,
/// refusal or the plain case's facts.
///     Their sibling is the attempt loop this answer calls next.
/// Why:
///     Every other form is handed over before anything is printed or asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepareBeamCreate } from './backend/beam/create-setup.ts';
/// ```
use crate::beam::beam_create_plan::{
    CreatePlan,
    CreatePlanReady,
};

/// Import the tier attempt loop.
/// What:
///     `CreateAttempts` carries the facts each attempt reads,
///     and `run_attempts` runs the tiers and answers what it made or refused.
///     Its sibling is this answer's final size and ready lines.
/// Why:
///     The tier order,
/// fallbacks and quota wait live beside this short answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamCreate } from './backend/beam/create.ts';
/// ```
use crate::beam::beam_create_attempts::{
    CreateAttempts,
    run_attempts,
};

/// Import the cleanup that removes what a failed or interrupted create left.
/// What:
///     `discard_failed_create` lists Beam,
/// removes the machine and words what became of it.
///     Its sibling is the interruption line this answer prints first.
/// Why:
///     A stopped create leaves no machine behind and names what it removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { discardFailedCreate } from './backend/beam/create-failure.ts';
/// ```
use crate::beam::beam_create_cleanup::discard_failed_create;

/// Import who asked for this command and its ending request.
/// What:
///     `WhoAsked` holds this process's ending request,
///     installs its signal handlers and answers the signal that came.
///     Its sibling is the library's `AskedToEnd`,
/// which holds the ending request alone.
/// Why:
///     A stopped create removes what Beam may have made and then ends with that signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watchingBeamCreateSignals } from './backend/beam/create-interruption.ts';
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the program entry's signal name and signal ending.
/// What:
///     `signal_name` names the signal,
///     and `end_this_process_with_the_signal_that_came` ends this process with it.
///     Their sibling is today's `watchingBeamCreateSignals` and `process.kill`.
/// Why:
///     A stopped create names the signal and ends this process by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { watchingBeamCreateSignals } from './backend/beam/create-interruption.ts';
/// ```
use crate::ending_this_process::the_signal_that_ended_this_process::{
    end_this_process_with_the_signal_that_came,
    signal_name,
};

/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::beam::beam_create_setup::{
    beam_ready_line,
    beam_size_line,
};
/// Import the create text builders used after the attempts end.
/// What:
///     `beam_size_line` and `beam_ready_line` print the machine Beam made,
///     and `beam_no_tier_message` words a create no tier could take.
///     Their sibling is the attempt loop that made the machine.
/// Why:
///     The final lines and the no-tier refusal match today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamSizeLineOf } from './backend/beam/create-failure-messages.ts';
/// ```
use crate::beam::beam_create_text::beam_no_tier_message;

/// Answer a `create` call on the Beam backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches, raw_words)` plans the call,
///     hands over every form outside the plain case,
///     runs the tier attempts,
///     removes what a failed or interrupted create left,
///     and prints today's lines and status.
///     Its sibling is today's `cli.ts` create branch with `beamCreate`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerBeamCreate(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    // What: what this create call's checks planned.
    // Why:  a hand-over and a refusal end before anything is printed or asked.
    let chosen_plan: CreatePlan = crate::beam::beam_create_plan::plan(matches, raw_words);
    // What: the prepared facts of the plain case.
    // Why:  only that case reaches the attempt loop.
    let plan_box: Box<CreatePlanReady> = match chosen_plan {
        CreatePlan::HandOver => return SizesAnswer::HandOver,
        CreatePlan::Refused {
            message,
        } => return refused(message),
        CreatePlan::Ready {
            ready,
        } => ready,
    };
    // What: each prepared fact pulled out of its box.
    // Why:  the attempt loop and final lines read them by name.
    let CreatePlanReady {
        command,
        name,
        rental,
        floors,
        allocation_vcpus,
        allocation_memory,
        fresh,
        boot_template,
    } = *plan_box;
    let who: WhoAsked = WhoAsked::of_this_process();
    if let Err(message) = who.watch_for_ending() {
        return refused(message);
    }
    // What: the longest this create waits for quota room, when a deadline was named.
    // Why:  the quota wait reads the caller's seconds.
    let quota_wait_seconds: Option<u64> = matches.get_one::<u64>("quota-wait-seconds").copied();
    // What: the full machine name Beam knows the machine by.
    // Why:  every line and cleanup names it.
    let full_name: String = format!("mvm-{name}");
    // What: the tier loop's result, or the refusal that ended the create.
    // Why:  a refusal is printed with exit status one.
    let attempts = match run_attempts(CreateAttempts {
        command: &command,
        name: name.as_str(),
        full_name: full_name.as_str(),
        rental: rental.as_deref(),
        allocation_vcpus,
        allocation_memory,
        boot_template,
        quota_wait_seconds,
    }) {
        Ok(found) => found,
        Err(message) => return refused(message),
    };
    // What: the machine made, its tier and each tier refusal.
    // Why:  the final lines and no-tier refusal read them.
    let (made, made_tier, state_level_refusals) = attempts;
    if let Some(signal) = who.ending_signal() {
        // What: the signal's name as today's sentences spell it.
        // Why:  the interruption line and ending line name it.
        let sig_name: &str = signal_name(signal);
        say_info_line(
            "beamCreate",
            format!(
                "received {sig_name} while creating {full_name}; removing any machine of that name this create left"
            ),
        );
        // What: what removing any machine this create left came to.
        // Why:  the sentence on standard error names whether anything stayed.
        let removed: String = discard_failed_create(&command, full_name.as_str(), name.as_str());
        // What: the ending clause, naming the removal or that nothing stayed.
        // Why:  today's sentence appends exactly this clause.
        let suffix: String = if removed.is_empty() {
            format!(" {full_name} was not left on Beam's listing.")
        } else {
            removed
        };
        // What: the sentence written before the signal is raised.
        // Why:  the caller reads it on standard error as today's program writes it.
        let line: String =
            format!("mvm: the create of {full_name} was interrupted by {sig_name}.{suffix}\n");
        let mut error_out = std::io::stderr().lock();
        let _ = error_out.write_all(line.as_bytes());
        let _ = error_out.flush();
        end_this_process_with_the_signal_that_came(&who);
    }
    // What: the machine Beam made, or the refusal naming every tier's words.
    // Why:  a create no tier took failed.
    let Some(machine) = made else {
        return refused(beam_no_tier_message(
            name.as_str(),
            allocation_vcpus,
            allocation_memory,
            state_level_refusals.as_slice(),
        ));
    };
    // What: the tier Beam made the machine on.
    // Why:  both final lines name it and the fallback compares it with the requested tier.
    let Some(made_tier_word) = made_tier else {
        return refused(beam_no_tier_message(
            name.as_str(),
            allocation_vcpus,
            allocation_memory,
            state_level_refusals.as_slice(),
        ));
    };
    // What: virtual CPUs Beam reported, falling back to the allocation.
    // Why:  the size line names the numbers Beam answered with.
    let made_vcpus: f64 = if machine.vcpus > 0.0 {
        machine.vcpus
    } else {
        allocation_vcpus
    };
    // What: memory Beam reported in gibibytes, falling back to the allocation.
    // Why:  the size line names the numbers Beam answered with.
    let made_memory: f64 = if machine.memory_gib > 0.0 {
        machine.memory_gib
    } else {
        allocation_memory
    };
    // What: the tier the machine was made on.
    // Why:  both lines name it and the fallback compares it with the requested tier.
    let tier_word: String = machine.tier.unwrap_or(made_tier_word);
    // What: the first tier this rental kind asked for.
    // Why:  the size line names the fallback only when another tier was taken.
    let requested_tier: &str = if rental.as_deref() == Some("on-demand") {
        "shared"
    } else {
        "spot"
    };
    say_info_line(
        "beamCreate",
        beam_size_line(
            made_vcpus,
            made_memory,
            &floors,
            &fresh,
            requested_tier,
            tier_word.as_str(),
        ),
    );
    say_info_line(
        "beamCreate",
        beam_ready_line(name.as_str(), tier_word.as_str()),
    );
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: String::new(),
        status: 0,
    };
}
