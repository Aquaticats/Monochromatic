//! What:
//! Which images to remove and which to keep,
//! and which dangling volumes to remove.
//! Why:
//! Each decision is a pure function of Podman's lists and the sources' words,
//! so it is tested alone,
//! and a kept image carries the reason a person can read.
//!
//! An image with a name keeps the grace period and the newest of each repository.
//! An image with no name is weighed against the bar of the build folders (`BUILD_LEFTOVER_AGE_SECONDS`),
//! and stays while an image that stays is built on it:
//! Podman refuses to remove such a parent,
//! so asking would be a failure in every pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function judgeImages(images: Image[], containerImages: string[], refs: Set<string>, graceSeconds: number, now: number): ImageJudgement
//! export function judgeVolumes(volumes: Volume[], refs: Set<string>, graceSeconds: number, now: number): [string[], Kept[]]
//! ```
/// Imports the five questions the judgement asks.
use super::image_checks::{
    any_tag_named,
    is_newest_of_a_repository,
    used_by_a_container,
};
/// Imports why a thing stays.
use super::kept::{
    KeepCause,
    Kept,
};
/// Imports who is built on whom.
use super::listing_tree::ListingTree;
/// Imports one image row and one dangling volume.
use super::podman_api::{
    Image,
    Volume,
};
/// The bar an image with no name is weighed against.
use crate::lean::age_bars::BUILD_LEFTOVER_AGE_SECONDS;
/// Imports the sets and tables the judgement builds.
use std::{
    cmp::Reverse,
    collections::{
        HashMap,
        HashSet,
    },
};

/// What the judgement of the images answers.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ImageJudgement {
    /// Image ids to remove,
    /// each one before the image it is built on.
    pub remove: Vec<String>,
    /// Images with no name within the day,
    /// which stay unless room runs short.
    pub young: Vec<String>,
    /// Old images with no name under a young one:
    /// they stay while it does.
    pub under_young: Vec<String>,
    /// Images kept,
    /// with the reason of each.
    pub keep: Vec<Kept>,
}

/// Adds every image these ones are built on,
/// however far down.
/// A parent already in the set ends the walk,
/// so each image is walked once.
fn ancestors<'a>(
    of: &[&'a str],
    tree: &ListingTree<'a>,
) -> HashSet<&'a str> {
    let mut found: HashSet<&str> = HashSet::new();
    for id in of {
        let mut at: &str = id;
        while let Some(parent) = tree.parent(at) {
            if !found.insert(parent) {
                break;
            }
            at = parent;
        }
    }
    return found;
}

/// How many listed images each image stands on,
/// so that sorting by it puts a child before its parent.
fn depths<'a>(
    order: &[&'a str],
    tree: &ListingTree<'a>,
) -> HashMap<&'a str, usize> {
    let mut depth: HashMap<&str, usize> = HashMap::new();
    for id in order {
        let mut chain: Vec<&str> = Vec::new();
        let mut seen: HashSet<&str> = HashSet::new();
        let mut at: &str = id;
        // `seen` ends the walk of a listing whose parents run in a circle.
        while !depth.contains_key(at) && seen.insert(at) {
            chain.push(at);
            match tree.parent(at) {
                Some(parent) => at = parent,
                None => break,
            }
        }
        let mut below: Option<usize> = depth.get(at).copied();
        for one in chain.into_iter().rev() {
            let own: usize = match below {
                Some(value) => value + 1,
                None => 0,
            };
            depth.insert(one, own);
            below = Some(own);
        }
    }
    return depth;
}

/// The sort key of one image to remove.
fn depth_of(entry: &(Reverse<usize>, String)) -> Reverse<usize> {
    return entry.0;
}

/// What one image is on its own,
/// before the images built on it are weighed.
enum Own {
    /// It stays for a reason of its own.
    Stays {
        /// The kind of reason.
        cause: KeepCause,
        /// The reason in words.
        why: String,
    },
    /// It has no name and is within the day.
    Young,
    /// Nothing of its own keeps it.
    Removable,
}

