//! Decide the planted controls of a parallel launch and start the needed controls units.
//!
//! What:
//!  Uses a proving record when one exists,
//!  otherwise starts one capped controls unit per distinct image,
//!  offers it to campaign units only when its exact invocation still runs,
//!  and reports unresolved tags or refusals.
//! Why:
//!  Campaign units share one planted-controls run per image without waiting for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-parallel.ts: startPlantedControls, PlantedLaunch
//! ```

/// Import the write trait for proof diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(message);
/// ```
use std::io::Write;
/// Import the shared gate proof limits record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExecutionLimits = { readonly memory: string; readonly pidsLimit: number };
/// ```
use git_policy_cli_container_tests::gate_proof::{
    CAMPAIGN_PREFIX,
    ExecutionLimits,
};
/// Import the shared unit state record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitState = { state: string; invocation: string };
/// ```
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
/// Import the random token source shared with the rental tooling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// randomUUID().replaceAll('-', '');
/// ```
use git_policy_cli_container_tests::remote_verdict_production_process::RandomTokens;
/// Import the shared container limit parser and its input record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseContainerLimitOptions({ options, acceptPidsLimit: true });
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limit_options::{
    ParseContainerLimitOptionsInput,
    ParsedContainerLimitOptions,
    parse_container_limit_options,
};
/// Import the shared POSIX path join.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(options.root, 'package', 'git-policy', 'cli', 'target', 'verification');
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
/// Import the shared launcher options record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LauncherOptions = { ... };
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptions;
/// Import the shared planned unit record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitPlan = { readonly unit: string; readonly tag: string; ... };
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_unit_plan::UnitPlan;
/// Import the planted evidence refusal type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NativeVerificationError | CargoMutantsToolingError | Error
/// ```
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the proof lookup with an injected stdout sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// passingPlantedControls({ evidenceRoot, evidencePrefix, image, limits, key, harness });
/// ```
use crate::planted_evidence_proof::passing_planted_controls_into;
/// Import the controls key builder and control record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// controlsKeyOf(controls)
/// ```
use crate::planted_evidence_record::{
    ControlsKey,
    PlantedControl,
    controls_key_of,
};
/// Import the exact invocation running check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isInvocationRunning({ state, invocation });
/// ```
use crate::planted_evidence_unit_state::is_invocation_running;
/// Import the coordination variable name and serializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedUnitsEnvironmentVariable, plantedUnitsText
/// ```
use crate::planted_units_control_units::{
    PLANTED_UNITS_ENVIRONMENT_VARIABLE,
    PlantedUnit,
    planted_units_text,
};
/// Import the skip entry constant and controls unit planner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// authoritativeVariables, planControlsUnit, skipPlantedEntry
/// ```
use crate::planted_units_parallel_plan::{
    SKIP_PLANTED_ENTRY,
    authoritative_variables,
    plan_controls_unit,
};

/// How the launcher learns the full ID of the image a tag names.
///
/// What:
///  One typed answer:
///  the full image ID or the failure text.
/// Why:
///  A failed lookup leaves that tag's campaign unit to plant the controls itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ImageAnswer = { readonly image: string } | { readonly failure: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlantedImageResolution {
    /// Full content-addressed image ID.
    Image(
        /// What:
        /// `String` is the owned full content-addressed image id text;
        /// its sibling `&str` would borrow text that does not outlive the lookup.
        /// Why:
        /// a resolved tag answers this image id for the campaign record.
        String,
    ),
    /// Why the tag did not resolve to a full image ID.
    Failure(
        /// What:
        /// `String` is the owned refusal sentence text;
        /// its sibling `&str` would borrow text that does not outlive the lookup.
        /// Why:
        /// a failed lookup reports this sentence and leaves its unit to plant the controls itself.
        String,
    ),
}

/// One unit start answer from the injected launcher.
///
/// What:
///  `started` says whether `systemd-run` took the unit and `line` is its start line.
/// Why:
///  A refused start is reported with systemd's line and leaves no skip for campaign units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Started = { readonly started: boolean; readonly line: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlantedUnitStart {
    /// True when `systemd-run` exited with status zero.
    pub started: bool,
    /// The start line or trimmed stderr text.
    pub line: String,
}

/// What the launcher decided about the planted controls of a launch.
///
/// What:
///  Lines to print,
///  names of the controls units that started,
///  and the campaign environment entry when one started.
/// Why:
///  Campaign units get the coordination entry only when a running controls unit holds the proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedLaunch = {
///   readonly lines: readonly string[];
///   readonly units: readonly string[];
///   readonly environment: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlantedLaunch {
    /// Lines to print,
    /// one per image or unresolved tag.
    pub lines: Vec<String>,
    /// Names of the controls units that started.
    pub units: Vec<String>,
    /// `NAME=value` entry for campaign units,
    /// empty when no controls unit started.
    pub environment: Vec<String>,
}

