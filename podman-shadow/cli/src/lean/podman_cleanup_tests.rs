//! The tests of the Podman cleanup:
//! an unused unnamed old image is removed,
//! and one a container uses (in any state),
//! one a current source names,
//! one within the grace period,
//! and the newest of its repository stay.
//! A multi-tag image is asked for by its tags,
//! an image that went with another one in the same run counts as gone,
//! an image a container holds is kept rather than reported as a failure,
//! and the container list asks for external (Buildah working) containers.

use std::{
    cell::RefCell,
    collections::{
        HashMap,
        HashSet,
    },
    os::unix::fs::PermissionsExt,
    time::Duration,
};

use crate::lean::container_references::{
    collect_references,
    words_of,
};
use crate::lean::podman_cleanup::{
    Container,
    ContainerNow,
    Image,
    ImageJudgement,
    PodmanApi,
    PodmanOutcome,
    Volume,
    builds_running,
    clean_podman,
    judge_images,
    judge_volumes,
    process_ended,
};
use crate::lean::podman_real::{
    CONTAINER_LIST_ARGUMENTS,
    RealPodman,
    parse_containers,
    parse_images,
    parse_volumes,
};
use crate::lean::test_support::scratch;
use crate::lean::test_support::{
    DAY,
    NOW,
};
use monochromatic_old_leftover_removal::deadline::Deadline;
use monochromatic_old_leftover_removal::free_room::RoomBudget;

/// The grace period of these tests.
const GRACE: i64 = 7 * DAY;

/// What:
/// `fn spare_time() -> Deadline` is a deadline no fixture of these tests comes near.
/// Why:
/// Every call of the cleanup takes the run's deadline,
/// and the cases that are not about it want one the loop never meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spareTime = (): Deadline => deadlineAfter(60_000);
/// ```
pub(super) fn spare_time() -> Deadline {
    return Deadline::after(Duration::from_secs(60));
}

/// A Podman that holds fixtures and records what it was asked to remove.
pub(super) struct Fake {
    /// The image rows.
    pub(super) images: Vec<Image>,
    /// The container rows.
    pub(super) containers: Vec<Container>,
    /// Whether a build of this account is running now,
    /// or why that cannot be told.
    pub(super) builds: Result<bool, String>,
    /// The dangling volumes.
    pub(super) volumes: Vec<Volume>,
    /// The refusal Podman gives for a removal whose first reference is this key.
    pub(super) refusals: HashMap<String, String>,
    /// What each reference names when it is asked again,
    /// over the rows the listing holds,
    /// which is how a build moves a tag between the listing and the removal.
    pub(super) moved: HashMap<String, Option<String>>,
    /// The references each image removal was given.
    pub(super) removal_calls: RefCell<Vec<Vec<String>>>,
    /// The references the second question was asked about,
    /// in order.
    pub(super) inspect_calls: RefCell<Vec<String>>,
    /// Volume names asked for.
    pub(super) removed_volumes: RefCell<Vec<String>>,
    /// Container ids asked for.
    pub(super) removed_containers: RefCell<Vec<String>>,
    /// Ids of stopped containers asked to be removed.
    pub(super) removed_stopped: RefCell<Vec<String>>,
    /// What is said about a container asked about again,
    /// where that differs from the listing.
    pub(super) now_of: HashMap<String, Result<ContainerNow, String>>,
    /// Refusals Podman gives when removing a container of this id.
    pub(super) container_refusals: HashMap<String, String>,
    /// The image id that goes when the reference of this key is removed,
    /// as an untagged parent goes with its child.
    pub(super) takes_with: HashMap<String, String>,
    /// The image ids that no longer exist.
    pub(super) gone: RefCell<HashSet<String>>,
    /// The answers to whether an image of this id exists,
    /// given in order before the fixture's own answer.
    pub(super) existence: RefCell<HashMap<String, Vec<Result<bool, String>>>>,
    /// Names an image of this id was given after the listing.
    pub(super) given_names: HashMap<String, Vec<String>>,
    /// The size and the free bytes of the drive Podman stores on,
    /// or none when that cannot be read.
    pub(super) room: Option<(u64, u64)>,
    /// A build starts once this many images were asked to be removed.
    pub(super) build_starts_after: Option<usize>,
}

impl Fake {
    /// A Podman with these image rows and no container.
    pub(super) fn with_images(images: Vec<Image>) -> Fake {
        return Fake {
            images,
            containers: Vec::new(),
            builds: Ok(false),
            volumes: Vec::new(),
            refusals: HashMap::new(),
            moved: HashMap::new(),
            removal_calls: RefCell::new(Vec::new()),
            inspect_calls: RefCell::new(Vec::new()),
            removed_volumes: RefCell::new(Vec::new()),
            removed_containers: RefCell::new(Vec::new()),
            removed_stopped: RefCell::new(Vec::new()),
            now_of: HashMap::new(),
            container_refusals: HashMap::new(),
            takes_with: HashMap::new(),
            gone: RefCell::new(HashSet::new()),
            existence: RefCell::new(HashMap::new()),
            given_names: HashMap::new(),
            room: None,
            build_starts_after: None,
        };
    }
}

