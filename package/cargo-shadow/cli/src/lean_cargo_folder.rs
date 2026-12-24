use std::{ffi::OsString, path::{Path, PathBuf}};
pub const RECORDS_FOLDER: &str = "lean-cargo-folder-workspaces";
pub fn cargo_folder_key(_manifest: &Path) -> String { return String::from("0000000000000000"); }
pub fn cargo_folder(base: &Path, manifest: &Path) -> PathBuf { let key = cargo_folder_key(manifest); return base.join(&key[..2]).join(&key[2..]); }
pub fn record_workspace(_state: &Path, _manifest: &Path) -> Result<bool, String> { return Ok(false); }
pub fn read_record(_state: &Path, _key: &str) -> Option<PathBuf> { return None; }
pub fn note_cargo_folder(_base: &Path, _arguments: &[OsString], _cwd: &Path) {}
