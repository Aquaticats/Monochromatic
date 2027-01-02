//! What:
//!     Answers `mvm --backend gcloud sizes` from the zone list,
//!     machine types and price list the program keeps on disk,
//!     printing today's lines without starting Node.
//! Why:
//!     The listing reads those kept files and asks Google Cloud nothing while they are young,
//!     and hands the whole call over whenever a file is missing,
//!     unreadable,
//!     of another shape,
//!     from the future or too old.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/sizes.ts
//! ```

/// Import `ArgMatches`,
/// clap's parsed option values of the `sizes` command.
/// What:
///     `ArgMatches` holds each option's value by the option's id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The options were validated by clap and are read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The machine type,
/// project,
/// cache folder and zones come from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the owned path type.
/// What:
///     `PathBuf` owns one filesystem path.
///     Its sibling `&Path` borrows one and `String` cannot join path segments.
/// Why:
///     Both kept files and the folder the kept line prints are owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the set that remembers which type and region pairs were collected.
/// What:
///     `BTreeSet` answers whether a value was put in before.
///     Its sibling `HashSet` does the same in no order.
/// Why:
///     A type offered in two zones of one region is listed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Set.
/// ```
use std::collections::BTreeSet;

/// Import the candidate building,
/// filtering and ordering helpers.
/// What:
///     `candidate_of` prices one machine type,
///     `named_candidate` finds a named type's first zone,
///     `compare_candidates` orders candidates cheapest first,
///     `declares_need` checks whether the job declared one need,
///     `machine_types_that_meet_the_needs` filters types by a job's needs,
///     and `group_types_by_zone` groups types by their zone.
///     Their sibling is the row printer that formats each chosen candidate.
/// Why:
///     The listing builds,
///     filters,
///     finds and sorts its candidates through these functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { byPinnedPrice, candidateOf, namedCandidate, typesByZone } from './sizes-candidates.ts';
/// ```
use crate::gcloud::gcloud_sizes_candidates::{
    candidate_of,
    compare_candidates,
    declares_need,
    group_types_by_zone,
    machine_types_that_meet_the_needs,
    named_candidate,
};

/// Import the floors helpers.
/// What:
///     `floors_in_effect` fills the default or caller's floors,
///     `meets_floors` tests a type against them,
///     `describe_floors` and `describe_size_request` print them in today's words.
///     Their sibling is the machine-type filter that applies them.
/// Why:
///     The floors decide which candidates the listing offers and how it describes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describeFloors, describeSizeRequest, floorsInEffect } from '../size-request.ts';
/// ```
use crate::prices_and_sizes::size_floors::{
    describe_floors,
    describe_size_request,
    floors_in_effect,
    meets_floors,
};

/// Import the folder,
/// project and zone readers.
/// What:
///     `system_clock_ms` answers the current moment,
///     `cache_dir` and `price_lists_dir` name the kept folders,
///     and `project_id` and `selected_zones` read the project and zones without asking gcloud.
///     Their sibling is the gcloud command runner that asks the provider.
/// Why:
///     The kept files are found from these answers and a call needing gcloud is handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGcloudProject } from './runner.ts'; import { resolveGcloudZones } from './zones.ts';
/// ```
use crate::files_and_records_of_this_computer::clock_and_cache_folders::{
    cache_dir_for,
    price_lists_dir_for,
    system_clock_ms,
};
/// Import more names from the shared module.
use crate::gcloud::gcloud_sizes_folders::selected_zones;

/// Import the project id reader shared with the Google Cloud listing.
/// What:
///     `project_id` reads `MVM_GCLOUD_PROJECT` or the project in gcloud's configuration files.
///     Its sibling is today's `resolveGcloudProject`,
/// which may also run gcloud.
/// Why:
///     Both Google Cloud listings name their read paths by the configured project.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveGcloudProject } from './runner.ts';
/// ```
use crate::gcloud::gcloud_configuration::project_id;

