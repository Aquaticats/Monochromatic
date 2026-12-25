//! What:
//!  The doctor-report reading after the migration and its planted faults.
//! Why:
//!  The reading runs the installed program inside the migrated checkout and
//!  judges the route's section through its claim commands.

/// Import the fixture names the doctor reading's fault commands spell.
/// What:
///     `CHECKOUT_DATASET` and `MIGRATION_CHECKOUT_DATASET` are the old and migrated checkout datasets the configuration
///     fault swaps;
///     `CHECKOUT_PATH` and `MIGRATION_CHECKOUT` are their mountpoints;
///     `CHECKOUT_RECORD` and `CONFIGURATION_PATH` are the record and handler configuration the faults change or remove;
///     `CRATE_PACKAGE`,
///     `RELEASE_BINARY` and `INSTALLED_PROGRAM` are the package folder the fault rebuilds in,
///     the built binary and its root-owned installed copy.
/// Why:
///     Each planted fault edits one of those files or rebuilds the route-section source,
///     and its put-back restores the same path,
///     so the fault commands name the fixtures through these constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkoutDataset, checkoutPath, checkoutRecord, configurationPath, cratePackage, installedProgram, migrationCheckout, migrationCheckoutDataset, releaseBinary } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    CHECKOUT_DATASET,
    CHECKOUT_PATH,
    CHECKOUT_RECORD,
    CONFIGURATION_PATH,
    CRATE_PACKAGE,
    INSTALLED_PROGRAM,
    MIGRATION_CHECKOUT,
    MIGRATION_CHECKOUT_DATASET,
    RELEASE_BINARY,
};
/// Keep the doctor command's public names available to callers of the report.
pub use crate::check_guest_checkout_boot_migration_doctor_claims::{
    PlantedFault,
    READING_MARKER,
    THE_WRAPPER_FOLDER,
    THE_WRAPPER_PATH,
};
/// Import the two builders of the doctor reading's commands and expected markers.
/// What:
///     `reading_commands(fault)` answers the shell lines that link the wrapper,
///     plant and later put back the optional fault,
///     run the doctor and apply the claims;
///     `reading_markers()` answers the marker lines one green reading prints.
/// Why:
///     `doctor_report_step` builds one migration step from them,
///     and the same module captured the claim text these builders return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readingCommands, readingMarkers } from './migration-doctor-report.ts';
/// ```
use crate::check_guest_checkout_boot_migration_doctor_claims::{
    reading_commands,
    reading_markers,
};
/// Import the record of one named migration step.
/// What:
///     `MigrationStep` holds a step's name,
///     section heading,
///     command lines,
///     optional markers,
///     optional log name and optional timeout.
/// Why:
///     `doctor_report_step` returns the doctor reading packaged as one such step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MigrationStep { name: string; section: string; commands: string[]; markers?: string[]; log?: string; timeoutMilliseconds?: number }
/// ```
use crate::check_guest_checkout_boot_migration_step::MigrationStep;
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `the_fault_named` and `doctor_report_step` answer `Result<_, GuestScriptRefusal>`,
///     so a fault word that names no planted fault refuses in the plain-error class the captured TypeScript threw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("'no-such-fault' names no fault this reading can plant; it plants ...");
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the shell words that set a guest build's jobs and codegen units.
/// What:
///     `guest_build_words()` computes the job count and codegen units from the guest's own processors and memory;
///     its sibling fixed `CARGO_BUILD_JOBS=1` kept a large guest on one processor.
/// Why:
///     the planted-fault rebuild prefixes these words to its compiler command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBuildWords } from './guest-build-shell-words.ts';
/// ```
use crate::guest_build_shell_words::guest_build_words;

