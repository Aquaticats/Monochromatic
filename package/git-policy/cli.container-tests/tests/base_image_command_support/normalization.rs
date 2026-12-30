//! Normalization matching the base image command fixture README.

use serde_json::Value;
use std::path::Path;

const CACHYOS_IMAGES: [&str; 3] = [
    "docker.io/cachyos/cachyos-v4:latest",
    "docker.io/cachyos/cachyos-v3:latest",
    "docker.io/cachyos/cachyos:latest",
];
const RESOLVER_REASONS: [&str; 4] = [
    "the loader reports x86-64-v4 (supported, searched)",
    "the loader reports x86-64-v3 (supported, searched) and not x86-64-v4",
    "the loader lists x86-64 levels but reports neither v4 nor v3 as supported and searched",
    "the loader printed no x86-64 level lines",
];

pub fn normalize_argument(
    argument: &str,
    repo: &Path,
) -> String {
    if argument.contains("monochromatic-git-policy-cli-base-") {
        let marker: &str = "monochromatic-git-policy-cli-base-";
        let position: usize = argument.find(marker).expect("marker was found");
        let suffix_start: usize = position + marker.len();
        let suffix_length: usize = argument[suffix_start..]
            .bytes()
            .take_while(|byte| return byte.is_ascii_alphanumeric())
            .count();
        let suffix_end: usize = suffix_start + suffix_length;
        return format!("<build-context>{}", &argument[suffix_end..]);
    }
    let repo_text: String = repo.to_string_lossy().into_owned();
    let mut text: String = argument.replace(repo_text.as_str(), "<repo>");
    for image in CACHYOS_IMAGES {
        text = text.replace(image, "<cachyos-image>");
    }
    return text;
}

pub fn normalize_text(
    text: &str,
    repo: &Path,
    case_root: &Path,
) -> String {
    let repo_text: String = repo.to_string_lossy().into_owned();
    let case_text: String = case_root.to_string_lossy().into_owned();
    let mut result: String = text.replace(repo_text.as_str(), "<repo>");
    result = result.replace(case_text.as_str(), "<case-root>");
    result = replace_evidence_paths(result.as_str());
    for image in CACHYOS_IMAGES {
        result = result.replace(image, "<cachyos-image>");
    }
    for reason in RESOLVER_REASONS {
        result = result.replace(reason, "<resolver-reason>");
    }
    return result;
}

pub fn normalize_value(
    value: &Value,
    repo: &Path,
    case_root: &Path,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_text(text.as_str(), repo, case_root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, repo, case_root))
                .collect(),
        ),
        Value::Object(map) => {
            let mut result: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, item) in map {
                result.insert(key.clone(), normalize_value(item, repo, case_root));
            }
            Value::Object(result)
        }
        other => other.clone(),
    };
}

fn replace_evidence_paths(text: &str) -> String {
    let marker: &str = "git-image-";
    let mut result: String = String::new();
    let mut cursor: usize = 0;
    while let Some(relative) = text[cursor..].find(marker) {
        let marker_at: usize = cursor + relative;
        let start: usize = text[..marker_at]
            .rfind(|character: char| return character.is_whitespace())
            .map(|index| return index + 1)
            .unwrap_or(0);
        let end: usize = text[marker_at..]
            .find(|character: char| return character.is_whitespace())
            .map(|index| return marker_at + index)
            .unwrap_or(text.len());
        result.push_str(&text[cursor..start]);
        result.push_str("<evidence>");
        cursor = end;
        let _skipped: &str = &text[marker_at..end];
    }
    result.push_str(&text[cursor..]);
    return result;
}