impl PodmanApi for Fake {
    fn all_volumes(&self) -> Result<Vec<Volume>, String> {
        return Ok(Vec::new());
    }
    fn volume_users(
        &self,
        _name: &str,
    ) -> Result<Vec<Container>, String> {
        return Ok(Vec::new());
    }
    fn images(&self) -> Result<Vec<Image>, String> {
        return Ok(self.images.clone());
    }
    fn containers(&self) -> Result<Vec<Container>, String> {
        return Ok(self.containers.clone());
    }
    fn builds_running(
        &self,
        _deadline: &Deadline,
    ) -> Result<bool, String> {
        if let Some(after) = self.build_starts_after
            && self.removal_calls.borrow().len() >= after
        {
            return Ok(true);
        }
        return self.builds.clone();
    }
    fn dangling_volumes(&self) -> Result<Vec<Volume>, String> {
        return Ok(self.volumes.clone());
    }
    fn image_id_of(
        &self,
        reference: &str,
    ) -> Result<Option<String>, String> {
        self.inspect_calls.borrow_mut().push(reference.to_string());
        // What: the id of the first row whose `repository:tag` is this reference, which is what Podman answers for a tag.
        // Why: the fixture's rows are the only images it has, so a reference of another name names none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = this.images.find((one) => `${one.repository}:${one.tag}` === reference);
        // ```
        if self.gone.borrow().contains(reference) {
            return Ok(None);
        }
        if let Some(moved) = self.moved.get(reference) {
            return Ok(moved.clone());
        }
        for row in &self.images {
            if format!("{}:{}", row.repository, row.tag) == reference {
                return Ok(Some(row.id.clone()));
            }
        }
        for row in &self.images {
            if row.id == reference {
                return Ok(Some(row.id.clone()));
            }
        }
        return Ok(None);
    }
    fn image_exists(
        &self,
        reference: &str,
    ) -> Result<bool, String> {
        if let Some(answers) = self.existence.borrow_mut().get_mut(reference)
            && !answers.is_empty()
        {
            return answers.remove(0);
        }
        return Ok(!self.gone.borrow().contains(reference));
    }
    fn names_of(
        &self,
        id: &str,
    ) -> Result<Vec<String>, String> {
        return Ok(self.given_names.get(id).cloned().unwrap_or_default());
    }
    fn storage_room(&self) -> Option<RoomBudget> {
        let (total, free) = self.room?;
        return Some(RoomBudget::start(
            total,
            Box::new(move || return Some(free)),
        ));
    }
    fn remove_image(
        &self,
        references: &[String],
    ) -> Result<(), String> {
        self.removal_calls.borrow_mut().push(references.to_vec());
        for reference in references {
            if let Some(parent) = self.takes_with.get(reference) {
                self.gone.borrow_mut().insert(parent.clone());
            }
        }
        return match references.first() {
            Some(first) => match self.refusals.get(first) {
                Some(refusal) => Err(refusal.clone()),
                None => Ok(()),
            },
            None => Ok(()),
        };
    }
    fn remove_volume(
        &self,
        name: &str,
    ) -> Result<(), String> {
        self.removed_volumes.borrow_mut().push(name.to_string());
        return Ok(());
    }
    fn container_now(
        &self,
        id: &str,
    ) -> Result<ContainerNow, String> {
        if let Some(answer) = self.now_of.get(id) {
            return answer.clone();
        }
        for row in &self.containers {
            if row.id == id {
                return Ok(ContainerNow {
                    state: row.state.clone(),
                    started: row.started,
                    finished: row.finished,
                });
            }
        }
        return Err(String::from("no such container"));
    }
    fn container_size(
        &self,
        _id: &str,
    ) -> Result<u64, String> {
        return Ok(3 << 30);
    }
    fn remove_stopped_container(
        &self,
        id: &str,
    ) -> Result<(), String> {
        self.removed_stopped.borrow_mut().push(id.to_string());
        return match self.container_refusals.get(id) {
            Some(refusal) => Err(refusal.clone()),
            None => Ok(()),
        };
    }
    fn remove_container(
        &self,
        id: &str,
    ) -> Result<(), String> {
        self.removed_containers.borrow_mut().push(id.to_string());
        return match self.container_refusals.get(id) {
            Some(refusal) => Err(refusal.clone()),
            None => Ok(()),
        };
    }
}

/// An image row.
pub(super) fn image(
    id: &str,
    repository: &str,
    tag: &str,
    idle: i64,
) -> Image {
    return Image {
        id: id.to_string(),
        repository: repository.to_string(),
        tag: tag.to_string(),
        created: NOW - idle,
        parent: String::new(),
        size: 0,
    };
}

/// The words of a piece of source text.
pub(super) fn references(text: &str) -> HashSet<String> {
    let mut words: HashSet<String> = HashSet::new();
    words_of(text, &mut words);
    return words;
}

#[test]
fn an_unused_unnamed_old_image_is_removed_and_the_newest_of_its_repository_stays() {
    let images: Vec<Image> = vec![
        image("aaa111", "localhost/gate", "s1", 30 * DAY),
        image("bbb222", "localhost/gate", "s2", 20 * DAY),
        image("ccc333", "localhost/gate", "s3", 10 * DAY),
    ];
    let ImageJudgement {
        remove,
        keep,
        ..
    } = judge_images(
        &images,
        &[],
        &references("localhost/gate:${tag}"),
        GRACE,
        NOW,
    );
    assert_eq!(remove, vec![String::from("aaa111"), String::from("bbb222")]);
    assert!(
        keep.iter()
            .any(|(id, _, why)| { return id == "ccc333" && why.contains("newest") })
    );
}

#[test]
fn an_image_a_container_uses_in_any_state_is_kept() {
    let images: Vec<Image> = vec![
        image("aaa111", "localhost/gate", "s1", 30 * DAY),
        image("zzz999", "localhost/gate", "s9", 1 * DAY),
    ];
    let ImageJudgement {
        remove,
        keep,
        ..
    } = judge_images(
        &images,
        &[String::from("aaa111ffff")],
        &HashSet::new(),
        GRACE,
        NOW,
    );
    assert!(remove.is_empty(), "{remove:?}");
    assert!(
        keep.iter()
            .any(|(id, _, why)| { return id == "aaa111" && why.contains("container") })
    );
}

#[test]
fn a_tag_the_sources_spell_out_keeps_the_image_and_a_templated_one_does_not() {
    let images: Vec<Image> = vec![
        image("aaa111", "localhost/ide", "latest", 60 * DAY),
        image("bbb222", "localhost/ide", "dev", 50 * DAY),
        image("ccc333", "localhost/ide", "newer", 40 * DAY),
    ];
    let named: HashSet<String> =
        references("run: podman build -t localhost/ide:dev .\nbare: localhost/ide\n");
    let ImageJudgement {
        remove,
        keep,
        ..
    } = judge_images(&images, &[], &named, GRACE, NOW);
    assert!(
        remove.is_empty(),
        "latest by the bare repository, dev by name, newer as the newest: {remove:?} {keep:?}"
    );
    let ImageJudgement {
        remove: remove_templated,
        ..
    } = judge_images(
        &images,
        &[],
        &references("localhost/ide:${tag}"),
        GRACE,
        NOW,
    );
    assert_eq!(
        remove_templated,
        vec![String::from("aaa111"), String::from("bbb222")]
    );
}

#[test]
fn a_named_image_within_the_grace_period_and_an_untagged_unused_old_one() {
    let images: Vec<Image> = vec![
        image("aaa111", "localhost/gate", "s1", 2 * DAY),
        image("bbb222", "<none>", "<none>", 30 * DAY),
        image("ccc333", "localhost/gate", "s9", DAY),
    ];
    let ImageJudgement {
        remove,
        keep,
        ..
    } = judge_images(&images, &[], &HashSet::new(), GRACE, NOW);
    assert_eq!(remove, vec![String::from("bbb222")]);
    assert!(
        keep.iter()
            .any(|(id, _, why)| { return id == "aaa111" && why.contains("grace") })
    );
}