/// What:
///     `fn release_rebuild() -> Vec<String>` answers the guest shell lines that rebuild only the release binary in
///     `CRATE_PACKAGE`
///     and install it over `INSTALLED_PROGRAM`.
/// Why:
///     The third planted fault edits the route-section source file,
///     so the doctor must run a rebuilt binary for the edit to show;
///     the other two faults change only configuration and records and do not need a rebuild.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function releaseRebuild(): string[] { /* cd cratePackage; cargo build --release --bins; install over installedProgram */ }
/// ```
fn release_rebuild() -> Vec<String> {
    return vec![
        format!("cd {CRATE_PACKAGE}"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        format!(
            "{} cargo build --release --locked --bins > /root/step19-fault-release-build.log 2>&1",
            guest_build_words()
        ),
        String::from("tail --lines=3 /root/step19-fault-release-build.log"),
        format!(
            "install --mode=0755 --owner=root --group=root {RELEASE_BINARY} {INSTALLED_PROGRAM}"
        ),
    ];
}

/// The three faults this reading can plant,
/// in its listed order.
pub fn the_faults() -> Vec<PlantedFault> {
    let section_source: String = format!(
        "{CRATE_PACKAGE}/src/extra_working_folders_for_one_project/printing_the_zfs_route_section_from_one_gather_of_facts/the_route_section.rs"
    );
    let as_built: &str = "/root/step19-the-route-section-as-the-build-left-it.rs";
    let mut drop_plant: Vec<String> = vec![
        format!("test -f {as_built} || cp {section_source} {as_built}"),
        format!("cp {as_built} {section_source}"),
        format!(
            "sed --in-place 's/^    let mut lines: Vec<CheckReport> = route_checks(&facts.route);$/&\\n    lines.retain(|report| return report.check.name() != \"zed-wiring\");/' {section_source}"
        ),
        format!(
            "test \"$(grep --count 'lines.retain(|report| return report.check.name()' {section_source} || true)\" = 1"
        ),
    ];
    drop_plant.extend(release_rebuild());
    drop_plant.push(format!("cd {MIGRATION_CHECKOUT}"));
    let mut drop_put_back: Vec<String> = vec![format!("cp {as_built} {section_source}")];
    drop_put_back.extend(release_rebuild());
    drop_put_back.push(format!("cd {MIGRATION_CHECKOUT}"));
    return vec![
        PlantedFault {
            name: String::from("the-configuration-names-the-boot-checkout"),
            plant: vec![
                format!(
                    "cp {CONFIGURATION_PATH} /root/step19-configuration-as-the-page-wrote-it.jsonc"
                ),
                format!(
                    "sed --in-place 's|\"checkout\": \"{MIGRATION_CHECKOUT}\"|\"checkout\": \"{CHECKOUT_PATH}\"|' {CONFIGURATION_PATH}"
                ),
                format!(
                    "sed --in-place 's|\"checkoutDataset\": \"{MIGRATION_CHECKOUT_DATASET}\"|\"checkoutDataset\": \"{CHECKOUT_DATASET}\"|' {CONFIGURATION_PATH}"
                ),
                format!("cat {CONFIGURATION_PATH}"),
            ],
            put_back: vec![
                format!(
                    "cp /root/step19-configuration-as-the-page-wrote-it.jsonc {CONFIGURATION_PATH}"
                ),
                format!("cat {CONFIGURATION_PATH}"),
            ],
        },
        PlantedFault {
            name: String::from("the-record-is-taken-away"),
            plant: vec![
                format!("cp {CHECKOUT_RECORD} /root/step19-checkout-record-before-the-fault.json"),
                format!("rm --force {CHECKOUT_RECORD}"),
                format!("test ! -e {CHECKOUT_RECORD}"),
            ],
            put_back: vec![
                format!("cp /root/step19-checkout-record-before-the-fault.json {CHECKOUT_RECORD}"),
                format!("cat {CHECKOUT_RECORD}"),
            ],
        },
        PlantedFault {
            name: String::from("one-check-line-is-dropped"),
            plant: drop_plant,
            put_back: drop_put_back,
        },
    ];
}

/// The fault one environment word names.
pub fn the_fault_named(name: &str) -> Result<PlantedFault, GuestScriptRefusal> {
    let faults: Vec<PlantedFault> = the_faults();
    for fault in &faults {
        if fault.name == name {
            return Ok(fault.clone());
        }
    }
    let known: Vec<String> = faults
        .iter()
        .map(|fault| return fault.name.clone())
        .collect();
    return Err(GuestScriptRefusal::plain(format!(
        "'{name}' names no fault this reading can plant; it plants {}",
        known.join(", ")
    )));
}

/// The reading step for an environment fault word,
/// absent when none is named.
pub fn doctor_report_step(fault_word: Option<&str>) -> Result<MigrationStep, GuestScriptRefusal> {
    let fault: Option<PlantedFault> = match fault_word {
        Some(name) => Some(the_fault_named(name)?),
        None => None,
    };
    let log: String = format!(
        "guest-step19-migration-doctor-report-{}.log",
        match &fault {
            Some(found) => found.name.as_str(),
            None => "no-fault",
        }
    );
    return Ok(MigrationStep {
        name: String::from("read-the-report-the-route-prints"),
        section: String::from("Read the report the route prints on this checkout"),
        commands: reading_commands(fault.as_ref()),
        markers: Some(reading_markers()),
        log: Some(log),
        timeout_milliseconds: Some(1_800_000),
    });
}
