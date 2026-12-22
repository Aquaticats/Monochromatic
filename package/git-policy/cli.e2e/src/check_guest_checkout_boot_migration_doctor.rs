//! What:
//!  The doctor-report reading after the migration and its planted faults.
//! Why:
//!  The reading runs the installed program inside the migrated checkout and
//!  judges the route's section through its claim commands.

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
use crate::check_guest_checkout_boot_migration_doctor_claims::{
    reading_commands,
    reading_markers,
};
use crate::check_guest_checkout_boot_migration_step::MigrationStep;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// The reading marker every claim line starts with.
pub const READING_MARKER: &str = "STEP19-MIGRATION-DOCTOR";

/// The wrapper folder the report is started through.
pub const THE_WRAPPER_FOLDER: &str = "/usr/local/libexec/the-migrations-report";

/// The wrapper path inside that folder.
pub const THE_WRAPPER_PATH: &str = "/usr/local/libexec/the-migrations-report/git";

/// One planted fault and the commands that put it in place and back.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantedFault {
    /// The word the driver environment names.
    pub name: String,
    /// The commands that plant the fault.
    pub plant: Vec<String>,
    /// The commands that restore the machine.
    pub put_back: Vec<String>,
}

fn release_rebuild() -> Vec<String> {
    return vec![
        format!("cd {CRATE_PACKAGE}"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        String::from(
            "CARGO_BUILD_JOBS=1 cargo build --release --locked --bins > /root/step19-fault-release-build.log 2>&1",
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
                format!(
                    "cp {CHECKOUT_RECORD} /root/step19-checkout-record-before-the-fault.json"
                ),
                format!("rm --force {CHECKOUT_RECORD}"),
                format!("test ! -e {CHECKOUT_RECORD}"),
            ],
            put_back: vec![
                format!(
                    "cp /root/step19-checkout-record-before-the-fault.json {CHECKOUT_RECORD}"
                ),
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
pub fn doctor_report_step(
    fault_word: Option<&str>,
) -> Result<MigrationStep, GuestScriptRefusal> {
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
