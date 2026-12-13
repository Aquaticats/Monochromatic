//! What:
//!  Controls for the staged state's settlement:
//!  the four answers,
//!  names that cannot be inspected,
//!  the words a report prints,
//!  and the mapping from step 9's cleanup outcome.
//! Why:
//!  A kept folder is the state the command refuses on and the cancelling removal reports,
//!  and a folder that holds a mount is never removed
//!  (`doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md`,
//!  its "The act" section).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(ofTheCleanup({ kind: 'kept', step: 'mount', said: 'x' }).isRetained()).toBe(true);
//! ```

use super::{
    CLAIM_FOLDER,
    DatasetGuid,
    LiveTheStagedFolder,
    StagedSettlement,
    TheStagedFolder,
    staging_record_name,
    of_the_cleanup,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_cleanup::CleanupOutcome;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

#[test]
fn only_a_kept_folder_is_retained() {
    assert!(!StagedSettlement::NoStagedFolder.is_retained());
    assert!(
        !StagedSettlement::Removed {
            record: true,
            claim: true
        }
        .is_retained()
    );
    assert!(!StagedSettlement::ReleasedNoFolder.is_retained());
    assert!(
        StagedSettlement::Retained {
            step: String::from("mount"),
            said: String::from("a mount covers the folder")
        }
        .is_retained()
    );
}

#[test]
fn the_cleanups_removal_maps_to_the_settlement_that_names_what_left() {
    match of_the_cleanup(CleanupOutcome::Removed {
        record: true,
        claim: false,
    }) {
        StagedSettlement::Removed {
            record,
            claim,
        } => {
            assert!(record, "the record left with the folder");
            assert!(!claim, "the claim was not there");
        }
        other => panic!("a removal maps to a removal, not {other:?}"),
    }
    assert_eq!(
        of_the_cleanup(CleanupOutcome::ReleasedNoFolder),
        StagedSettlement::ReleasedNoFolder
    );
}

#[test]
fn a_kept_folder_names_the_step_that_kept_it() {
    let settled: StagedSettlement = of_the_cleanup(CleanupOutcome::Kept {
        step: String::from("mount"),
        said: String::from("a row of this process's mount table names the folder"),
    });
    let retained: bool = settled.is_retained();
    match &settled {
        StagedSettlement::Retained {
            step,
            said,
        } => {
            assert_eq!(step, "mount");
            assert!(said.contains("mount table"), "{said}");
        }
        other => panic!("a kept folder maps to a kept settlement, not {other:?}"),
    }
    assert!(retained);
}

fn test_clone() -> DatasetGuid {
    return DatasetGuid::parse("7828944690444299989").expect("a ZFS dataset identifier");
}

#[test]
fn a_claim_directory_link_keeps_the_staging_files_and_names_the_folder() {
    let home = fixture("staging-with-a-linked-claims-folder");
    let common = fixture("staging-with-a-linked-repository");
    let cache = home.join(".cache");
    std::fs::create_dir(&cache).expect("the account cache");
    let record = cache.join(staging_record_name(test_clone()));
    let contents = b"leave the staging record alone";
    std::fs::write(&record, contents).expect("the account record");
    let claims = common.join(CLAIM_FOLDER);
    std::fs::create_dir_all(claims.parent().expect("the claims have a parent"))
        .expect("make the claim parent");
    let target = fixture("an-unrelated-claims-directory");
    std::os::unix::fs::symlink(&target, &claims).expect("a link to another folder");
    let staged = LiveTheStagedFolder {
        home: &home,
        common_dir: &common,
    };
    match staged.settle(test_clone()) {
        StagedSettlement::Retained {
            step,
            said,
        } => {
            assert_eq!(step, "claim-folder", "{said}");
            assert!(said.contains(claims.to_string_lossy().as_ref()), "{said}");
        }
        answer => panic!("the folder named by a link is no proof: {answer:?}"),
    }
    assert!(claims.is_symlink());
    assert_eq!(std::fs::read(record).expect("the record stays"), contents);
    assert!(
        std::fs::read_dir(target)
            .expect("check the target")
            .next()
            .is_none()
    );
}

#[test]
fn only_missing_names_mean_there_is_no_staged_state() {
    let home = fixture("a-cache-that-is-a-file");
    let common = fixture("no-staging-claim");
    let staged = LiveTheStagedFolder {
        home: &home,
        common_dir: &common,
    };
    assert_eq!(
        staged.settle(test_clone()),
        StagedSettlement::NoStagedFolder
    );
    let cache = home.join(".cache");
    let contents = b"leave the account's file alone";
    std::fs::write(&cache, contents).expect("install the file in the way");
    match staged.settle(test_clone()) {
        StagedSettlement::Retained {
            step,
            said,
        } => {
            assert_eq!(step, "staging-lookup");
            assert!(said.contains(cache.to_string_lossy().as_ref()), "{said}");
            assert!(said.contains("could not check"), "{said}");
        }
        answer => panic!("the record could not be checked: {answer:?}"),
    }
    assert_eq!(std::fs::read(&cache).expect("the file stays"), contents);
}

#[test]
fn a_claim_lookup_error_keeps_the_account_record_too() {
    let home = fixture("an-account-staging-record");
    let common = fixture("an-unreadable-claim-directory");
    let staged = LiveTheStagedFolder {
        home: &home,
        common_dir: &common,
    };
    let claims = common.join(CLAIM_FOLDER);
    std::fs::create_dir_all(claims.parent().expect("the claims have a parent"))
        .expect("make the parent");
    std::os::unix::fs::symlink(&claims, &claims).expect("a claim lookup loop");
    for account_record in [false, true] {
        let cache = home.join(".cache");
        let record = cache.join(staging_record_name(test_clone()));
        if account_record {
            std::fs::create_dir(&cache).expect("the account cache");
            std::fs::write(&record, b"preserve").expect("the account record");
        }
        match staged.settle(test_clone()) {
            StagedSettlement::Retained {
                step,
                said,
            } => {
                assert_eq!(step, "staging-lookup");
                assert!(said.contains(claims.to_string_lossy().as_ref()), "{said}");
            }
            answer => panic!("a claim may still be present: {answer:?}"),
        }
        assert!(claims.is_symlink());
        if account_record {
            assert_eq!(
                std::fs::read(&record).expect("the record stays"),
                b"preserve"
            );
        } else {
            assert!(!cache.exists(), "a lookup must not create an account cache");
        }
    }
}
