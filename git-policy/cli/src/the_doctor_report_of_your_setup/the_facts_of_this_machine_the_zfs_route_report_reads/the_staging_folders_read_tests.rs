//! What:
//!  The controls of the staging folders under the account's cache:
//!  one folder a removal derives,
//!  one that holds an entry,
//!  one whose name no removal derives,
//!  a cache that is not there,
//!  and a machine whose environment names no home.
//! Why:
//!  A staging folder another account could write,
//!  one holding content and one whose name nothing derived are three states a person must see,
//!  and a cache nobody can name must answer unknown rather than the pass an empty listing gets.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theStagingFacts({ places, account }).folders).toEqual([{ name, state, derived: true, empty: true }]);
//! ```

/// An open view of the cache with no stacked mount.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_mounts_and_staging_folder::healthy_mounts;
/// The places a fixture names.
use super::super::the_route_places::TheRoutePlaces;
/// The read a control judges.
use super::the_staging_facts;
/// What one look at a path answered.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_paths_and_modes::PathState;
/// One folder under the cache and the facts the check reads.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::staging_folder_checks::{
    StagedFolder,
    StagingFolderFacts,
};
/// One fixture folder of this call's own.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
/// The staging prefix every folder's name begins with.
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::{
    RECORD_SUFFIX,
    STAGING_FOLDER_PREFIX,
    TEMPORARY_SUFFIX,
};
/// The owner and mode bits a fixture's folders are given.
use std::os::unix::fs::PermissionsExt;
/// The owned and borrowed paths these controls use.
use std::path::{
    Path,
    PathBuf,
};

/// The account a control states,
/// which owns every folder the control makes.
const AN_ACCOUNT: u32 = 1000;

/// What:
///  A folder a removal derives answers its name,
///  its owner and mode,
///  its derivation and that it holds no entry,
///  and a folder holding an entry answers that it holds one.
/// Why:
///  The staging check reports each of the four facts beside the folder's name,
///  so a control must see them apart to know which sentence a state prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(folders[0]).toMatchObject({ derived: true, empty: true });
/// expect(folders[1]).toMatchObject({ derived: true, empty: false });
/// ```
#[test]
fn a_derived_folder_answers_its_mode_its_derivation_and_its_emptiness() {
    let root: PathBuf = fixture("staging-folders");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let cache: PathBuf = places.the_cache_or_why().expect("a fixture names a home");
    make_folder(cache.as_path(), 0o700);
    let empty: PathBuf = cache.join(format!("{STAGING_FOLDER_PREFIX}1837462836473829"));
    make_folder(empty.as_path(), 0o700);
    // The handler writes these beside a folder. Neither file is itself a staging folder.
    let component = empty
        .file_name()
        .expect("the staging name")
        .to_string_lossy();
    for suffix in [RECORD_SUFFIX, TEMPORARY_SUFFIX] {
        std::fs::write(cache.join(format!("{component}{suffix}")), b"{}")
            .expect("a regular record or the handler's staging file");
    }
    let holding: PathBuf = cache.join(format!("{STAGING_FOLDER_PREFIX}1837462836473830"));
    make_folder(holding.as_path(), 0o700);
    std::fs::write(holding.join("a-file"), b"x").expect("the entry");
    let facts: StagingFolderFacts = the_staging_facts(&places, AN_ACCOUNT, &healthy_mounts().rows);
    assert_eq!(
        facts.cache.state,
        PathState::Directory {
            owner: crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_grants::this_account(),
            mode: 0o700,
        }
    );
    let hidden = the_staging_facts(&places, AN_ACCOUNT, &[]);
    assert_eq!(hidden.folders.len(), facts.folders.len());
    for folder in hidden.folders {
        assert!(matches!(
            folder.state,
            PathState::Unreadable { why } if why.contains("no mount rows")
        ));
    }
    let actual_folders = [empty, holding];
    assert_eq!(facts.folders.len(), actual_folders.len());
    let derived: &StagedFolder = facts
        .folders
        .iter()
        .find(|folder| return folder.name.ends_with("1837462836473829"))
        .expect("the empty folder");
    assert!(derived.derived);
    assert!(derived.empty);
    let filled: &StagedFolder = facts
        .folders
        .iter()
        .find(|folder| return folder.name.ends_with("1837462836473830"))
        .expect("the folder holding an entry");
    assert!(filled.derived);
    assert!(!filled.empty);
}