/// Import the dated price list's entry reader.
/// What:
///     `gcloud_price_entries` reads the normalized rate rows of the dated price list.
///     Its sibling is the row printer that prices each machine type from them.
/// Why:
///     The listing reads its rates from the kept price copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isGcloudPriceEntries } from '../price-lists/gcloud-price-list-sku.ts';
/// ```
use crate::gcloud::gcloud_sizes_prices::gcloud_price_entries;

/// Import the row printer.
/// What:
///     `sizes_row` prints one candidate as the listing row today's program prints.
///     Its sibling is the header line the listing prints itself.
/// Why:
///     Every printed row comes from this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sizesRow } from './sizes.ts';
/// ```
use crate::gcloud::gcloud_sizes_row::sizes_row;

/// Import the fixed names,
/// numbers and value types the listing reads.
/// What:
///     These constants name the environment variable,
///     folder names,
///     file shape and row count,
///     and the types hold the candidate,
///     floors and answer records.
///     Their sibling is the gcloud backend's own configuration module.
/// Why:
///     One declaration keeps every number and word the listing prints in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LISTED_SIZES } from './config.ts';
/// ```
use crate::gcloud::gcloud_sizes_settings::{
    Candidate,
    GCLOUD_MACHINE_TYPE_ENV,
    GCLOUD_PRICE_LIST_NAME,
    KEPT_MACHINE_TYPES_DIR_NAME,
    KEPT_SHAPE,
    LISTED_SIZES,
    SERVER_TYPE_FLAG,
};
/// Import more names from the shared module.
use crate::prices_and_sizes::sizes_settings::Floors;

/// Import the shared kept machine-types reader.
/// What:
///     `read_kept_zones` reads the per-project file,
///`kept_answer_path` names it by the project's digest,
///`kept_answer_is_fresh` judges a zone's age,
///     and `KeptMachineType` is one type record it answers.
///     Their siblings are the gcloud listing and the TypeScript writer that stays.
/// Why:
///     This command is the first that reads those kept types without Node.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keptMachineTypesDir, keptPath, readKeptZones, isFresh } from './kept-machine-types-file.ts';
/// ```
use crate::files_and_records_of_this_computer::kept_machine_types_file::{
    KeptMachineType,
    kept_answer_is_fresh,
    kept_answer_path,
    read_kept_zones,
};

/// Import the shared dated price-list reader.
/// What:
///     `read_dated_price_list` reads one provider's dated copy and `dated_price_list_is_fresh` judges its age.
///     Their siblings are the backend's own entry parser and the fetcher that stays in TypeScript.
/// Why:
///     The listing prices its rows from the kept price copy without asking the provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGcloudPriceList } from '../price-lists/gcloud-price-list.ts';
/// ```
use crate::files_and_records_of_this_computer::price_list_file::{
    dated_price_list_is_fresh,
    read_dated_price_list,
};

/// Re-export the answer type for the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the sizes call was answered or is handed over.
///     Its sibling is the general answer type of every command,
///which this one becomes when the listing answers.
/// Why:
///     The dispatcher matches on these two variants without loading the settings module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
pub(crate) use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

//region Answering