/// The inputs and injected effects of one planted controls decision.
///
/// What:
///  Holds the launcher options,
///  campaign plans,
///  controls table,
///  harness identity,
///  optional launch token and callbacks for inspecting images,
///  starting units,
///  inspecting units and receiving proof lines.
/// Why:
///  Tests inject inert stand-ins while production supplies concrete callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Call = {
///   options; plans; inspectImage; start; inspectUnit;
///   controls; harness; launchToken?; stdout;
/// };
/// ```
pub struct StartPlantedControlsCall<'a> {
    /// Validated launcher options of this launch.
    pub options: &'a LauncherOptions,
    /// Campaign units,
    /// whose tags name the images.
    pub plans: &'a [UnitPlan],
    /// Controls table the proof lookup checks against.
    pub controls: &'a [PlantedControl],
    /// Identity of the runner and judge the proof lookup checks against.
    pub harness: &'a str,
    /// Token unique to this launch,
    /// or absent to draw one.
    pub launch_token: Option<&'a str>,
    /// Resolves a tag to its full image ID or failure text.
    pub inspect_image: &'a mut dyn FnMut(&str) -> Result<PlantedImageResolution, PlantedEvidenceError>,
    /// Starts one unit with its systemd-run arguments.
    pub start_unit: &'a mut dyn FnMut(&str, &[String]) -> Result<PlantedUnitStart, PlantedEvidenceError>,
    /// Asks what systemd reports about one started unit.
    pub inspect_unit: &'a mut dyn FnMut(&str) -> Result<UnitState, PlantedEvidenceError>,
    /// Receives proof diagnostic lines.
    pub stdout: &'a mut dyn Write,
}

/// Build the evidence root under a working tree.
///
/// What:
///  Joins the five fixed campaign evidence segments below the launcher root.
/// Why:
///  Proof records written by a controls unit sit in that directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(options.root, 'package', 'git-policy', 'cli', 'target', 'verification')
/// ```
fn evidence_root_of(root: &str) -> String {
    let mut path: String = String::from(root);
    let segments: [&str; 5] = ["package", "git-policy", "cli", "target", "verification"];
    for segment in segments.iter() {
        path = join_path(path.as_str(), segment);
    }
    return path;
}

/// Record one image decision as its printed line and optional started controls unit.
///
/// What:
///  A typed branch record for proved,
///  refused start,
///  running start and ended unit outcomes.
/// Why:
///  The caller needs the line and the optional planted unit without parsing text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ImageDecision = { readonly line: string; readonly started?: PlantedUnit };
/// ```
enum ImageDecision {
    /// A record already proves the image.
    Proved(
        /// What:
        /// `String` is the owned line naming the record that already proves the image;
        /// its sibling `&str` would borrow text that does not outlive the decision.
        /// Why:
        /// the caller prints this line instead of starting a controls unit.
        String,
    ),
    /// No proof exists and the controls unit did not start.
    StartRefused(
        /// What:
        /// `String` is the owned systemd start line of the refused unit;
        /// its sibling `&str` would borrow text that does not outlive the decision.
        /// Why:
        /// the caller reports this line when the controls unit could not start.
        String,
    ),
    /// The controls unit started and its exact invocation is running.
    Running {
        /// Line naming the unit,
        /// invocation and log.
        line: String,
        /// Entry offered to campaign units.
        unit: PlantedUnit,
    },
    /// The controls unit started but is no longer the running invocation.
    Ended(
        /// What:
        /// `String` is the owned line naming the unit that is no longer running;
        /// its sibling `&str` would borrow text that does not outlive the decision.
        /// Why:
        /// the caller reports this line when the started unit already ended.
        String,
    ),
}