/// What:
/// `fn a_volume_line_names_the_creation_time_and_says_that_creation_is_what_was_read()` runs a cleanup over one old dangling volume
/// and reads the line it printed.
/// Why:
/// A volume's age is its creation and never its last use,
/// so a data volume an occasional container uses looks dangling between runs,
/// and the line must say which of the two was read
/// (Medium 4 of the alpha.20 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a volume line names the creation time', () => { ... });
/// ```
#[test]
fn a_volume_line_names_the_creation_time_and_says_that_creation_is_what_was_read() {
    let mut fake: Fake = Fake::with_images(Vec::new());
    let created: i64 = NOW - 90 * DAY;
    fake.volumes = vec![Volume {
        name: String::from("0123abcd0123abcd"),
        created,
    }];
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut log,
    );
    assert_eq!(outcome.volumes, vec![String::from("0123abcd0123abcd")]);
    let line: &String = log
        .iter()
        .find(|one| {
            return one.contains("volume 0123abcd0123abcd");
        })
        .expect("a line about the volume");
    // The creation time as a person reads it, which is the moment the judgement was made on.
    let when: String =
        monochromatic_old_leftover_removal::time_stamps::format_iso_millis(created * 1_000);
    assert!(line.contains(&when), "{line}");
    assert!(line.contains("never when anything last used it"), "{line}");
}

#[test]
fn a_tag_a_build_moved_before_the_removal_is_kept_and_the_line_says_why() {
    // What: the listing holds `localhost/gate:s1` naming `aaa111`, and the tag names `bbb222` when the removal asks again,
    // which is what a build moving a tag between the two calls looks like.
    // Why: `podman rmi localhost/gate:s1` would remove whatever that tag names at the moment it runs, and the fresh image is not
    // the one judged (Low 9 of the alpha.20 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fake.images = [image('aaa111', 'localhost/gate', 's1', 30 * DAY)];
    // fake.moved = new Map([['localhost/gate:s1', 'bbb222']]);
    // ```
    let mut fake: Fake = Fake::with_images(vec![
        image("aaa111", "localhost/gate", "s1", 30 * DAY),
        image("ccc333", "localhost/gate", "s0", DAY),
    ]);
    fake.moved = HashMap::from([(
        String::from("localhost/gate:s1"),
        Some(String::from("bbb222")),
    )]);
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut log,
    );
    assert!(outcome.images.is_empty(), "{outcome:?}");
    assert!(
        fake.removal_calls.borrow().is_empty(),
        "nothing was asked to be removed: {:?}",
        fake.removal_calls.borrow()
    );
    assert!(
        outcome.kept_images.iter().any(|(id, _, why)| {
            return id == "aaa111" && why.contains("bbb222");
        }),
        "{outcome:?}"
    );
    assert!(
        log.iter().any(|line| {
            return line.starts_with(
                "keeping image aaa111: the reference localhost/gate:s1 now names the image bbb222",
            );
        }),
        "{log:?}"
    );
    // The control: the same image with its tag where the listing left it is removed, so the guard above is what stopped the
    // other one.
    let unchanged: Fake = Fake::with_images(vec![
        image("aaa111", "localhost/gate", "s1", 30 * DAY),
        image("ccc333", "localhost/gate", "s0", DAY),
    ]);
    let mut second_log: Vec<String> = Vec::new();
    let removed: PodmanOutcome = clean_podman(
        &unchanged,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut second_log,
    );
    assert_eq!(removed.images, vec![String::from("aaa111")], "{removed:?}");
    assert_eq!(
        unchanged.removal_calls.borrow().len(),
        1,
        "{:?}",
        unchanged.removal_calls.borrow()
    );
}

#[test]
fn a_dry_run_asks_the_tag_again_and_says_would_keep_where_it_would_not_remove() {
    // What: the listing holds `localhost/gate:s1` naming `aaa111`, and the tag names `bbb222` when the question is asked again.
    // Why: the dry run printed "would remove" without asking, and a real pass printed "removing" before it kept
    // (Low 7 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```
    // fake.moved = new Map([['localhost/gate:s1', 'bbb222']]); const dry = cleanPodman(fake, new Set(), GRACE, NOW, true, log);
    // ```
    let mut fake: Fake = Fake::with_images(vec![
        image("aaa111", "localhost/gate", "s1", 30 * DAY),
        image("ccc333", "localhost/gate", "s0", DAY),
    ]);
    fake.moved = HashMap::from([(
        String::from("localhost/gate:s1"),
        Some(String::from("bbb222")),
    )]);
    let mut log: Vec<String> = Vec::new();
    let dry: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        true,
        &spare_time(),
        &mut log,
    );
    assert!(dry.images.is_empty(), "{dry:?}");
    assert!(
        fake.inspect_calls.borrow().iter().any(|reference| {
            return reference == "localhost/gate:s1";
        }),
        "a dry run asks the tag again: {:?}",
        fake.inspect_calls.borrow()
    );
    assert!(
        !log.iter().any(|line| {
            return line.starts_with("would remove image aaa111");
        }),
        "{log:?}"
    );
    assert!(
        log.iter().any(|line| {
            return line.starts_with(
                "keeping image aaa111: the reference localhost/gate:s1 now names the image bbb222",
            );
        }),
        "{log:?}"
    );
    // The control: an image whose tag did not move is named by the dry run as one it would remove, and every line that says so comes
    // after the question was answered.
    let unchanged: Fake = Fake::with_images(vec![
        image("aaa111", "localhost/gate", "s1", 30 * DAY),
        image("ccc333", "localhost/gate", "s0", DAY),
    ]);
    let mut second_log: Vec<String> = Vec::new();
    let would: PodmanOutcome = clean_podman(
        &unchanged,
        &HashSet::new(),
        GRACE,
        NOW,
        true,
        &spare_time(),
        &mut second_log,
    );
    assert_eq!(would.images, vec![String::from("aaa111")], "{would:?}");
    assert!(
        second_log.iter().any(|line| {
            return line.starts_with("would remove image aaa111 (localhost/gate:s1)");
        }),
        "{second_log:?}"
    );
}

