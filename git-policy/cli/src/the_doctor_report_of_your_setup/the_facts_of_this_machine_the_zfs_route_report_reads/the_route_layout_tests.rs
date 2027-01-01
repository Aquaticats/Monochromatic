//! What:
//!  The controls of the route's own layout:
//!  a file that names the checkout's path and the two datasets,
//!  a file another account could write,
//!  and a text that is not one JSONC document.
//! Why:
//!  Every other machine fact is named through these three,
//!  and a file the route refuses must stop the gather with the file's own
//!  sentence rather than a report about names nobody read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theRoutesLayout(places, noTable)).toMatchObject({ checkout, checkoutDataset, parentDataset });
//! expect(theRoutesLayout(places, noTable)).toThrow('the route\'s own layout could not be named');
//! ```

/// The places a fixture names.
use super::super::the_route_places::TheRoutePlaces;
/// The read a control judges.
use super::the_routes_layout;
/// A mount table whose text a control writes,
/// which is the reader the read takes in place of this machine's own.
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_table::ScriptedMountTable;
/// One fixture folder of this call's own.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
/// The three names a layout holds.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::SweepConfiguration;
/// The owner and mode bits a fixture's file is given.
use std::os::unix::fs::PermissionsExt;
/// The owned and borrowed paths these controls use.
use std::path::{
    Path,
    PathBuf,
};

/// The checkout dataset a control's file names.
const CHECKOUT_DATASET: &str = "zpcachyos/ROOT/cos/home/monochromatic-git-checkout";

/// The container a control's file names.
const CONTAINER_DATASET: &str = "zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets";

/// What:
///  An empty mount table,
///  which every control of this file hands the read and none of them reaches.
/// Why:
///  The read asks its table only where the configuration leaves a fact out,
///  and every file these controls write names all three of the layout's facts,
///  so the table is a value the read holds and never a row of this machine's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noTable = ScriptedMountTable.holding([]);
/// ```
fn no_mount_table() -> ScriptedMountTable {
    return ScriptedMountTable::holding(&[]);
}

/// What:
///  A file naming all three answers the three names it holds,
///  and the checkout's path is the one the file spells.
/// Why:
///  The mount table,
///  the walks and the delegation are all named through this answer,
///  so a control must see the file's own text and not a default.
///  The table it hands holds no row,
///  which proves the file's own entries answer these three without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRoutesLayout(places, noTable)).toMatchObject({ checkout, checkoutDataset: CHECKOUT_DATASET, parentDataset: CONTAINER_DATASET });
/// ```
#[test]
fn a_file_naming_three_answers_the_three_it_holds() {
    let root: PathBuf = fixture("layout-names-three");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let checkout: PathBuf = root.join("checkout");
    write_configuration(places.configuration.as_path(), checkout.as_path());
    let layout: SweepConfiguration =
        the_routes_layout(&places, &no_mount_table()).expect("a file naming all three");
    assert_eq!(layout.checkout, checkout);
    assert_eq!(layout.checkout_dataset, CHECKOUT_DATASET);
    assert_eq!(layout.parent_dataset, CONTAINER_DATASET);
}

/// What:
///  A file another account could write stops the gather,
///  with the file's path in the sentence.
/// Why:
///  A configuration another account can rewrite names the datasets root acts on,
///  so the route refuses it and the report names the file to repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRoutesLayout(places, noTable)).toThrow(places.configuration);
/// ```
#[test]
fn a_file_another_account_could_write_is_refused_with_its_path() {
    let root: PathBuf = fixture("layout-writable");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    let checkout: PathBuf = root.join("checkout");
    write_configuration(places.configuration.as_path(), checkout.as_path());
    std::fs::set_permissions(
        places.configuration.as_path(),
        std::fs::Permissions::from_mode(0o666),
    )
    .expect("the file's mode");
    let why: String =
        the_routes_layout(&places, &no_mount_table()).expect_err("a writable file is refused");
    assert!(
        why.contains(places.configuration.display().to_string().as_str()),
        "{why}"
    );
    assert!(why.contains("could not be named"), "{why}");
}

/// What:
///  A text that is not one JSONC document stops the gather,
///  with the file's path in the sentence.
/// Why:
///  A report about a layout read from a file nobody could parse would name datasets the file never spelled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(theRoutesLayout(places, noTable)).toThrow('not one JSONC document');
/// ```
#[test]
fn a_text_that_is_not_jsonc_is_refused_with_its_path() {
    let root: PathBuf = fixture("layout-not-jsonc");
    let places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    write_configuration_text(places.configuration.as_path(), "{ this is not a document");
    let why: String =
        the_routes_layout(&places, &no_mount_table()).expect_err("a broken document is refused");
    assert!(
        why.contains(places.configuration.display().to_string().as_str()),
        "{why}"
    );
}

/// One configuration naming the three facts of one fixture.
fn write_configuration(
    path: &Path,
    checkout: &Path,
) {
    let document: String = format!(
        "{{\n  \"cloneMounts\": {{\n    \"checkout\": \"{}\",\n    \"parent\": \"{CONTAINER_DATASET}\",\n    \"checkoutDataset\": \"{CHECKOUT_DATASET}\"\n  }}\n}}\n",
        checkout.display()
    );
    write_configuration_text(path, document.as_str());
}

/// One configuration file with the text the control chose.
fn write_configuration_text(
    path: &Path,
    text: &str,
) {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).expect("the configuration's folder");
    }
    std::fs::write(path, text.as_bytes()).expect("the configuration");
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644))
        .expect("the configuration's mode");
}

/// A readable file the caller owns must not guide the report about a different account's installation.
#[test]
fn the_caller_cannot_substitute_a_configuration_for_the_installed_one() {
    let root: PathBuf = fixture("layout-caller-substitution");
    let mut places: TheRoutePlaces = TheRoutePlaces::under(root.as_path());
    write_configuration(
        places.configuration.as_path(),
        root.join("checkout").as_path(),
    );
    places.route_file_owner = places.route_file_owner.wrapping_add(1);
    let why: String = the_routes_layout(&places, &no_mount_table())
        .expect_err("the caller cannot choose the handler's settings");
    assert!(
        why.contains(&format!("user {}", places.route_file_owner)),
        "{why}"
    );
}