/// Decide one image and record its line and optional started controls unit.
///
/// What:
///  Looks for a proving record first,
///  otherwise plans and starts the controls unit,
///  then asks whether that exact invocation still runs.
/// Why:
///  A proved image starts nothing and a unit that ended at once is never offered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function decideImage({ image, tag }): Promise<ImageDecision>
/// ```
fn decide_image(
    call: &mut StartPlantedControlsCall<'_>,
    evidence_root: &str,
    image: &str,
    tag: &str,
    limits: &ExecutionLimits,
    key: &ControlsKey,
    taken: &[String],
    token: &str,
) -> Result<ImageDecision, PlantedEvidenceError> {
    // What: Ask the proof lookup for a record that proves this image.
    // Why: A prior passing run means no controls unit needs to start.
    let proof: Vec<String> = passing_planted_controls_into(
        evidence_root,
        CAMPAIGN_PREFIX,
        image,
        limits,
        key,
        call.harness,
        call.stdout,
    )?;
    if let Some(record) = proof.first() {
        return Ok(ImageDecision::Proved(format!(
            "Planted controls for image {image}: proved by {record}; no controls unit started, and each campaign unit logs that record."
        )));
    }
    // What: Plan the controls unit for this image.
    // Why: The name and arguments are needed before asking systemd-run to start it.
    let planned = plan_controls_unit(
        call.options,
        image,
        tag,
        taken,
        token,
    )
    .map_err(|error| return PlantedEvidenceError::tooling(error.message().to_string()))?;
    // What: Ask the injected starter to start the unit.
    // Why: A refused start leaves the campaign units to plant the controls themselves.
    let started: PlantedUnitStart = (call.start_unit)(
        planned.unit.as_str(),
        planned.systemd_run_arguments.as_slice(),
    )?;
    if !started.started {
        return Ok(ImageDecision::StartRefused(format!(
            "Planted controls for image {image}: no record proves them and unit {} did not start ({}); the campaign units plant the controls themselves.",
            planned.unit, started.line
        )));
    }
    // What: Ask systemd which invocation started under that unit name.
    // Why: Only the exact running invocation may hold the proof for campaign units.
    let unit_state: UnitState = (call.inspect_unit)(planned.unit.as_str())?;
    if is_invocation_running(&unit_state, unit_state.invocation.as_str()) {
        return Ok(ImageDecision::Running {
            line: format!(
                "Planted controls for image {image}: no record proves them, so unit {} (invocation {}) runs them beside the campaign units (log {}). The campaign units skip them without proof; their results hold only once that unit ends with a planted-controls-passed.json, and its log ends with the record path or with the control that was not noticed.",
                planned.unit, unit_state.invocation, planned.log
            ),
            unit: PlantedUnit {
                image: image.to_string(),
                unit: planned.unit,
                log: planned.log,
                invocation: unit_state.invocation,
            },
        });
    }
    // What: Name the state of a unit that is no longer the running invocation.
    // Why: An unknown state is reported as gone, every other state by its name.
    let state_text: String = if unit_state.state.is_empty() {
        String::from("gone")
    } else {
        unit_state.state
    };
    return Ok(ImageDecision::Ended(format!(
        "Planted controls for image {image}: unit {} started but is already {state_text}, so the campaign units plant the controls themselves; see {}.",
        planned.unit, planned.log
    )));
}

