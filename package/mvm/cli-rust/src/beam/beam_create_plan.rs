//! What:
//!     Checks one Beam create call before anything is asked and prepares its allocation,
//!     kept price list and stored template.
//! Why:
//!     Every form outside the plain case is handed over whole before anything is printed or asked,
//!     and the plain case reads the same files and templates today's program does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/cli.ts create branch, backend/beam/create-setup.ts and create-stored-template.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder and output streams.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The plan reads the caller's logger setting,
/// Beam environment,
/// records and price list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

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

/// Import the raw-flag and timer checks and the configured command.
/// What:
///     `names_verbose` and `names_host` spot calls handed over,
///     and `parse_beam_command` reads the configured Beam command once.
///     Their sibling is the logger check below.
/// Why:
///     Every such case is handed over before anything is printed or asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamCommand } from './backend/beam/config.ts';
/// ```
use crate::beam::beam_list_command::{
    BeamCommand,
    parse_beam_command,
    run_with,
};
/// Import the verbose and host-alias spotters.
/// What:
///     `names_verbose` and `names_host` spot a verbose failure or host alias before `--`.
///     Their sibling is the logger destination check.
/// Why:
///     Those forms hand over before Beam is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed words before `--`.
/// ```
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the logger and name checks.
/// What:
///     `logging_differs_from_plain` spots another logger destination,
///     and `valid_beam_name` checks Beam's machine name rule.
///     Their sibling is the hand-over decisions below.
/// Why:
///     Another logger and an invalid name are handed over before anything is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateBeamName } from './backend/beam/config.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::{
    logging_differs_from_plain_for,
    valid_beam_name,
};

