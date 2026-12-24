//! What:
//! Which images to remove and which to keep,
//! and which dangling volumes to remove.
//! Why:
//! Each decision is a pure function of Podman's lists and the sources' words,
//! so it is tested alone,
//! and a kept image carries the reason a person can read.
//!
//! An image with a name keeps the grace period and the newest of each repository.
//! An image with no name is weighed against the bar of the build folders (`FOLDER_AGE_BAR_SECONDS`),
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
/// Imports one image row and one dangling volume.
use super::podman_api::{
    Image,
    Volume,
};
/// The bar an image with no name is weighed against.
use crate::lean_policy::FOLDER_AGE_BAR_SECONDS;
/// Imports the sets and tables the judgement builds.
use std::collections::{
    HashMap,
    HashSet,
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

/// What:
/// `pub fn parents_of(images: &[Image]) -> HashMap<&str, &str>` is the image each listed image is built on,
/// where that one is listed too.
/// Why:
/// The listing is the only thing asked about who is built on whom.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parentsOf = (images: Image[]): Map<string, string>
/// ```
pub fn parents_of(images: &[Image]) -> HashMap<&str, &str> {
    let listed: HashSet<&str> = images.iter().map(|row| return row.id.as_str()).collect();
    let mut parents: HashMap<&str, &str> = HashMap::new();
    for row in images {
        if listed.contains(row.parent.as_str()) {
            parents.insert(row.id.as_str(), row.parent.as_str());
        }
    }
    return parents;
}

/// Adds every image these ones are built on,
/// however far down.
/// A parent already in the set ends the walk,
/// so each image is walked once.
fn ancestors<'a>(
    of: &[&'a str],
    parents: &HashMap<&'a str, &'a str>,
) -> HashSet<&'a str> {
    let mut found: HashSet<&str> = HashSet::new();
    for id in of {
        let mut at: &str = id;
        while let Some(parent) = parents.get(at) {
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
    parents: &HashMap<&'a str, &'a str>,
) -> HashMap<&'a str, usize> {
    let mut depth: HashMap<&str, usize> = HashMap::new();
    for id in order {
        let mut chain: Vec<&str> = Vec::new();
        let mut seen: HashSet<&str> = HashSet::new();
        let mut at: &str = id;
        // `seen` ends the walk of a listing whose parents run in a circle.
        while !depth.contains_key(at) && seen.insert(at) {
            chain.push(at);
            match parents.get(at) {
                Some(parent) => at = parent,
                None => break,
            }
        }
        let mut below: Option<usize> = depth.get(at).copied();
        for one in chain.into_iter().rev() {
            let own: usize = below.map_or(0, |value| return value + 1);
            depth.insert(one, own);
            below = Some(own);
        }
    }
    return depth;
}

/// What one image is on its own,
/// before the images built on it are weighed.
enum Own {
    /// It stays for this reason.
    Stays(KeepCause, String),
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
        for row in rows {
            created = created.max(row.created);
        }
        let age: i64 = now - created;
        let unnamed: bool = rows.iter().all(|row| return row.repository == "<none>");
        if unnamed {
            nameless.insert(id);
        }
        let verdict: Own = if used_by_a_container(id, container_images) {
            Own::Stays(
                KeepCause::UsedByContainer,
                String::from("a container (in some state) uses it"),
            )
        } else if unnamed {
            if age <= FOLDER_AGE_BAR_SECONDS {
                Own::Young
            } else {
                Own::Removable
            }
        } else if age <= grace_seconds {
            Own::Stays(
                KeepCause::WithinGrace,
                format!("created {age} s ago, within the grace period of {grace_seconds} s"),
            )
        } else if any_tag_named(rows, references) {
            Own::Stays(
                KeepCause::NamedBySources,
                String::from("a tag of it is named by the repository's current sources"),
            )
        } else if is_newest_of_a_repository(rows, id, &newest_of_repository) {
            Own::Stays(
                KeepCause::NewestOfRepository,
                String::from("the newest image of its repository, kept as its current one"),
            )
        } else {
            Own::Removable
        };
        own.insert(id, verdict);
    }
    let parents: HashMap<&str, &str> = parents_of(images);
    let staying: Vec<&str> = order
        .iter()
        .copied()
        .filter(|id| return matches!(own[id], Own::Stays(..)))
        .collect();
    let under_staying: HashSet<&str> = ancestors(&staying, &parents);
    let young: Vec<&str> = order
        .iter()
        .copied()
        .filter(|id| return matches!(own[id], Own::Young))
        .collect();
    let under_young: HashSet<&str> = ancestors(&young, &parents);
    let mut judged: ImageJudgement = ImageJudgement::default();
    for id in &order {
        let held: bool = nameless.contains(id) && under_staying.contains(id);
        match &own[id] {
            Own::Stays(cause, why) => judged.keep.push((id.to_string(), *cause, why.clone())),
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
    let depth: HashMap<&str, usize> = depths(&order, &parents);
    // A stable sort, so images that stand on equally many keep the listing's order.
    judged
        .remove
        .sort_by_key(|id| return std::cmp::Reverse(depth[id.as_str()]));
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
    let mut remove: Vec<String> = Vec::new();
    let mut keep: Vec<Kept> = Vec::new();
    for volume in volumes {
        if references.contains(&volume.name) {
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