#[test]
fn volumes_a_task_names_or_that_are_young_are_kept_and_the_rest_go() {
    let volumes: Vec<Volume> = vec![
        Volume {
            name: String::from("ide-cargo"),
            created: NOW - 90 * DAY,
        },
        Volume {
            name: String::from("0123abcd0123abcd"),
            created: NOW - 90 * DAY,
        },
        Volume {
            name: String::from("fresh-volume"),
            created: NOW - DAY,
        },
    ];
    let (remove, keep) = judge_volumes(&volumes, &references("-v ide-cargo:/cargo"), GRACE, NOW);
    assert_eq!(remove, vec![String::from("0123abcd0123abcd")]);
    assert_eq!(keep.len(), 2);
}

#[test]
fn a_cleanup_removes_each_judged_image_logs_each_proof_and_a_dry_run_asks_for_nothing() {
    let rows: Vec<Image> = (0..60)
        .map(|index| {
            return image(&format!("id{index:04}"), "<none>", "<none>", 30 * DAY);
        })
        .collect();
    let fake: Fake = Fake::with_images(rows);
    let mut log: Vec<String> = Vec::new();
    let dry: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        true,
        &spare_time(),
        &mut log,
    );
    assert_eq!(dry.images.len(), 60);
    assert!(fake.removal_calls.borrow().is_empty());
    let real: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut log,
    );
    assert_eq!(real.images.len(), 60);
    assert_eq!(fake.removal_calls.borrow().len(), 60);
    assert!(log.iter().any(|line| {
        return line.starts_with(
            "removing image id0000 (id0000): podman listed 60 image rows and 0 containers",
        );
    }));
}

#[test]
fn a_multi_tag_image_is_removed_through_every_tag_and_an_untagged_one_by_its_id() {
    // Measured 2026-11-08 in a throwaway Podman root (podman 6.1.3): `podman rmi <id>` refuses an image with more than one tag
    // ("unable to delete image ... by ID with more than one tag"), and `podman rmi <tag> <tag>` untags both and deletes it.
    let rows: Vec<Image> = vec![
        image("aaa111", "localhost/gate", "one", 30 * DAY),
        image("aaa111", "localhost/gate", "two", 30 * DAY),
        image("zzz999", "localhost/gate", "new", 2 * DAY),
        image("bbb222", "<none>", "<none>", 30 * DAY),
    ];
    let fake: Fake = Fake::with_images(rows);
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut log,
    );
    assert_eq!(
        outcome.images,
        vec![String::from("aaa111"), String::from("bbb222")]
    );
    assert_eq!(
        *fake.removal_calls.borrow(),
        vec![
            vec![
                String::from("localhost/gate:one"),
                String::from("localhost/gate:two")
            ],
            vec![String::from("bbb222")]
        ]
    );
}

#[test]
fn an_image_that_went_with_another_one_counts_as_gone_and_one_a_container_holds_as_kept() {
    // Measured refusals of podman 6.1.3 (2026-11-08), verbatim from the first run's log (`~/temp/agent/lean/first-podman.out`).
    let rows: Vec<Image> = vec![
        image("ccc333", "<none>", "<none>", 30 * DAY),
        image("ddd444", "<none>", "<none>", 30 * DAY),
        image("eee555", "<none>", "<none>", 30 * DAY),
    ];
    let mut fake: Fake = Fake::with_images(rows);
    // `ccc333` goes between the question and its removal: the first answer says it exists, the removal then takes it.
    fake.refusals.insert(
        String::from("ccc333"),
        String::from("Error: ccc333: image not known"),
    );
    fake.takes_with
        .insert(String::from("ccc333"), String::from("ccc333"));
    fake.refusals.insert(
        String::from("ddd444"),
        String::from("Error: image used by 1a305ceb3f6f19964bb840be1088592f0686be71c897eca0d77f73b75284a273: image is in use by a container: consider listing external containers and force-removing image"),
    );
    fake.refusals.insert(
        String::from("eee555"),
        String::from("Error: eee555: something this tool has no reading for"),
    );
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut log,
    );
    assert!(
        !log.iter().any(|line| {
            return line.starts_with("keeping image ccc333") || line.contains("was gone");
        }),
        "{log:?}"
    );
    assert_eq!(
        outcome.gone_images,
        vec![String::from("ccc333")],
        "{} failures",
        outcome.failures.len()
    );
    assert!(
        outcome.kept_images.iter().any(|(id, _, why)| {
            return id == "ddd444" && why.contains("container");
        }),
        "{:?}",
        outcome.kept_images
    );
    assert!(
        outcome.kept_images.iter().any(|(id, _, why)| {
            return id == "eee555" && why.contains("something this tool has no reading for");
        }),
        "a refused removal of an image that is still there keeps it: {:?}",
        outcome.kept_images
    );
    assert_eq!(outcome.failures.len(), 1, "{:?}", outcome.failures);
    assert!(
        outcome.failures[0].contains("eee555"),
        "{:?}",
        outcome.failures
    );
}

#[test]
fn the_container_list_asks_podman_for_external_builders() {
    // A Buildah working container holds its image but does not appear in `podman ps --all`; measured 2026-11-08 in a throwaway root
    // (buildah 1.45.1, podman 6.1.3): `ps --external` lists it, `--all --external` lists it beside the ordinary containers.
    assert!(
        CONTAINER_LIST_ARGUMENTS.contains(&"--all"),
        "{CONTAINER_LIST_ARGUMENTS:?}"
    );
    assert!(
        CONTAINER_LIST_ARGUMENTS.contains(&"--external"),
        "{CONTAINER_LIST_ARGUMENTS:?}"
    );
}

#[test]
fn podmans_json_lists_parse_into_rows() {
    let images: &str = r#"[{"Id":"296e28a8520355e813","Created":1794110226,"Names":["localhost/git-policy-native-test:development"]},{"Id":"ec92d69233e49a7fc3","Created":1794110000,"Names":null}]"#;
    let rows: Vec<Image> = parse_images(images).expect("parses");
    assert_eq!(
        rows[0],
        Image {
            id: String::from("296e28a85203"),
            repository: String::from("localhost/git-policy-native-test"),
            tag: String::from("development"),
            created: 1_794_110_226,
            parent: String::new(),
            size: 0
        }
    );
    assert_eq!(rows[1].repository, "<none>");
    let volumes: Vec<Volume> = parse_volumes(
        r#"[{"Name":"ide-cargo","CreatedAt":"2026-07-05T19:36:40.736210785-04:00"}]"#,
    )
    .expect("parses");
    assert_eq!(volumes[0].name, "ide-cargo");
    assert_eq!(volumes[0].created, 1_783_294_600);
}