/// Decide,
/// for every image,
/// whether its controls are proved,
/// run beside the units or left to each unit.
///
/// What:
///  Refuses launcher-owned overrides,
///  honours the skip entry,
///  parses container limits,
///  resolves tags,
///  checks proofs and starts controls units for unproved images.
/// Why:
///  Campaign units share one proof per image without waiting for the controls run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startPlantedControls({ options, plans, inspectImage, start, inspectUnit, launchToken }): Promise<PlantedLaunch>
/// ```
pub fn start_planted_controls(
    call: &mut StartPlantedControlsCall<'_>,
) -> Result<PlantedLaunch, PlantedEvidenceError> {
    // What: Check whether a `--setenv` names a launcher-owned variable.
    // Why: An override would run another image than the one inspected for proof.
    let mut overridden: Vec<String> = Vec::new();
    for name in authoritative_variables(call.options) {
        let prefix: String = format!("{name}=");
        if call
            .options
            .extra_environment
            .iter()
            .any(|entry| return entry.starts_with(prefix.as_str()))
        {
            overridden.push(name);
        }
    }
    if !overridden.is_empty() {
        let pronoun: &str = if overridden.len() == 1 { "it" } else { "them" };
        let message: String = format!(
            "--setenv cannot set {}: the launcher sets {pronoun} for each unit, from the image it inspected, so an override would run another image than the one the planted controls are proved for.",
            overridden.join(", ")
        );
        return Err(PlantedEvidenceError::tooling(message));
    }
    // What: Return the skip decision before inspecting any image or limits.
    // Why: A person's skip starts nothing and needs no proof.
    if call
        .options
        .extra_environment
        .iter()
        .any(|entry| return entry == SKIP_PLANTED_ENTRY)
    {
        return Ok(PlantedLaunch {
            lines: vec![format!(
                "Planted controls: {SKIP_PLANTED_ENTRY} was given, so no controls unit started and the campaign units skip the controls without proof."
            )],
            units: Vec::new(),
            environment: Vec::new(),
        });
    }
    // What: Build the memory and CPU option list the limit parser reads.
    // Why: A record must have been made at or under the campaign's bounds.
    let mut limit_options: Vec<String> = Vec::new();
    if let Some(memory) = call.options.memory.as_ref() {
        limit_options.push(String::from("--memory"));
        limit_options.push(memory.clone());
    }
    if let Some(cpus) = call.options.cpus.as_ref() {
        limit_options.push(String::from("--cpus"));
        limit_options.push(cpus.clone());
    }
    let no_valueless_flags: Vec<String> = Vec::new();
    let parsed: ParsedContainerLimitOptions = parse_container_limit_options(
        &ParseContainerLimitOptionsInput {
            options: limit_options.as_slice(),
            accept_pids_limit: true,
            valueless_flags: no_valueless_flags.as_slice(),
        },
    )
    .map_err(|error| return PlantedEvidenceError::tooling(error.to_string()))?;
    // What: Keep the memory and process bounds the proof lookup compares.
    // Why: CPU count is not part of the recorded proof limits.
    let limits: ExecutionLimits = ExecutionLimits {
        memory: parsed.limits.memory.clone(),
        pids_limit: parsed.limits.pids_limit,
    };
    // What: Resolve every plan's tag to its full image ID.
    // Why: Tags may move while a unit waits, so the full ID names the image.
    let mut resolved: Vec<(String, Result<PlantedImageResolution, PlantedEvidenceError>)> =
        Vec::new();
    for plan in call.plans.iter() {
        let answer = (call.inspect_image)(plan.tag.as_str());
        resolved.push((plan.tag.clone(), answer));
    }
    // What: Keep unresolved tag lines and the first tag of each distinct image.
    // Why: Units of one image share one controls run and unresolved tags plant controls themselves.
    let mut unresolved: Vec<String> = Vec::new();
    let mut images: Vec<(String, String)> = Vec::new();
    for (tag, answer) in resolved {
        match answer? {
            PlantedImageResolution::Failure(failure) => unresolved.push(format!(
                "Planted controls: the image of tag {tag} did not resolve ({failure}); that campaign unit plants the controls itself."
            )),
            PlantedImageResolution::Image(image) => {
                if !images.iter().any(|(known, _known_tag)| return known == &image) {
                    images.push((image, tag));
                }
            }
        }
    }
    // What: Build the evidence root and the controls key once.
    // Why: Every image proof lookup reads the same directory and controls table.
    let evidence_root: String = evidence_root_of(call.options.root.as_str());
    let key: ControlsKey = controls_key_of(call.controls);
    // What: Draw or copy the launch token once per decision.
    // Why: Every controls unit of this launch gets the same unique name suffix.
    let token: String = match call.launch_token {
        Some(given) => String::from(given),
        None => RandomTokens::default().hex_token(),
    };
    // What: Collect campaign unit names the controls unit name must differ from.
    // Why: A controls unit must never be mistaken for a campaign unit.
    let mut taken: Vec<String> = Vec::new();
    for plan in call.plans.iter() {
        taken.push(plan.unit.clone());
    }
    // What: Decide every distinct image in first-occurrence order.
    // Why: Output lines and the environment keep the reference order.
    let mut decided_lines: Vec<String> = Vec::new();
    let mut running: Vec<PlantedUnit> = Vec::new();
    for (image, tag) in images.iter() {
        let decision: ImageDecision = decide_image(
            call,
            evidence_root.as_str(),
            image.as_str(),
            tag.as_str(),
            &limits,
            &key,
            taken.as_slice(),
            token.as_str(),
        )?;
        match decision {
            ImageDecision::Proved(line) => decided_lines.push(line),
            ImageDecision::StartRefused(line) => decided_lines.push(line),
            ImageDecision::Running {
                line,
                unit,
            } => {
                decided_lines.push(line);
                running.push(unit);
            }
            ImageDecision::Ended(line) => decided_lines.push(line),
        }
    }
    // What: Join unresolved lines before decided lines.
    // Why: The reference prints unresolvable tags before image decisions.
    let mut lines: Vec<String> = unresolved;
    lines.extend(decided_lines);
    // What: Collect started unit names and the campaign environment entry.
    // Why: Campaign units wait for started units and skip only when one started.
    let mut units: Vec<String> = Vec::new();
    for unit in running.iter() {
        units.push(unit.unit.clone());
    }
    let environment: Vec<String> = if running.is_empty() {
        Vec::new()
    } else {
        vec![format!(
            "{PLANTED_UNITS_ENVIRONMENT_VARIABLE}={}",
            planted_units_text(running.as_slice())
        )]
    };
    return Ok(PlantedLaunch {
        lines,
        units,
        environment,
    });
}