/// What:
///  A name the staging prefix begins but no removal derives answers that its name is not derived.
/// Why:
///  Removing a name nothing derived would destroy a stranger's folder,
///  so the check reports the name and leaves it in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(folder).toMatchObject({ derived: false });
/// ```
#[test]
fn a_name_nothing_derived_answers_that_its_name_is_not_derived() {
    let root: PathBuf = fixture("staging-stranger");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let cache: PathBuf = places.the_cache_or_why().expect("a fixture names a home");
    make_folder(cache.as_path(), 0o700);
    let stranger: PathBuf = cache.join(format!("{STAGING_FOLDER_PREFIX}not-a-guid"));
    make_folder(stranger.as_path(), 0o700);
    let facts: StagingFolderFacts = the_staging_facts(&places, AN_ACCOUNT, &healthy_mounts().rows);
    assert_eq!(facts.folders.len(), 1);
    assert!(!facts.folders[0].derived);
}

/// What:
///  A record suffix by itself never hides another kind of entry.
/// Why:
///  The handler writes regular files with a canonical numeric dataset name.
///  A directory or a link in their place still needs inspection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = theStagingNames(cache);
/// ```
#[test]
fn a_directory_a_link_and_a_malformed_file_stay_visible_beside_the_records() {
    use std::os::unix::fs::{
        MetadataExt,
        symlink,
    };

    let root = fixture("staging-names-of-another-kind");
    let places = TheRoutePlaces::under(&root);
    let cache = places.the_cache_or_why().expect("the fixture names a home");
    make_folder(&cache, 0o700);
    let number = cache.metadata().expect("the fixture has an inode").ino();
    let stem = format!("{STAGING_FOLDER_PREFIX}{number}");
    let directory = format!("{stem}{TEMPORARY_SUFFIX}");
    let link = format!("{stem}{RECORD_SUFFIX}");
    let malformed = format!("{STAGING_FOLDER_PREFIX}absent-guid{RECORD_SUFFIX}");
    std::fs::write(cache.join(&malformed), b"{}").expect("an unrelated regular file");
    make_folder(&cache.join(&directory), 0o700);
    symlink(&malformed, cache.join(&link)).expect("a link to the file");
    let facts = the_staging_facts(&places, AN_ACCOUNT, &healthy_mounts().rows);
    for expected in [directory, link, malformed] {
        assert!(
            facts
                .folders
                .iter()
                .any(|folder| return folder.name == expected),
            "{expected} was not reported"
        );
    }
}

/// What:
///  A cache that is not there answers absent,
///  and a machine whose environment names no home answers unknown with the sentence.
/// Why:
///  A cache nobody set up holds no staging folder,
///  while a cache nobody can name proves nothing about one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theStagingFacts({ places, account }).cache.state).toEqual({ kind: 'absent' });
/// ```
#[test]
fn no_cache_is_absent_and_no_home_is_unknown() {
    let root: PathBuf = fixture("staging-no-cache");
    let absent: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let facts: StagingFolderFacts = the_staging_facts(&absent, AN_ACCOUNT, &healthy_mounts().rows);
    assert_eq!(facts.cache.state, PathState::Absent);
    let mut homeless: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    homeless.home = None;
    let homeless_facts: StagingFolderFacts =
        the_staging_facts(&homeless, AN_ACCOUNT, &healthy_mounts().rows);
    let PathState::Unreadable {
        why,
    } = &homeless_facts.cache.state
    else {
        panic!("no home is unknown: {:?}", homeless_facts.cache.state);
    };
    assert!(why.contains("names no home"), "{why}");
    assert_eq!(homeless_facts.account, AN_ACCOUNT);
}

/// One folder with the mode a staging folder is made with,
/// and its parents.
fn make_folder(
    folder: &Path,
    mode: u32,
) {
    std::fs::create_dir_all(folder).expect("a folder");
    std::fs::set_permissions(folder, std::fs::Permissions::from_mode(mode))
        .expect("a folder's mode");
}