#[test]
fn the_source_scan_reads_build_files_and_skips_dependency_and_documentation_directories() {
    let root = scratch();
    std::fs::create_dir_all(root.path().join("package").join("x")).expect("package");
    std::fs::create_dir_all(root.path().join("node_modules").join("y")).expect("modules");
    std::fs::create_dir_all(root.path().join("doc")).expect("doc");
    std::fs::write(
        root.path().join("package").join("x").join("BUILD"),
        "run = \"podman run localhost/x:current -v x-cargo:/cargo\"",
    )
    .expect("mise");
    std::fs::write(
        root.path().join("node_modules").join("y").join("a.ts"),
        "localhost/dependency:old",
    )
    .expect("dependency");
    std::fs::write(
        root.path().join("doc").join("note.toml"),
        "localhost/doc:old",
    )
    .expect("doc file");
    let words: HashSet<String> = collect_references(
        root.path(),
        &Deadline::after(std::time::Duration::from_secs(30)),
    )
    .expect("read")
    .expect("finished");
    assert!(words.contains("localhost/x:current") && words.contains("x-cargo"));
    assert!(!words.contains("localhost/dependency:old") && !words.contains("localhost/doc:old"));
}

/// A cleanup with no time left removes nothing,
/// judges nothing and says it was cut:
/// the run's deadline is what bounds the mechanism,
/// and one `podman rmi` per image is a call the run never promised to make.
#[test]
fn a_cleanup_with_no_time_left_removes_nothing_and_says_it_was_cut() {
    let rows: Vec<Image> = (0..60)
        .map(|index| {
            return image(&format!("id{index:04}"), "<none>", "<none>", 30 * DAY);
        })
        .collect();
    let fake: Fake = Fake::with_images(rows);
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &Deadline::after(Duration::ZERO),
        &mut log,
    );
    assert!(outcome.cut, "{outcome:?}");
    assert!(outcome.images.is_empty(), "{outcome:?}");
    assert_eq!(outcome.listed_images, 60, "{outcome:?}");
    assert_eq!(outcome.kept_images.len(), 60, "{outcome:?}");
    assert!(outcome.volumes.is_empty(), "{outcome:?}");
    assert!(
        fake.removal_calls.borrow().is_empty(),
        "nothing was asked to be removed: {:?}",
        fake.removal_calls.borrow()
    );
    // The control: the same fixture with time to spare removes every one of them and is not cut.
    let spare: Fake = Fake::with_images(
        (0..60)
            .map(|index| {
                return image(&format!("id{index:04}"), "<none>", "<none>", 30 * DAY);
            })
            .collect(),
    );
    let mut second_log: Vec<String> = Vec::new();
    let finished: PodmanOutcome = clean_podman(
        &spare,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut second_log,
    );
    assert!(!finished.cut, "{finished:?}");
    assert_eq!(finished.images.len(), 60, "{finished:?}");
}

/// A dry run with no time left judges nothing and says it was cut:
/// a promise the real pass could not keep is worse than no promise at all.
#[test]
fn a_dry_run_with_no_time_left_judges_nothing_and_says_it_was_cut() {
    let fake: Fake = Fake::with_images(
        (0..60)
            .map(|index| {
                return image(&format!("id{index:04}"), "<none>", "<none>", 30 * DAY);
            })
            .collect(),
    );
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        true,
        &Deadline::after(Duration::ZERO),
        &mut log,
    );
    assert!(outcome.cut, "{outcome:?}");
    assert!(outcome.images.is_empty(), "{outcome:?}");
    assert!(outcome.volumes.is_empty(), "{outcome:?}");
}

/// What:
/// `struct Slow` is a Podman whose removals take long enough for the run's deadline to pass inside the loop.
/// Why:
/// A deadline an `Instant` holds cannot be moved by a test,
/// so the only way to make the loop meet a passed deadline between two removals is a removal that takes time.
/// The sleep is the fixture's own two milliseconds and is no load on the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Slow extends Fake { removeImage(refs) { sleepSync(2); return super.removeImage(refs); } }
/// ```
struct Slow {
    /// The Podman the removals are recorded by.
    inner: Fake,
    /// How long each removal takes.
    per_removal: Duration,
}

impl PodmanApi for Slow {
    fn all_volumes(&self) -> Result<Vec<Volume>, String> {
        return self.inner.all_volumes();
    }
    fn volume_users(
        &self,
        name: &str,
    ) -> Result<Vec<Container>, String> {
        return self.inner.volume_users(name);
    }
    fn images(&self) -> Result<Vec<Image>, String> {
        return self.inner.images();
    }
    fn containers(&self) -> Result<Vec<Container>, String> {
        return self.inner.containers();
    }
    fn builds_running(
        &self,
        deadline: &Deadline,
    ) -> Result<bool, String> {
        return self.inner.builds_running(deadline);
    }
    fn dangling_volumes(&self) -> Result<Vec<Volume>, String> {
        return self.inner.dangling_volumes();
    }
    fn image_id_of(
        &self,
        reference: &str,
    ) -> Result<Option<String>, String> {
        return self.inner.image_id_of(reference);
    }
    fn image_exists(
        &self,
        reference: &str,
    ) -> Result<bool, String> {
        return self.inner.image_exists(reference);
    }
    fn names_of(
        &self,
        id: &str,
    ) -> Result<Vec<String>, String> {
        return self.inner.names_of(id);
    }
    fn storage_room(&self) -> Option<RoomBudget> {
        return self.inner.storage_room();
    }
    fn remove_image(
        &self,
        references: &[String],
    ) -> Result<(), String> {
        std::thread::sleep(self.per_removal);
        return self.inner.remove_image(references);
    }
    fn remove_volume(
        &self,
        name: &str,
    ) -> Result<(), String> {
        return self.inner.remove_volume(name);
    }
    fn container_now(
        &self,
        id: &str,
    ) -> Result<ContainerNow, String> {
        return self.inner.container_now(id);
    }
    fn container_size(
        &self,
        id: &str,
    ) -> Result<u64, String> {
        return self.inner.container_size(id);
    }
    fn remove_stopped_container(
        &self,
        id: &str,
    ) -> Result<(), String> {
        return self.inner.remove_stopped_container(id);
    }
    fn remove_container(
        &self,
        id: &str,
    ) -> Result<(), String> {
        return self.inner.remove_container(id);
    }
}

