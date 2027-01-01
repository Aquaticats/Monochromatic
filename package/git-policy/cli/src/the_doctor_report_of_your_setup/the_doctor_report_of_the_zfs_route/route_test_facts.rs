//! What:
//!  The facts a control builds for the ZFS route's `doctor` checks:
//!  one healthy dataset of each role,
//!  one mount table with the checkout on it,
//!  one store listing and one delegation that hold the decided shape,
//!  and the one fact set every control starts from (`healthy_route_facts`).
//!  Each part of those facts is a sibling file of its own,
//!  and this file re-exports them,
//!  so a control keeps one path for all of them.
//! Why:
//!  Every check takes its facts as a value,
//!  so one builder of a healthy route lets each control change exactly the
//!  field it judges and read the one answer that moved.
//!  The values are the design's own:
//!  the checkout dataset mounted at the checkout path,
//!  the clone container beside it with `mountpoint=legacy`,
//!  `canmount=off`,
//!  `setuid=off` and `devices=off`,
//!  and a clone below it
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Dataset and path layout").
//!  Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = healthyRouteFacts(); facts.datasets[1].reading.value.mountpoint = { kind: 'text', text: '/' };
//! const report = route_checks(facts).find((entry) => entry.check === 'container-dataset');
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::mount_checks::MountCheckFacts;
use super::route_checks_facts::RouteFacts;
use super::staging_folder_checks::{
    StagingBind,
    StagingFolderFacts,
    staging_binds,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::PathState;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_boot_and_sanoid::healthy_boot_protection;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_boot_and_sanoid::healthy_boot_setup;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_boot_and_sanoid::healthy_cancel_command;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_boot_and_sanoid::healthy_checkout_record;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_boot_and_sanoid::healthy_sanoid;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_clone::healthy_clone;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_datasets::healthy_datasets;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_delegation::healthy_delegation;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_handler::healthy_configuration;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_handler::healthy_folders;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_handler::healthy_installation;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_handler::healthy_readiness;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_handler::healthy_request;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_handler::healthy_wiring;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_mounts_and_staging_folder::healthy_mounts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_mounts_and_staging_folder::healthy_staging_claims;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::ACCOUNT;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::LIVE_BOOT;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::POOL;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_paths::path_facts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_store_and_identities::healthy_parent_identity;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_store_and_identities::healthy_store;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_machine_prerequisites::{
    AbiFacts,
    DeviceFacts,
    DeviceState,
    PoolFacts,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
use std::path::PathBuf;

/// The healthy route's whole fact set,
/// which every control starts from.
pub(crate) fn healthy_route_facts() -> RouteFacts {
    let mounts: MountCheckFacts = healthy_mounts();
    let staging_binds_value: Vec<StagingBind> =
        staging_binds(&mounts.rows, mounts.checkout_path.as_path());
    let cache: String = String::from(control_home("user", ".cache"));
    return RouteFacts {
        device: DeviceFacts {
            path: PathBuf::from(monochromatic_zfs_request_to_openzfs_kernel_device::DEVICE_PATH),
            state: DeviceState::Opens,
        },
        abi: AbiFacts::Compatible {
            module: Some(String::from("2.4.4-1")),
            details: vec![String::from("base type information 1234 bytes")],
        },
        pool: PoolFacts {
            pool: String::from(POOL),
            reading: Reading::Read(9),
        },
        datasets: healthy_datasets(),
        mounts,
        parent_identity: healthy_parent_identity(),
        slots: Vec::new(),
        store: healthy_store(),
        delegation: healthy_delegation(),
        installation: healthy_installation(),
        configuration: healthy_configuration(),
        folders: healthy_folders(),
        wiring: healthy_wiring(),
        readiness: healthy_readiness(),
        live_boot: String::from(LIVE_BOOT),
        requests: vec![healthy_request()],
        staging: StagingFolderFacts {
            cache: path_facts(
                cache.as_str(),
                PathState::Directory {
                    owner: ACCOUNT,
                    mode: 0o700,
                },
            ),
            account: ACCOUNT,
            folders: Vec::new(),
        },
        staging_binds: staging_binds_value,
        staging_claims: healthy_staging_claims(),
        clones: vec![healthy_clone()],
        boot_protection: healthy_boot_protection(),
        boot_setup: healthy_boot_setup(),
        checkout_record: healthy_checkout_record(),
        cancel_command: healthy_cancel_command(),
        backup: None,
        sanoid: healthy_sanoid(),
        settling: crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::settling_clone_checks::SettlingClonesFacts::default(),
        origin_snapshot_mounts: Vec::new(),
    };
}