/// Answer `mvm --backend gcloud sizes` from the kept machine types and price list,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches) -> SizesAnswer` reads the command's options,
///     refuses a named machine type beside a floor as today's program does,
///     resolves the project and zones,
///     reads both kept files and answers the listing or hands over whenever one is missing or old.
///     Its sibling is the TypeScript `gcloudSizes`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function gcloudSizes(request: SizesRequest): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the option values clap validated, each absent when the caller did not write it.
    // Why:  the listing's numbers, image, needs and rental come from these.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const image = args.image; const serverType = args.serverType; ...
    // ```
    let image: Option<String> = matches.get_one::<String>("image").cloned();
    let server_type_option: Option<String> = matches.get_one::<String>("server-type").cloned();
    let location: Option<String> = matches.get_one::<String>("location").cloned();
    let needs: Vec<String> = match matches.get_many::<String>("needs-vm") {
        // The caller repeated the option at least once; every word is kept in order.
        Some(values) => values.cloned().collect(),
        // Without the option the job declared no need.
        None => Vec::new(),
    };
    let rental: String =
        match crate::reading_words_and_printing::rental_options::rental_of_options(matches) {
            // The caller named the rental kind or --no-spot.
            Some(word) => word,
            // Omitted keeps today's default of a spot machine.
            None => String::from("spot"),
        };
    let vcpus_option: Option<u64> = matches.get_one::<u64>("vcpus").copied();
    let memory_option: Option<u64> = matches.get_one::<u64>("memory").copied();
    let disk_option: Option<u64> = matches.get_one::<u64>("disk-gib").copied();
    // What: the machine type named outright by `--server-type` when given, else by its environment variable.
    // Why:  an explicit option wins over the variable and an empty word names none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = override ?? process.env.MVM_GCLOUD_MACHINE_TYPE ?? '';
    // ```
    let named: String = match server_type_option {
        // The option was written; even an empty word names no type and hides the variable.
        Some(word) => word,
        // Without the option the environment variable may name one.
        None => who
            .environment_text(GCLOUD_MACHINE_TYPE_ENV)
            .unwrap_or_default()
            .to_owned(),
    };
    // What: the option words naming a machine type outright, in today's refusal wording.
    // Why:  both the refusal and the missing-type sentence name them.
    //
    // In TS you'd write (pseudocode):
    // const overrideOptions = `${SERVER_TYPE_FLAG} or ${GCLOUD_MACHINE_TYPE_ENV}`;
    let override_options: String = format!("{SERVER_TYPE_FLAG} or {GCLOUD_MACHINE_TYPE_ENV}");
    // What: whether the caller set any of the three floors.
    // Why:  a floor beside a named type is refused before any file is read.
    //
    // In TS you'd write (pseudocode):
    // const hasFloor = vcpus !== undefined || memoryGiB !== undefined || diskGiB !== undefined;
    let has_floor: bool =
        vcpus_option.is_some() || memory_option.is_some() || disk_option.is_some();
    if !named.is_empty() && has_floor {
        // What: the floors as the refusal describes them.
        // Why:  the caller reads back what they asked for.
        //
        // In TS you'd write (pseudocode):
        // const asked = describeSizeRequest({ request });
        let asked: String = describe_size_request(vcpus_option, memory_option, disk_option);
        return refusal(format!(
            "a size is named two ways at once: {override_options} names \"{named}\", and --vcpus, --memory or --disk-gib asks for {asked}; name a size with {override_options} alone, or set --vcpus, --memory and --disk-gib and let the backend take the size that fits"
        ));
    }
    // What: the current moment both kept files are judged against.
    // Why:  a zone or price copy older than a day is handed over.
    //
    // In TS you'd write (pseudocode):
    // const now = new Date();
    let now_ms: i64 = system_clock_ms();
    // What: the project id, or nothing when it cannot be read without asking gcloud.
    // Why:  the kept machine-types file is named by its digest.
    //
    // In TS you'd write (pseudocode):
    // const project = await resolveGcloudProject();
    let Some(project) = project_id(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the account's mvm cache folder, or nothing when HOME is unset.
    // Why:  both kept folders stand under it and the kept line prints it.
    //
    // In TS you'd write (pseudocode):
    // const cacheDir = join(userCacheHome({ home: homedir(), xdgCacheHome: process.env.XDG_CACHE_HOME ?? '' }), 'mvm');
    let Some(cache_dir) = cache_dir_for(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the kept machine-types folder both kept files and the printed line name.
    // Why:  the kept zone list sits there and the kept line tells a person to delete that folder.
    //
    // In TS you'd write (pseudocode):
    // const keptDir = keptMachineTypesDir();
    let kept_dir: PathBuf = cache_dir.join(KEPT_MACHINE_TYPES_DIR_NAME);
    // What: the ordered selected zones,
    // or nothing when today's program would ask gcloud for them,
    // or today's refusal of a region holding no zone.
    // Why:  a fresh kept zone list answers a region or the default zone set without a provider request.
    //
    // In TS you'd write (pseudocode):
    // const zones = await keptGcloudZones({ location, project });
    let zones: Vec<String> = match selected_zones(
        who,
        location.as_deref(),
        kept_dir.as_path(),
        project.as_str(),
        now_ms,
    ) {
        // The selected zones were read without asking Google Cloud.
        Ok(Some(zones)) => zones,
        // A kept zone list is needed but missing, damaged or stale, so today's program asks and keeps it.
        Ok(None) => return SizesAnswer::HandOver,
        // A named region holds no zone, in today's refusal words.
        Err(message) => return refusal(message),
    };
    // What: the dated price list file under its configured folder.
    // Why:  every row's rate and read day come from it.
    //
    // In TS you'd write (pseudocode):
    // const pricePath = join(priceListsDir(), 'gcloud-compute.json');
    let price_path: PathBuf = price_lists_dir_for(who, cache_dir.as_path())
        .join(format!("{GCLOUD_PRICE_LIST_NAME}.json"));
    // What: the price list read from disk, or nothing when it is damaged.
    // Why:  a damaged copy is refreshed by today's program, which this cannot do.
    //
    // In TS you'd write (pseudocode):
    // const cached = await readDatedCopyFile({ path: pricePath, isEntries: isGcloudPriceEntries });
    let Some(prices) = read_dated_price_list(price_path.as_path(), gcloud_price_entries) else {
        return SizesAnswer::HandOver;
    };
    if !dated_price_list_is_fresh(prices.saved_at_ms, now_ms) {
        return SizesAnswer::HandOver;
    }
    // What: the kept file of this project, named by the digest of its id.
    // Why:  no project id is written into the file name.
    //
    // In TS you'd write (pseudocode):
    // const keptFile = keptPath({ dir: keptDir, project });
    let kept_path: PathBuf = kept_answer_path(kept_dir.as_path(), project.as_str(), KEPT_SHAPE, "");
    // What: the zones the kept file holds, or nothing when it is missing or holds a bad record.
    // Why:  a missing or damaged file makes today's program ask Google Cloud.
    //
    // In TS you'd write (pseudocode):
    // const kept = await readKeptZones(keptFile);
    let Some(kept) = read_kept_zones(kept_path.as_path()) else {
        return SizesAnswer::HandOver;
    };
    // What: each selected zone's kept answer, in the selected order.
    // Why:  every one of them must be young for the listing to answer without a request.
    //
    // In TS you'd write (pseudocode):
    // const answers = zones.map((zone) => kept.get(zone));
    let mut zone_answers = Vec::with_capacity(zones.len());
    // What: the oldest `readAt` text among the selected zones seen so far.
    // Why:  the kept line names that time, sorted as text like today's line.
    //
    // In TS you'd write (pseudocode):
    // const oldest = answers.map((answer) => answer.readAt).toSorted()[0];
    let mut oldest_read_at: Option<&str> = None;
    for zone_name in zones.as_slice() {
        // What: this zone's kept answer, or a hand-over when the file does not hold it.
        // Why:  a zone with no kept answer is asked of Google Cloud.
        //
        // In TS you'd write (pseudocode):
        // const answer = fresh.get(zone); if (answer === undefined) return;
        let Some(zone_answer) = kept.get(zone_name.as_str()) else {
            return SizesAnswer::HandOver;
        };
        if !kept_answer_is_fresh(zone_answer.read_at_ms, now_ms) {
            return SizesAnswer::HandOver;
        }
        // The smaller of this zone's read time and the oldest kept so far.
        let read_at_text: &str = zone_answer.read_at.as_str();
        let older: &str = match oldest_read_at {
            None => read_at_text,
            Some(current) => {
                if read_at_text < current {
                    read_at_text
                } else {
                    current
                }
            }
        };
        oldest_read_at = Some(older);
        zone_answers.push(zone_answer);
    }
    // What: the line saying the types came from the kept answer and how to read them anew.
    // Why:  today's listing appends it whenever a zone came from the kept file.
    //
    // In TS you'd write (pseudocode):
    // const keptLine = `machine types as read from Google Cloud at ${oldest} or later; delete ${keptDir} to read them anew`;
    let kept_line: String = match oldest_read_at {
        // The selected zones are never empty, so a time was found.
        Some(oldest) => format!(
            "machine types as read from Google Cloud at {oldest} or later; delete {} to read them anew",
            kept_dir.display(),
        ),
        // Without a time no kept line is printed.
        None => String::new(),
    };
    // What: whether the job needs a graphics card, so candidates attach and price one.
    // Why:  the card changes prices and the printed row.
    //
    // In TS you'd write (pseudocode):
    // const graphicsCard = needs.includes('graphics-card');
    let graphics_card: bool = declares_need(needs.as_slice(), "graphics-card");
    // What: one string naming the selected zones for the header and refusals.
    // Why:  today's lines join them with `, `.
    //
    // In TS you'd write (pseudocode):
    // const zonesJoined = zones.join(', ');
    let zones_joined: String = zones.join(", ");
    // What: the price-list clause every header and row prints.
    // Why:  the read day comes from the kept copy.
    //
    // In TS you'd write (pseudocode):
    // const listClause = `Google Cloud price list read on ${prices.readOn}`;
    let list_clause: String = format!("Google Cloud price list read on {}", prices.read_on);
    if !named.is_empty() {
        // What: the wanted type's records in the selected zones, in zone order.
        // Why:  today's program asks Google Cloud when the kept answers lack the named type,
        // and this program hands that question over.
        //
        // In TS you'd write (pseudocode):
        // const known = young.flatMap((answer) => answer.types.filter((type) => type.name === named));
        let mut known: Vec<&KeptMachineType> = Vec::new();
        for zone_answer in zone_answers.as_slice() {
            for machine_type in zone_answer.types.as_slice() {
                if machine_type.name == named {
                    known.push(machine_type);
                }
            }
        }
        if known.is_empty() {
            return SizesAnswer::HandOver;
        }
        // What: the named type's records that meet the job's needs, or the refusal today's program raises.
        // Why:  a named type without KVM or without a card it needs is refused before pricing.
        //
        // In TS you'd write (pseudocode):
        // const types = machineTypesThatMeetTheNeeds({ named, needs, types: known });
        let types: Vec<&KeptMachineType> =
            match machine_types_that_meet_the_needs(named.as_str(), needs.as_slice(), known) {
                // Every wanted record meets the needs.
                Ok(filtered) => filtered,
                // A need the named type cannot meet is explained in today's words.
                Err(message) => return refusal(message),
            };
        // What: those records grouped by the zone their own record names.
        // Why:  the first selected zone offering the named type supplies its candidate.
        //
        // In TS you'd write (pseudocode):
        // const grouped = typesByZone(types);
        let grouped = group_types_by_zone(types.as_slice());
        // What: the named candidate, or nothing when no selected zone offers it.
        // Why:  today's program refuses when none offers it.
        //
        // In TS you'd write (pseudocode):
        // const candidate = namedCandidate({ graphicsCard, grouped, named, prices, zones });
        let candidate: Option<Candidate> = named_candidate(
            &zones,
            &grouped,
            named.as_str(),
            graphics_card,
            prices.entries.as_slice(),
            prices.read_on.as_str(),
        );
        let Some(chosen) = candidate else {
            return refusal(format!(
                "no Google Cloud machine type is named \"{named}\" in {zones_joined}; name another type with {override_options} or drop it and let the floors choose"
            ));
        };
        // What: the two lines and the kept line today's named listing prints.
        // Why:  the caller reads the header and the one row taken exactly as typed.
        //
        // In TS you'd write (pseudocode):
        // return { lines: [`on Google Cloud in ${zones.join(', ')}, a create that names a machine type outright makes it exactly as typed:`, sizesRow({ candidate, rental, taken: true }), ...keptLines] };
        let mut stdout: String = String::new();
        stdout.push_str(format!(
            "on Google Cloud in {zones_joined}, a create that names a machine type outright makes it exactly as typed:\n"
        )
        .as_str(),);
        stdout.push_str(sizes_row(&chosen, rental.as_str(), true, list_clause.as_str()).as_str());
        stdout.push('\n');
        if !kept_line.is_empty() {
            stdout.push_str(kept_line.as_str());
            stdout.push('\n');
        }
        return SizesAnswer::Answered {
            stdout,
            stderr: String::new(),
            status: 0,
        };
    }
    // What: every machine type the selected zones offered, in zone order.
    // Why:  the floors path filters all of them by need, architecture and floor.
    //
    // In TS you'd write (pseudocode):
    // const types = zones.flatMap((zone) => fresh.get(zone)?.types ?? []);
    let mut all_types: Vec<&KeptMachineType> = Vec::new();
    for zone_answer in zone_answers.as_slice() {
        all_types.extend(zone_answer.types.iter());
    }
    // What: those types that meet the job's needs.
    // Why:  a job needing KVM or a card is offered no type without it.
    //
    // In TS you'd write (pseudocode):
    // const types = machineTypesThatMeetTheNeeds({ named: '', needs, types: allTypes });
    let types: Vec<&KeptMachineType> =
        match machine_types_that_meet_the_needs("", needs.as_slice(), all_types) {
            // Every type meets the needs.
            Ok(filtered) => filtered,
            // The floors path has no named type to refuse, so an error cannot arise; keep today's answer if one ever did.
            Err(message) => return refusal(message),
        };
    // What: the floors in effect, the caller's own or the default's.
    // Why:  the filter and the header print these.
    //
    // In TS you'd write (pseudocode):
    // const floors = floorsInEffect({ named: false, request });
    let floors: Floors = floors_in_effect(vcpus_option, memory_option, disk_option);
    // What: the description of the floors the header prints.
    // Why:  today's header says which floors it used and where they came from.
    //
    // In TS you'd write (pseudocode):
    // const floorsText = describeFloors(floors);
    let floors_text: String = describe_floors(&floors);
    // What: the architecture the selected image requires.
    // Why:  an arm64 image leaves every X86_64 type out.
    //
    // In TS you'd write (pseudocode):
    // const architecture = imageArchitectureOf(image);
    let architecture: &str = match image.as_deref() {
        // An image whose name holds `arm64` asks for ARM64 machines.
        Some(image_name) => {
            if image_name.to_lowercase().contains("arm64") {
                "ARM64"
            } else {
                "X86_64"
            }
        }
        // Without an image the default X86_64 family is used.
        None => "X86_64",
    };
    // What: the types grouped by the zone their own record names.
    // Why:  today's listing walks the selected zones in order and their types in listing order.
    //
    // In TS you'd write (pseudocode):
    // const grouped = typesByZone(types);
    let grouped = group_types_by_zone(types.as_slice());
    // What: one candidate per machine type and region offered, collected in zone order.
    // Why:  the same type in two zones of one region is listed once.
    //
    // In TS you'd write (pseudocode):
    // const candidates = [];
    let mut candidates: Vec<Candidate> = Vec::new();
    // What: `BTreeSet::new()` starts the empty set of type-and-region keys already collected.
    // Why:  a repeated type and region pair is skipped.
    //
    // In TS you'd write (pseudocode):
    // const seen = new Set();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for zone_name in zones.as_slice() {
        let Some(offered) = grouped.get(zone_name.as_str()) else {
            continue;
        };
        for machine_type in offered.as_slice() {
            // What: the type's architecture, X86_64 when its record omitted it.
            // Why:  the image's architecture filters types.
            //
            // In TS you'd write (pseudocode):
            // const typeArchitecture = (type.architecture ?? 'X86_64').toUpperCase();
            let type_architecture: String = match machine_type.architecture.as_deref() {
                // The record named an architecture; today's comparison is upper-case.
                Some(word) => word.to_uppercase(),
                // A type without the field is an X86_64 one.
                None => String::from("X86_64"),
            };
            if type_architecture != architecture {
                continue;
            }
            if !meets_floors(&floors, *machine_type) {
                continue;
            }
            // What: the key naming this machine type and region pair.
            // Why:  the pair is collected once even across zones of one region.
            //
            // In TS you'd write (pseudocode):
            // const key = `${type.name} in ${type.region}`;
            let key: String = format!("{} in {}", machine_type.name, machine_type.region);
            if seen.contains(key.as_str()) {
                continue;
            }
            seen.insert(key);
            candidates.push(candidate_of(
                *machine_type,
                graphics_card,
                prices.entries.as_slice(),
                prices.read_on.as_str(),
            ));
        }
    }
    if candidates.is_empty() {
        return refusal(format!(
            "nothing on Google Cloud in {zones_joined} can be made with {floors_text}; name a machine type outright with {override_options}; {kept_line}"
        ));
    }
    // What: the candidates sorted cheapest first by the rental kind's pinned rate, ties by size and name.
    // Why:  the first is the one a create would take and the printed rows are its first four.
    //
    // In TS you'd write (pseudocode):
    // const ordered = candidates.toSorted(byPinnedPrice(rental));
    candidates.sort_by(|left, right| {
        return compare_candidates(left, right, rental.as_str());
    });
    // What: how many of the ordered rows are printed.
    // Why:  at most the four sizes the listing shows.
    //
    // In TS you'd write (pseudocode):
    // const rows = ordered.slice(0, LISTED_SIZES);
    let row_count: usize = candidates.len().min(LISTED_SIZES);
    // What: the rate word this rental kind uses in the header.
    // Why:  spot and on-demand listings name their rate differently.
    //
    // In TS you'd write (pseudocode):
    // const rateWord = rental === 'spot' ? 'spot' : 'standard';
    let rate_word: &str = if rental == "spot" { "spot" } else { "standard" };
    // What: whether exactly one machine type fits, for the header's singular or plural words.
    // Why:  today's header says `type fits` for one and `types fit` for more.
    //
    // In TS you'd write (pseudocode):
    // const fitWords = candidates.length === 1 ? 'type fits' : 'types fit';
    let fit_words: &str = if candidates.len() == 1 {
        "type fits"
    } else {
        "types fit"
    };
    // What: the header and the printed rows, each newline terminated.
    // Why:  `main` writes them on standard output as today's program does.
    //
    // In TS you'd write (pseudocode):
    // const lines = [header, ...rows.map(...), ...keptLines];
    let mut stdout: String = String::new();
    stdout.push_str(
        format!(
            "on Google Cloud in {zones_joined}, {} machine {fit_words} {floors_text}, ordered cheapest first by the {rate_word} rate from the {list_clause}; the first {row_count}:\n",
            candidates.len(),
        )
        .as_str(),
    );
    for (index, candidate) in candidates.iter().take(LISTED_SIZES).enumerate() {
        // What: whether this printed row is the one a create would take.
        // Why:  the cheapest candidate is the first row and carries the mark.
        //
        // In TS you'd write (pseudocode):
        // const taken = candidate === ordered[0];
        let taken: bool = index == 0;
        stdout
            .push_str(sizes_row(candidate, rental.as_str(), taken, list_clause.as_str()).as_str());
        stdout.push('\n');
    }
    if !kept_line.is_empty() {
        stdout.push_str(kept_line.as_str());
        stdout.push('\n');
    }
    return SizesAnswer::Answered {
        stdout,
        stderr: String::new(),
        status: 0,
    };
}

/// Build today's refusal answer for a message.
/// What:
///     `fn refusal(message: String) -> SizesAnswer` answers exit status one
///     with `mvm: ` and the message on standard error and nothing on standard output.
///     Its sibling is the answered listing with status zero.
/// Why:
///     Today's command line prints a thrown failure exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(message: string) {
///   return { kind: 'answered', stdout: '', stderr: `mvm: ${message}\n`, status: 1 };
/// }
/// ```
fn refusal(message: String) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("mvm: {message}\n"),
        status: 1,
    };
}

//endregion Answering