/// A deadline that passes inside the loop stops it at the next removal:
/// the removals already begun are allowed to finish,
/// and the run ends near its own bound instead of one removal limit later.
#[test]
fn a_deadline_that_passes_inside_the_loop_stops_it_at_the_next_removal() {
    let images: Vec<Image> = (0..12)
        .map(|index| {
            return image(&format!("id{index:04}"), "<none>", "<none>", 30 * DAY);
        })
        .collect();
    let judged: usize = judge_images(&images, &[], &HashSet::new(), GRACE, NOW)
        .remove
        .len();
    let slow: Slow = Slow {
        inner: Fake::with_images(images),
        per_removal: Duration::from_millis(2),
    };
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &slow,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &Deadline::after(Duration::from_millis(10)),
        &mut log,
    );
    assert!(outcome.cut, "{outcome:?}");
    let started: usize = slow.inner.removal_calls.borrow().len();
    assert!(
        started > 0 && started < judged,
        "the loop stopped between two removals: {started} of {judged} started"
    );
}

/// A Buildah working container holding this image.
pub(super) fn working_container(
    id: &str,
    image_id: &str,
    age: i64,
) -> Container {
    return Container {
        id: id.to_string(),
        image_id: image_id.to_string(),
        created: NOW - age,
        state: String::from("storage"),
        command: vec![String::from("buildah")],
        ..Container::default()
    };
}

/// An old working container no build holds is removed,
/// and its image is then judged like any other:
/// the image goes when nothing else holds it.
#[test]
fn an_old_working_container_is_removed_and_its_image_is_then_judged_like_any_other() {
    let mut fake: Fake = Fake::with_images(vec![
        // What: this image is held only by the old working container and is older than the grace period.
        // Why: once the container is removed, nothing uses the image, so the judgement must remove it too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = [image('ccc333', '<none>', '<none>', 30 * DAY)];
        // ```
        image("ccc333", "<none>", "<none>", 30 * DAY),
        // What: this image is held by a young working container.
        // Why: the young container stays and keeps its image.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = [image('ddd444', '<none>', '<none>', 30 * DAY)];
        // ```
        image("ddd444", "<none>", "<none>", 30 * DAY),
    ]);
    fake.containers = vec![
        working_container("old-work", "ccc333", 30 * DAY),
        working_container("young-work", "ddd444", DAY),
    ];
    let mut dry_log: Vec<String> = Vec::new();
    let dry: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        true,
        &spare_time(),
        &mut dry_log,
    );
    assert_eq!(dry.containers, vec![String::from("old-work")], "{dry:?}");
    assert_eq!(dry.images, vec![String::from("ccc333")], "{dry:?}");
    assert!(fake.removed_containers.borrow().is_empty());
    assert!(dry_log.iter().any(|line| {
        return line.starts_with(
            "would remove working container old-work (image ccc333): podman listed 2 containers, this one is state storage with command buildah, created 2592000 s ago (older than 86400 s), and no build of this account is running",
        );
    }));
    let mut log: Vec<String> = Vec::new();
    let real: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut log,
    );
    assert_eq!(real.containers, vec![String::from("old-work")], "{real:?}");
    assert_eq!(
        *fake.removed_containers.borrow(),
        vec![String::from("old-work")]
    );
    assert_eq!(real.images, vec![String::from("ccc333")], "{real:?}");
    assert!(!real.images.contains(&String::from("ddd444")), "{real:?}");
    assert!(
        real.kept_images.iter().any(|(id, _, _)| {
            return id == "ddd444";
        }),
        "{:?}",
        real.kept_images
    );
}

/// A young working container and an old one while a build of this account runs both stay,
/// and both keep their images.
#[test]
fn a_young_working_container_and_an_old_one_while_a_build_runs_stay_and_keep_their_image() {
    let mut young_fake: Fake =
        Fake::with_images(vec![image("ddd444", "<none>", "<none>", 30 * DAY)]);
    young_fake.containers = vec![working_container("young-work", "ddd444", DAY)];
    let mut young_log: Vec<String> = Vec::new();
    let young_outcome: PodmanOutcome = clean_podman(
        &young_fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut young_log,
    );
    assert!(young_outcome.containers.is_empty(), "{young_outcome:?}");
    assert!(young_outcome.images.is_empty(), "{young_outcome:?}");
    assert!(young_fake.removed_containers.borrow().is_empty());
    assert!(
        young_outcome.kept_containers.iter().any(|(id, _, why)| {
            return id == "young-work" && why.contains("within the grace period");
        }),
        "{:?}",
        young_outcome.kept_containers
    );

    let mut old_fake: Fake = Fake::with_images(vec![image("ccc333", "<none>", "<none>", 30 * DAY)]);
    old_fake.containers = vec![working_container("old-work", "ccc333", 30 * DAY)];
    old_fake.builds = Ok(true);
    let mut old_log: Vec<String> = Vec::new();
    let old_outcome: PodmanOutcome = clean_podman(
        &old_fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut old_log,
    );
    assert!(old_outcome.containers.is_empty(), "{old_outcome:?}");
    assert!(old_outcome.images.is_empty(), "{old_outcome:?}");
    assert!(old_fake.removed_containers.borrow().is_empty());
    assert!(
        old_outcome.kept_containers.iter().any(|(id, _, why)| {
            return id == "old-work" && why.contains("build of this account is running");
        }),
        "{:?}",
        old_outcome.kept_containers
    );
    assert!(
        old_outcome.kept_images.iter().any(|(id, _, _)| {
            return id == "ccc333";
        }),
        "{:?}",
        old_outcome.kept_images
    );
}

/// A container Podman itself made with no recorded end stays,
/// running or not,
/// and its image stays held by it.
#[test]
fn a_container_podman_made_with_no_recorded_end_stays_and_holds_its_image() {
    let states: [&str; 3] = ["running", "exited", "stopped"];
    let mut containers: Vec<Container> = Vec::new();
    let mut images: Vec<Image> = Vec::new();
    for (index, state) in states.iter().enumerate() {
        let image_id: String = format!("img{index:03}");
        images.push(image(&image_id, "<none>", "<none>", 30 * DAY));
        containers.push(Container {
            id: format!("podman-{index}"),
            image_id,
            created: NOW - 30 * DAY,
            state: state.to_string(),
            command: vec![String::from("/usr/sbin/nginx")],
            ..Container::default()
        });
    }
    let mut fake: Fake = Fake::with_images(images);
    fake.containers = containers;
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut log,
    );
    assert!(outcome.containers.is_empty(), "{outcome:?}");
    assert!(fake.removed_containers.borrow().is_empty());
    assert!(outcome.images.is_empty(), "{outcome:?}");
    assert_eq!(outcome.kept_images.len(), 3, "{:?}", outcome.kept_images);
}

