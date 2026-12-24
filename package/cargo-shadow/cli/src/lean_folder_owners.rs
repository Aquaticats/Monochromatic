use std::{collections::BTreeMap, path::{Path, PathBuf}};
use crate::lean_build_trees::Tree;
use crate::lean_identity::Deadline;
/// No folder has a known workspace.
#[cfg(test)]
pub static NO_OWNERS: FolderOwners = FolderOwners { manifests: BTreeMap::new() };
#[derive(Default)]
pub struct FolderOwners { manifests: BTreeMap<PathBuf, PathBuf> }
impl FolderOwners { pub fn manifest_of(&self, tree: &Path) -> Option<&Path> { return self.manifests.get(tree).map(PathBuf::as_path); } }
pub struct LearnRequest<'a> { pub base: &'a Path, pub trees: &'a [Tree], pub state: Option<&'a Path>, pub start: &'a Path, pub dry_run: bool, pub deadline: &'a Deadline }
pub fn learn_folder_owners(_request: LearnRequest<'_>) -> (FolderOwners, Vec<String>) { return (FolderOwners::default(), Vec::new()); }

#[cfg(test)]
#[path = "lean_folder_owners_tests.rs"]
mod lean_folder_owners_tests;
