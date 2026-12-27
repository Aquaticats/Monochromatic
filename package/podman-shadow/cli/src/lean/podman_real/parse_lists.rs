//! What:
//! The rows of `podman images --all --format json` and `podman volume ls --format json`.
//! Why:
//! Each is read from text alone,
//! so a test gives the text instead of a Podman.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function parseImages(text: string): Image[]
//! export function parseVolumes(text: string): Volume[]
//! ```
/// The cleanup's rows.
use crate::lean::podman_cleanup::{
    Image,
    Volume,
};
/// Timestamps with an offset.
use monochromatic_old_leftover_removal::time_stamps::parse_rfc3339_millis;

/// What:
/// `pub fn parse_images(text: &str) -> Result<Vec<Image>, String>` reads `podman images --all --format json`.
/// Why:
/// One row per tag,
/// or one `<none>` row for an untagged image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseImages(text: string): Image[]
/// ```
pub fn parse_images(text: &str) -> Result<Vec<Image>, String> {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => return Err(error.to_string()),
    };
    let Some(list) = value.as_array() else {
        return Err(String::from("the image list is not an array"));
    };
    let mut images: Vec<Image> = Vec::new();
    for entry in list {
        let id: String = entry
            .get("Id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .chars()
            .take(12)
            .collect();
        let created: i64 = entry
            .get("Created")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(0);
        let parent: String = entry
            .get("ParentId")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .chars()
            .take(12)
            .collect();
        let size: u64 = entry
            .get("Size")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0);
        let mut named: bool = false;
        if let Some(names) = entry.get("Names").and_then(serde_json::Value::as_array) {
            for name in names.iter().filter_map(serde_json::Value::as_str) {
                if let Some((repository, tag)) = name.rsplit_once(':')
                    && !tag.contains('/')
                {
                    images.push(Image {
                        id: id.clone(),
                        repository: repository.to_string(),
                        tag: tag.to_string(),
                        created,
                        parent: parent.clone(),
                        size,
                    });
                    named = true;
                }
            }
        }
        if !named {
            images.push(Image {
                id,
                repository: String::from("<none>"),
                tag: String::from("<none>"),
                created,
                parent,
                size,
            });
        }
    }
    return Ok(images);
}

/// What:
/// `pub fn parse_volumes(text: &str) -> Result<Vec<Volume>, String>` reads `podman volume ls --format json`.
/// Why:
/// The creation time is an RFC 3339 string with an offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseVolumes(text: string): Volume[]
/// ```
pub fn parse_volumes(text: &str) -> Result<Vec<Volume>, String> {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => return Err(error.to_string()),
    };
    let Some(list) = value.as_array() else {
        return Err(String::from("the volume list is not an array"));
    };
    let mut volumes: Vec<Volume> = Vec::new();
    for entry in list {
        let name: String = entry
            .get("Name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string();
        let created: i64 = match entry
            .get("CreatedAt")
            .and_then(serde_json::Value::as_str)
            .and_then(parse_rfc3339_millis)
        {
            Some(millis) => millis / 1_000,
            None => i64::MAX,
        };
        if !name.is_empty() {
            volumes.push(Volume {
                name,
                created,
            });
        }
    }
    return Ok(volumes);
}