/// When whether a build runs cannot be told,
/// an old working container stays and keeps its image.
#[test]
fn when_whether_a_build_runs_cannot_be_told_the_old_container_stays() {
    let mut fake: Fake = Fake::with_images(vec![image("ccc333", "<none>", "<none>", 30 * DAY)]);
    fake.containers = vec![working_container("old-work", "ccc333", 30 * DAY)];
    fake.builds = Err(String::from(
        "/proc/7/status could not be read: permission denied",
    ));
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut log,
    );
    assert!(outcome.containers.is_empty(), "{outcome:?}");
    assert!(fake.removed_containers.borrow().is_empty());
    assert!(outcome.images.is_empty(), "{outcome:?}");
    assert!(
        outcome.kept_containers.iter().any(|(id, _, why)| {
            return id == "old-work"
                && why.contains("cannot tell whether a build of this account is running");
        }),
        "{:?}",
        outcome.kept_containers
    );
}

/// The container JSON rows carry the image id,
/// creation time,
/// state and command,
/// and only a `storage` row whose command is `buildah` is a working container.
#[test]
fn podmans_container_json_parses_into_working_and_podman_made_rows() {
    let text: &str = r#"[{"Id":"a1b2c3d4e5f6","ImageID":"1111222233334444","Created":1794110000,"State":"storage","Command":["buildah"]},{"Id":"b2c3d4e5f6a1","ImageID":"4444555566667777","Created":1794110001,"State":"running","Command":["/usr/sbin/nginx"]},{"Id":"","ImageID":"","Created":0,"State":"","Command":[]}]"#;
    let rows: Vec<Container> = parse_containers(text).expect("parses");
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows[0].is_working_container(), "{rows:?}");
    assert!(!rows[1].is_working_container(), "{rows:?}");
    assert_eq!(rows[0].image_id, String::from("111122223333"));
    assert_eq!(rows[0].created, 1_794_110_000);
    assert_eq!(rows[0].state, String::from("storage"));
    assert_eq!(rows[0].command, vec![String::from("buildah")]);
}

/// Writing one process entry's status and command line for the running-build question.
pub(super) fn write_process(
    proc_root: &std::path::Path,
    pid: &str,
    uid: u32,
    arguments: &[&str],
) {
    let folder: std::path::PathBuf = proc_root.join(pid);
    std::fs::create_dir_all(&folder).expect("creates the process folder");
    std::fs::write(
        folder.join("status"),
        format!("Name:\tfixture\nUid:\t{uid}\t{uid}\t{uid}\t{uid}\n"),
    )
    .expect("writes the status");
    let mut cmdline: Vec<u8> = Vec::new();
    for argument in arguments {
        cmdline.extend_from_slice(argument.as_bytes());
        cmdline.push(0);
    }
    std::fs::write(folder.join("cmdline"), cmdline).expect("writes the command line");
}

/// A process that ends between two reads of its files is gone,
/// which the kernel says as "no such file" at the open and as "no such process" at the read of a file already open.
#[test]
fn a_process_that_ended_while_it_was_read_is_gone_and_not_unknown() {
    let ended_at_the_open: std::io::Error = std::io::Error::from(std::io::ErrorKind::NotFound);
    let ended_at_the_read: std::io::Error =
        std::io::Error::from_raw_os_error(rustix::io::Errno::SRCH.raw_os_error());
    let denied: std::io::Error = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    assert!(process_ended(&ended_at_the_open));
    assert!(process_ended(&ended_at_the_read));
    assert!(!process_ended(&denied));
}

/// A build process of this account is found by its program and subcommand,
/// another account's is not,
/// a non-build podman is not,
/// and a passed deadline is an error rather than "no build".
#[test]
fn builds_running_finds_a_build_of_this_account_only() {
    let own_uid: u32 = 4242;
    let root = scratch();
    write_process(root.path(), "10", own_uid, &["/usr/bin/podman", "images"]);
    let deadline: Deadline = spare_time();
    assert_eq!(
        builds_running(root.path(), own_uid, &deadline),
        Ok(false),
        "a podman images call is not a build"
    );
    write_process(
        root.path(),
        "11",
        own_uid + 1,
        &["/usr/bin/buildah", "build"],
    );
    assert_eq!(
        builds_running(root.path(), own_uid, &deadline),
        Ok(false),
        "another account's build does not keep this account's containers"
    );
    write_process(
        root.path(),
        "12",
        own_uid,
        &["podman", "build", "--file", "Containerfile"],
    );
    assert_eq!(
        builds_running(root.path(), own_uid, &deadline),
        Ok(true),
        "this account's podman build is a running build"
    );
    let script_root = scratch();
    write_process(
        script_root.path(),
        "14",
        own_uid,
        &["/bin/sh", "/fixture/podman", "build"],
    );
    assert_eq!(
        builds_running(script_root.path(), own_uid, &deadline),
        Ok(true),
        "a stand-in podman build run through its interpreter is a running build"
    );
    let none_root = scratch();
    assert_eq!(
        builds_running(none_root.path(), own_uid, &deadline),
        Ok(false),
        "no process is no build"
    );
    write_process(none_root.path(), "13", own_uid, &["buildah", "build"]);
    assert_eq!(
        builds_running(none_root.path(), own_uid, &Deadline::after(Duration::ZERO)),
        Err(String::from(
            "the deadline passed while scanning the processes for a running build"
        ))
    );
}

/// Old unnamed images of these ids.
fn unused_images(ids: &[&str]) -> Vec<Image> {
    return ids
        .iter()
        .map(|id| return image(id, "<none>", "<none>", 30 * DAY))
        .collect();
}

/// A real pass over this Podman,
/// and the lines it printed.
fn a_real_pass(fake: &Fake) -> (PodmanOutcome, Vec<String>) {
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut log,
    );
    return (outcome, log);
}