/// What:
/// `pub fn judge_images(images: &[Image], container_images: &[String], references: &HashSet<String>, grace_seconds: i64, now: i64) -> ImageJudgement`
/// decides which image ids to remove and which to keep with a reason.
/// Why:
/// The decision is a pure function of Podman's lists and the sources' words,
/// so it is tested alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function judgeImages(images: Image[], containerImages: string[], refs: Set<string>, graceSeconds: number, now: number): ImageJudgement
/// ```
pub fn judge_images(
    images: &[Image],
    container_images: &[String],
    references: &HashSet<String>,
    grace_seconds: i64,
    now: i64,
) -> ImageJudgement {
    return judge_images_with(
        images,
        container_images,
        references,
        None,
        grace_seconds,
        now,
    );
}

/// What:
/// `pub fn judge_images_with(images, container_images, references, keep_all_named, grace_seconds, now)` decides
/// the images when a pass must keep every named one for a stated reason.
/// Why:
/// A pass that remembers no checkout,
/// or cannot read one,
/// keeps every named image whatever the sources say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function judgeImagesWith(images: Image[], containerImages: string[], refs: Set<string>, keepAllNamed: KeepCause | undefined, graceSeconds: number, now: number): ImageJudgement
/// ```
pub fn judge_images_with(
    images: &[Image],
    container_images: &[String],
    references: &HashSet<String>,
    keep_all_named: Option<KeepCause>,
    grace_seconds: i64,
    now: i64,
) -> ImageJudgement {
    let mut newest_of_repository: HashMap<&str, (i64, &str)> = HashMap::new();
    for image in images {
        if image.repository == "<none>" {
            continue;
        }
        let entry = newest_of_repository
            .entry(image.repository.as_str())
            .or_insert((image.created, image.id.as_str()));
        if image.created > entry.0 {
            *entry = (image.created, image.id.as_str());
        }
    }
    let mut order: Vec<&str> = Vec::new();
    let mut by_id: HashMap<&str, Vec<&Image>> = HashMap::new();
    for image in images {
        if !by_id.contains_key(image.id.as_str()) {
            order.push(image.id.as_str());
        }
        by_id.entry(image.id.as_str()).or_default().push(image);
    }
    let mut own: HashMap<&str, Own> = HashMap::new();
    let mut nameless: HashSet<&str> = HashSet::new();
    for id in &order {
        let rows: &Vec<&Image> = &by_id[id];
        let mut created: i64 = 0;
        let mut unnamed: bool = true;
        for row in rows {
            created = created.max(row.created);
            unnamed = unnamed && row.repository == "<none>";
        }
        let age: i64 = now - created;
        if unnamed {
            nameless.insert(id);
        }
        let verdict: Own = if used_by_a_container(id, container_images) {
            Own::Stays {
                cause: KeepCause::UsedByContainer,
                why: String::from("a container (in some state) uses it"),
            }
        } else if unnamed {
            if age <= BUILD_LEFTOVER_AGE_SECONDS {
                Own::Young
            } else {
                Own::Removable
            }
        } else if age <= grace_seconds {
            Own::Stays {
                cause: KeepCause::WithinGrace,
                why: format!("created {age} s ago, within the grace period of {grace_seconds} s"),
            }
        } else if let Some(cause) = keep_all_named {
            let why: String = match cause {
                KeepCause::NoCheckoutRemembered => String::from(
                    "no checkout is remembered, so nothing with a name goes in this pass",
                ),
                _ => String::from(
                    "a remembered checkout could not be read, so nothing with a name goes in this pass",
                ),
            };
            Own::Stays {
                cause,
                why,
            }
        } else if any_tag_named(rows, references) {
            Own::Stays {
                cause: KeepCause::NamedBySources,
                why: String::from("a tag of it is named by the repository's current sources"),
            }
        } else if is_newest_of_a_repository(rows, id, &newest_of_repository) {
            Own::Stays {
                cause: KeepCause::NewestOfRepository,
                why: String::from("the newest image of its repository, kept as its current one"),
            }
        } else {
            Own::Removable
        };
        own.insert(id, verdict);
    }
    let tree: ListingTree = ListingTree::of(images);
    let mut staying: Vec<&str> = Vec::new();
    let mut young: Vec<&str> = Vec::new();
    for id in &order {
        match own[id] {
            Own::Stays {
                ..
            } => staying.push(id),
            Own::Young => young.push(id),
            Own::Removable => {}
        }
    }
    let under_staying: HashSet<&str> = ancestors(&staying, &tree);
    let under_young: HashSet<&str> = ancestors(&young, &tree);
    let mut judged: ImageJudgement = ImageJudgement::default();
    for id in &order {
        let held: bool = nameless.contains(id) && under_staying.contains(id);
        match &own[id] {
            Own::Stays {
                cause,
                why,
            } => {
                judged.keep.push((id.to_string(), *cause, why.clone()));
            }
            Own::Young | Own::Removable if held => judged.keep.push((
                id.to_string(),
                KeepCause::ParentOfOneThatStays,
                String::from("an image that stays is built on it"),
            )),
            Own::Young => judged.young.push(id.to_string()),
            Own::Removable if nameless.contains(id) && under_young.contains(id) => {
                judged.under_young.push(id.to_string());
            }
            Own::Removable => judged.remove.push(id.to_string()),
        }
    }
    let depth: HashMap<&str, usize> = depths(&order, &tree);
    // The deepest first. A stable sort, so images that stand on equally many keep the listing's order.
    let mut by_depth: Vec<(Reverse<usize>, String)> = Vec::new();
    for id in std::mem::take(&mut judged.remove) {
        by_depth.push((Reverse(depth[id.as_str()]), id));
    }
    by_depth.sort_by_key(depth_of);
    for (_, id) in by_depth {
        judged.remove.push(id);
    }
    return judged;
}

