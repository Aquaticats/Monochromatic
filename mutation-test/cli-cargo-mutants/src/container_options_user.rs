//! What:
//!  Build the Podman user-namespace argument that maps the container image user onto the host user.
//! Why:
//!  Files written into a bind mount belong to the host user without podman unshare,
//!  and a named image user cannot be mapped without looking inside the image.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { keepIdArguments } from './container-user.ts';
//! ```

/// What:
///  `is_decimal` accepts one or more ASCII digits and nothing else.
/// Why:
///  Only numeric image users and groups can become keep-id numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDecimal(part: string): boolean;
/// ```
fn is_decimal(part: &str) -> bool {
    if part.is_empty() {
        return false;
    }
    for character in part.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// What:
///  `keep_id_arguments` builds the keep-id option from `podman image inspect` user text.
/// Why:
///  Numeric image users keep their numbers while root images map the host user onto root,
///  and named users add no option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepIdArguments(imageUser: string): readonly string[];
/// ```
pub fn keep_id_arguments(image_user: &str) -> Vec<String> {
    let trimmed: &str = image_user.trim();
    let mut parts: Vec<&str> = Vec::<&str>::new();
    for part in trimmed.split(':') {
        parts.push(part);
    }
    let user: &str = parts[0];
    let group: &str = if parts.len() >= 2 { parts[1] } else { "0" };
    let has_extra: bool = parts.len() > 2;
    let user_is_numeric: bool = user.is_empty() || is_decimal(user);
    let numeric: bool = user_is_numeric && is_decimal(group) && !has_extra;
    if !numeric {
        return Vec::new();
    }
    let uid: &str = if user.is_empty() { "0" } else { user };
    return vec![format!("--userns=keep-id:uid={uid},gid={group}")];
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "container_options_user_tests.rs"]
mod tests;