/// An image a removal of the same pass took is counted and gets no line,
/// and nothing else is asked about it.
#[test]
fn an_image_that_went_with_its_child_is_counted_and_nothing_else_is_asked_or_said() {
    let mut fake: Fake = Fake::with_images(unused_images(&["child1", "parent"]));
    fake.takes_with
        .insert(String::from("child1"), String::from("parent"));
    let (outcome, log) = a_real_pass(&fake);
    assert_eq!(outcome.images, vec![String::from("child1")], "{outcome:?}");
    assert_eq!(
        outcome.gone_images,
        vec![String::from("parent")],
        "{outcome:?}"
    );
    assert!(outcome.kept_images.is_empty(), "{outcome:?}");
    assert_eq!(outcome.listed_images, 2, "{outcome:?}");
    assert!(
        !log.iter().any(|line| return line.contains("parent")),
        "{log:?}"
    );
    assert_eq!(*fake.inspect_calls.borrow(), vec![String::from("child1")]);
}

/// An image another program removes between the first question and the question about its reference is gone,
/// not kept.
#[test]
fn an_image_that_goes_between_the_two_questions_is_counted_and_not_kept() {
    let fake: Fake = Fake::with_images(unused_images(&["aaa111"]));
    fake.gone.borrow_mut().insert(String::from("aaa111"));
    fake.existence
        .borrow_mut()
        .insert(String::from("aaa111"), vec![Ok(true)]);
    let (outcome, log) = a_real_pass(&fake);
    assert_eq!(
        outcome.gone_images,
        vec![String::from("aaa111")],
        "{outcome:?}"
    );
    assert!(outcome.kept_images.is_empty(), "{outcome:?}");
    assert!(log.is_empty(), "{log:?}");
}

/// An image whose tag was taken from it while it stayed is kept,
/// and a question Podman cannot answer keeps it too:
/// each says why.
#[test]
fn an_image_that_is_still_there_or_cannot_be_asked_about_is_kept_with_the_reason() {
    let mut fake: Fake = Fake::with_images(vec![
        image("aaa111", "localhost/gate", "s1", 30 * DAY),
        image("bbb222", "<none>", "<none>", 30 * DAY),
        image("zzz999", "localhost/gate", "s9", DAY),
    ]);
    fake.moved.insert(String::from("localhost/gate:s1"), None);
    fake.existence.borrow_mut().insert(
        String::from("bbb222"),
        vec![Err(String::from("storage is not there"))],
    );
    let (outcome, log) = a_real_pass(&fake);
    assert!(outcome.gone_images.is_empty(), "{outcome:?}");
    assert!(fake.removal_calls.borrow().is_empty());
    for line in [
        "keeping image aaa111: the reference localhost/gate:s1 names no image now",
        "keeping image bbb222: whether it still exists could not be asked: storage is not there",
    ] {
        assert!(
            log.iter().any(|said| return said == line),
            "{line}: {log:?}"
        );
    }
    assert_eq!(outcome.kept_images.len(), 3, "{outcome:?}");
}

/// What:
/// `fn a_dry_run_removes_an_old_working_container_and_judges_its_image()` is the control of the working-container cleanup through the real
/// Podman reader,
/// its stand-in program and a process table this control made.
/// Why:
/// The old working container holds the only old image,
/// so the image is judged like any other only after the container is gone from its users.
/// Whether a build runs decides that,
/// and a reader of this computer's processes answers for whatever else is building on it,
/// so the reader is given a table of its own,
/// once with no build in it and once with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a dry run removes an old working container and judges its image', () => { ... });
/// ```
#[test]
fn a_dry_run_removes_an_old_working_container_and_judges_its_image() {
    let root = scratch();
    let program: std::path::PathBuf = root.path().join("podman");
    let calls: std::path::PathBuf = root.path().join("calls.log");
    let created: i64 = NOW - 8 * DAY;
    let images: String = format!(
        "[{{\"Id\":\"aaaaaaaaaaaa\",\"Names\":[\"localhost/fixture:old\"],\"Created\":{created}}},\
         {{\"Id\":\"bbbbbbbbbbbb\",\"Names\":[\"localhost/fixture:new\"],\"Created\":{NOW}}}]"
    );
    let containers: String = format!(
        "[{{\"Id\":\"old-working-container\",\"ImageID\":\"aaaaaaaaaaaa\",\"Created\":{created},\"State\":\"storage\",\"Command\":[\"buildah\"]}}]"
    );
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\n\
             printf '%s\\n' \"$*\" >> \"{calls}\"\n\
             case \"$1 $2\" in\n\
             'images '*) printf '%s\\n' '{images}' ;;\n\
             'ps '*) printf '%s\\n' '{containers}' ;;\n\
             'volume '*) printf '%s\\n' '[]' ;;\n\
             'image exists') exit 0 ;;\n\
             'image inspect') printf 'sha256:aaaaaaaaaaaa\\n' ;;\n\
             *) exit 99 ;;\n\
             esac\n",
            calls = calls.display()
        ),
    )
    .expect("write the stand-in podman");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("executable");
    // What: `geteuid().as_raw()` is the number of the account this test runs as.
    // Why: only a build of that account keeps a container, so the made processes have to be its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const account = process.geteuid();
    // ```
    let account: u32 = rustix::process::geteuid().as_raw();
    let quiet: std::path::PathBuf = root.path().join("proc-without-a-build");
    write_process(&quiet, "10", account, &["/usr/bin/podman", "images"]);
    let building: std::path::PathBuf = root.path().join("proc-with-a-build");
    write_process(&building, "11", account, &["/usr/bin/podman", "build", "."]);

    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &RealPodman::running_with_proc_root(&program, &quiet),
        &HashSet::new(),
        GRACE,
        NOW,
        true,
        &spare_time(),
        &mut log,
    );
    assert_eq!(
        outcome.containers,
        vec![String::from("old-working-container")],
        "{log:?}"
    );
    assert_eq!(
        outcome.images,
        vec![String::from("aaaaaaaaaaaa")],
        "{log:?}"
    );
    assert!(
        log.iter().any(|line| {
            return line.starts_with(
                "would remove working container old-working-container (image aaaaaaaaaaaa): podman listed 1 containers",
            );
        }),
        "{log:?}"
    );

    let beside_a_build: PodmanOutcome = clean_podman(
        &RealPodman::running_with_proc_root(&program, &building),
        &HashSet::new(),
        GRACE,
        NOW,
        true,
        &spare_time(),
        &mut log,
    );
    assert!(beside_a_build.containers.is_empty(), "{beside_a_build:?}");
    assert!(beside_a_build.images.is_empty(), "{beside_a_build:?}");
    let asked: String = std::fs::read_to_string(&calls).expect("the calls of the stand-in");
    assert!(
        !asked.contains("rm --force") && !asked.contains("rmi"),
        "a dry run asked Podman to remove something: {asked}"
    );
}