/// What:
/// `pub fn judge_volumes(volumes: &[Volume], references: &HashSet<String>, grace_seconds: i64, now: i64) -> (Vec<String>, Vec<Kept>)`
/// decides which dangling volumes to remove.
/// Why:
/// A volume a current source names (a cargo registry cache) is kept,
/// and so is a young one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function judgeVolumes(volumes: Volume[], refs: Set<string>, graceSeconds: number, now: number): { remove: string[]; keep: Kept[] }
/// ```
pub fn judge_volumes(
    volumes: &[Volume],
    references: &HashSet<String>,
    grace_seconds: i64,
    now: i64,
) -> (Vec<String>, Vec<Kept>) {
    return judge_volumes_with(volumes, references, None, grace_seconds, now);
}

/// What:
/// `pub fn judge_volumes_with(volumes, references, keep_all_named, grace_seconds, now)` decides the volumes when a
/// pass must keep every volume for a stated reason.
/// Why:
/// A pass that remembers no checkout,
/// or cannot read one,
/// keeps every volume whatever the sources say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function judgeVolumesWith(volumes: Volume[], refs: Set<string>, keepAllNamed: KeepCause | undefined, graceSeconds: number, now: number): [string[], Kept[]]
/// ```
pub fn judge_volumes_with(
    volumes: &[Volume],
    references: &HashSet<String>,
    keep_all_named: Option<KeepCause>,
    grace_seconds: i64,
    now: i64,
) -> (Vec<String>, Vec<Kept>) {
    let mut remove: Vec<String> = Vec::new();
    let mut keep: Vec<Kept> = Vec::new();
    for volume in volumes {
        if let Some(cause) = keep_all_named {
            let why: String = match cause {
                KeepCause::NoCheckoutRemembered => String::from(
                    "no checkout is remembered, so nothing with a name goes in this pass",
                ),
                _ => String::from(
                    "a remembered checkout could not be read, so nothing with a name goes in this pass",
                ),
            };
            keep.push((volume.name.clone(), cause, why));
        } else if references.contains(&volume.name) {
            keep.push((
                volume.name.clone(),
                KeepCause::NamedBySources,
                String::from("a current task names it"),
            ));
        } else if now - volume.created <= grace_seconds {
            keep.push((
                volume.name.clone(),
                KeepCause::WithinGrace,
                format!(
                    "created {} s ago, within the grace period of {grace_seconds} s",
                    now - volume.created
                ),
            ));
        } else {
            remove.push(volume.name.clone());
        }
    }
    return (remove, keep);
}
