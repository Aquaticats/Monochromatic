//! What:
//!  The handler of the clone requests at the design's healthy state:
//!  its two installed halves,
//!  its configuration,
//!  the readiness and results folders,
//!  ZED and service wiring,
//!  this boot's readiness record,
//!  and the requests a receipt answered.
//! Why:
//!  The handler's checks read one of these facts each,
//!  so the whole set is built here at the build's own paths and modes,
//!  and a control changes the one owner,
//!  mode or flag it judges.
//!  Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const handler = { installation: healthyInstallation(), configuration: healthyConfiguration(), folders: healthyFolders(), wiring: healthyWiring() };
//! ```

use super::route_test_facts_datasets::DatasetBuilder;
use super::route_test_facts_names::{
    CLONE_DATASET,
    LIVE_BOOT,
};
use super::route_test_facts_paths::{
    path_facts,
    root_directory,
    root_file,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_configuration::HandlerConfigurationFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_folder_modes::FolderFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_installation::HandlerInstallationFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::{
    PathState,
    READINESS_DIRECTORY_MODE,
    RESULTS_DIRECTORY_MODE,
    ROOT_OWNER,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_readiness::{
    FoldersFacts,
    ReadinessFacts,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_unresolved_requests::RequestFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_zed_wiring::HandlerWiringFacts;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    CloneMountReceipt,
    DatasetGuid,
    MountIntent,
    MountOperation,
    ReadyState,
    ReceiptOutcome,
    RequestNonce,
};

/// The handler's two installed halves at the build's own paths.
pub(crate) fn healthy_installation() -> HandlerInstallationFacts {
    return HandlerInstallationFacts {
        executable: root_file(crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::ROOT_MODE_EXECUTABLE_PATH),
        zedlet: root_file(crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::ZEDLET_EVENT_PATH),
    };
}

/// The handler's configuration at the build's own path.
pub(crate) fn healthy_configuration() -> HandlerConfigurationFacts {
    return HandlerConfigurationFacts {
        file: path_facts(
            crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::CONFIGURATION_PATH,
            PathState::File {
                owner: ROOT_OWNER,
                mode: 0o644,
            },
        ),
        parse_error: None,
    };
}

/// The readiness and results folders at the design's modes.
pub(crate) fn healthy_folders() -> FolderFacts {
    return FolderFacts {
        readiness: root_directory(
            crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::READINESS_DIRECTORY,
            READINESS_DIRECTORY_MODE,
        ),
        results: root_directory(
            crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::RESULTS_DIRECTORY,
            RESULTS_DIRECTORY_MODE,
        ),
    };
}

/// ZED installed and enabled,
/// with its own other zedlet beside the route's.
pub(crate) fn healthy_wiring() -> HandlerWiringFacts {
    return HandlerWiringFacts {
        zed_unit: root_file("/usr/lib/systemd/system/zfs-zed.service"),
        zed_enabled: true,
        other_zedlets: vec![String::from("history_event-zfs-list-cacher.sh")],
    };
}

/// This boot's readiness record with every prerequisite ready.
pub(crate) fn healthy_readiness() -> ReadinessFacts {
    return ReadinessFacts::Read {
        boot: String::from(LIVE_BOOT),
        pool: ReadyState::Ready,
        checkout: ReadyState::Ready,
        folders: FoldersFacts::Read {
            state: ReadyState::Ready,
            detail: String::new(),
        },
        sweep: String::from("finished"),
    };
}

/// One clone's request answered by a receipt of this boot.
pub(crate) fn healthy_request() -> RequestFacts {
    let dataset: DatasetGuid =
        DatasetGuid::parse(&DatasetBuilder::clone().build().guid.to_string())
            .expect("the healthy fixture clone has a canonical GUID");
    let nonce: RequestNonce = RequestNonce::parse("0123456789abcdef0123456789abcdef")
        .expect("the healthy request has a complete nonce");
    let operation: MountOperation = MountOperation::Unmount;
    return RequestFacts {
        clone: String::from(CLONE_DATASET),
        dataset,
        intent: Some(MountIntent {
            operation,
            nonce: nonce.clone(),
        }),
        receipt: Some(CloneMountReceipt {
            dataset,
            operation,
            nonce,
            outcome: ReceiptOutcome::Done,
            mount: None,
            failed_step: None,
            errno: None,
            boot: String::from(LIVE_BOOT),
            time: String::from("2026-12-13T00:08:43.486Z"),
            said: None,
        }),
    };
}