/// Import the provider-record check.
/// What:
///     `worktrees_for_listing` answers nothing when a sweep line waits or an owner ended.
///     Its sibling is today's `sweepMachinesOfEndedRuns`.
/// Why:
///     Those cases need today's sweep worker,
/// so the whole call is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sweepMachinesOfEndedRuns } from './background-sweeps-for-a-command.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records_for_a_listing::worktrees_for_listing_for;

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
    FreshBeamPrices,
    read_fresh_beam_prices,
    recipe_lock_is_found,
};
/// Import one Beam command answer and the create text helpers.
/// What:
///     `ProgramAnswer` holds a call's status and streams,
///     and these helpers build refusals,
/// read the price list and templates,
/// and name info lines.
///     Their sibling is the create flow that uses the prepared plan.
/// Why:
///     The plan reads and words the same files and refusals as today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBeamPriceList } from './backend/price-lists/beam-price-list.ts';
/// ```
use crate::beam::beam_create_text::{
    TEMPLATE_LIST_TIMEOUT_MS,
    TEMPLATE_TIMEOUT_MS,
    delete_after_refusal,
    now_ms,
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
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the template listing reader and its sweep.
/// What:
///     `parse_template_list` reads Beam's template rows,
///     and `plan_templates` and `remove_template_failure` sweep and choose templates.
///     Their sibling is the create flow that boots the chosen one.
/// Why:
///     A create with no recipe lock still sweeps expired templates and may boot a fresh one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBeamTemplatesAt } from './backend/beam/stored-image-store.ts';
/// ```
use crate::beam::beam_create_template_choice::{
    plan_templates,
    remove_template_failure,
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
use crate::beam::beam_create_template_reading::parse_template_list;

/// Import the floor helpers and the info-line writer.
/// What:
///     `floors_in_effect` fills the floors and `DEFAULT_FLOOR_VCPUS` and `MEMORY_GIB_PER_VCPU` fill a missing number;
///     `say_info_line` prints today's logger line.
///     Their sibling is the allocation the plan returns.
/// Why:
///     The plan asks for the same machine numbers every backend reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { floorsInEffect } from './backend/size-request.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::say_info_line_for;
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
use crate::prices_and_sizes::size_floors::floors_in_effect;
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
use crate::prices_and_sizes::sizes_settings::{
    DEFAULT_FLOOR_VCPUS,
    Floors,
    MEMORY_GIB_PER_VCPU,
};

/// What a Beam create call's checks planned.
/// What:
///     `HandOver` asks for today's program,
///     `Refused` carries today's refusal sentence,
///     and `Ready` carries every fact the create flow needs.
///     Its sibling is the create flow in `beam_create_answer`.
/// Why:
///     The flow reads only the plain case's facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Plan = { kind: 'handOver' } | { kind: 'refused'; message: string } | { kind: 'ready'; ... };
/// ```
pub(crate) enum CreatePlan {
    /// Hand the whole call to today's TypeScript program.
    HandOver,
    /// Refuse the call with today's sentence.
    Refused {
        /// Today's refusal sentence without the `mvm: ` prefix.
        message: String,
    },
    /// The plain case's prepared facts.
    Ready {
        /// Prepared facts the create flow runs with.
        ready: Box<CreatePlanReady>,
    },
}

/// The facts one plain Beam create runs with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ready = { command: BeamCommand; name: string; rental?: string; floors: SizeFloors; allocationVcpus: number; allocationMemory: number; fresh: Prices; bootTemplate?: string };
/// ```
pub(crate) struct CreatePlanReady {
    /// The configured Beam command.
    pub(crate) command: BeamCommand,
    /// The requested machine name without mvm's prefix.
    pub(crate) name: String,
    /// The rental kind asked for,
    /// when one was named.
    pub(crate) rental: Option<String>,
    /// The floors in effect.
    pub(crate) floors: Floors,
    /// Virtual CPUs the machine is asked for.
    pub(crate) allocation_vcpus: f64,
    /// Memory in gibibytes the machine is asked for.
    pub(crate) allocation_memory: f64,
    /// The kept price list and its calendar day.
    pub(crate) fresh: FreshBeamPrices,
    /// Stored template the first attempt boots,
    /// when one was chosen.
    pub(crate) boot_template: Option<String>,
}

/// Tell whether the create's image option is one of Beam's plain images.
/// What:
///     `fn plain_image` answers true for absent,
/// `ubuntu` and `ubuntu-plain`.
///     Its sibling is today's image check that sends any other image to Beam's own `--image`.
/// Why:
///     An image other than the plain one is handed over whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plainImage = (image) => image === undefined || image === '' || image === 'ubuntu' || image === 'ubuntu-plain';
/// ```
fn plain_image(image: Option<&String>) -> bool {
    return match image {
        None => true,
        Some(word) => word == "ubuntu" || word == "ubuntu-plain",
    };
}

/// Plan one Beam create call from the caller's words and local files.
/// What:
///     `pub(crate) fn plan(matches, raw_words, who)` hands over every form outside the plain case,
///     refuses a disk size or `--delete-after` in today's words,
///     and prepares the allocation,
/// kept price list and stored template.
///     Its sibling is today's create branch with `prepareBeamCreate` and `beamCreateStoredTemplateOf`.
/// Why:
///     The create flow stays free of hand-over and refusal checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plan(matches, rawWords): Plan { ... }
/// ```
pub(crate) fn plan(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> CreatePlan {
    // What: the machine name clap validated as present.
    // Why:  every refusal and line names it.
    let Some(name) = matches.get_one::<String>("name") else {
        return CreatePlan::HandOver;
    };
    if names_verbose(raw_words) || names_host(raw_words) || logging_differs_from_plain_for(who) {
        return CreatePlan::HandOver;
    }
    // What: options whose create path this step does not need, handed over whole.
    // Why:  a clone, a graphics card, a need, a host alias and a named size are today's work.
    if matches.get_one::<String>("from").is_some()
        || matches.get_one::<String>("screen").is_some()
        || matches.get_many::<String>("needs-vm").is_some()
        || matches.get_one::<String>("end-with-process").is_some()
        || matches.get_one::<String>("network").is_some()
        || matches.get_one::<String>("location").is_some()
        || matches.get_one::<String>("server-type").is_some()
    {
        return CreatePlan::HandOver;
    }
    // What: whether the caller named an image other than Beam's plain one.
    // Why:  another image is passed to Beam's own `--image` and may be a kept template.
    let image_option: Option<String> = matches.get_one::<String>("image").cloned();
    if !plain_image(image_option.as_ref()) {
        return CreatePlan::HandOver;
    }
    // What: the provider-record checks today's program runs before create.
    // Why:  a pending sweep line or ended owned machine needs today's sweep worker.
    if worktrees_for_listing_for(who, "beam").is_none() {
        return CreatePlan::HandOver;
    }
    // What: the configured Beam command, or nothing when the variable is malformed.
    // Why:  a malformed variable is today's precise configuration refusal.
    let Some(command) = parse_beam_command(who) else {
        return CreatePlan::HandOver;
    };
    if !valid_beam_name(name.as_str()) {
        return CreatePlan::HandOver;
    }
    // What: the `--delete-after` duration, when the caller named one.
    // Why:  Beam has no provider-side end and today's program refuses it before anything is asked.
    if let Some(delete_after) = matches.get_one::<String>("delete-after") {
        return CreatePlan::Refused {
            message: delete_after_refusal(delete_after.as_str()),
        };
    }
    // What: whether the caller asked for a disk size Beam cannot choose.
    // Why:  today's program refuses it before reading any price list.
    if matches.get_one::<u64>("disk-gib").is_some() {
        return CreatePlan::Refused {
            message: String::from(
                "Beam cannot choose a disk size, so --disk-gib cannot be honoured there",
            ),
        };
    }
    // What: the caller's rental kind, vCPU floor and memory floor.
    // Why:  the floors decide the allocation and the rental decides which tiers are tried.
    let rental: Option<String> = matches.get_one::<String>("rental").cloned();
    let vcpus_option: Option<u64> = matches.get_one::<u64>("vcpus").copied();
    let memory_option: Option<u64> = matches.get_one::<u64>("memory").copied();
    // What: the floors in effect, the caller's or the default's.
    // Why:  the size line and allocation both read them.
    let floors: Floors = floors_in_effect(vcpus_option, memory_option, None);
    // What: virtual CPUs the machine is asked for.
    // Why:  a missing count falls back to today's default of four.
    let allocation_vcpus: f64 = match floors.vcpus {
        Some(value) => value,
        None => DEFAULT_FLOOR_VCPUS,
    };
    // What: memory the machine is asked for in gibibytes.
    // Why:  missing memory is filled by two gibibytes per processor.
    let allocation_memory: f64 = match floors.memory_gib {
        Some(value) => value,
        None => allocation_vcpus * MEMORY_GIB_PER_VCPU,
    };
    // What: the kept Beam price list, or nothing when missing, damaged or old.
    // Why:  today's program refreshes it over the network, which this program hands over.
    let Some(fresh): Option<FreshBeamPrices> = read_fresh_beam_prices(who) else {
        return CreatePlan::HandOver;
    };
    // What: the template the first attempt boots, empty for Beam's plain image.
    // Why:  a stored dev-tools template may be chosen when no recipe lock decides the digest.
    let mut boot_template: Option<String> = None;
    let plain_image_named: bool = image_option.as_deref() == Some("ubuntu-plain");
    if !plain_image_named {
        // What: whether a recipe lock stands at or above the search folder.
        // Why:  a computed digest and a possible kept template or bake are handed over whole.
        if recipe_lock_is_found(who) {
            return CreatePlan::HandOver;
        }
        // What: Beam's stored template listing, or today's failure sentence.
        // Why:  the create sweeps expired templates and may boot a fresh one.
        let listing_result: Result<ProgramAnswer, String> = run_with(
            who,
            &command,
            &["vm", "template", "list"],
            TEMPLATE_LIST_TIMEOUT_MS,
        );
        let listing_answer: Option<ProgramAnswer> = match listing_result {
            Ok(answer) => Some(answer),
            Err(sentence) => {
                say_info_line_for(
                    who,
                    "beamCreate",
                    format!(
                        "the Beam template listing could not be read ({sentence}), so this create boots Beam's plain Ubuntu image and starts no bake because no chromapm.lock.json was found"
                    ),
                );
                None
            }
        };
        if let Some(answer) = listing_answer {
            match parse_template_list(&answer) {
                Ok(records) => {
                    // What: the template remover the sweep calls for each expired template.
                    // Why:  a failed removal is logged and the sweep goes on.
                    let remover = |template_name: &str| -> Result<(), String> {
                        let remove_answer: ProgramAnswer = run_with(
                            who,
                            &command,
                            &["vm", "template", "rm", template_name],
                            TEMPLATE_TIMEOUT_MS,
                        )?;
                        if !remove_answer.timed_out && remove_answer.status == Some(0) {
                            return Ok(());
                        }
                        return Err(remove_template_failure(&remove_answer, template_name));
                    };
                    let now: f64 = now_ms() as f64;
                    let (chosen, lines) = plan_templates(&records, now, &remover);
                    for line in lines {
                        say_info_line_for(who, "beamCreate", line);
                    }
                    boot_template = chosen;
                }
                Err(reason) => {
                    say_info_line_for(
                        who,
                        "beamCreate",
                        format!(
                            "the Beam template listing could not be read ({reason}), so this create boots Beam's plain Ubuntu image and starts no bake because no chromapm.lock.json was found"
                        ),
                    );
                }
            }
        }
    }
    return CreatePlan::Ready {
        ready: Box::new(CreatePlanReady {
            command,
            name: name.clone(),
            rental,
            floors,
            allocation_vcpus,
            allocation_memory,
            fresh,
            boot_template,
        }),
    };
}
