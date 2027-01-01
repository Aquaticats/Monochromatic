//! What:
//!  The folder identifiers,
//!  the tolerant group-data reader and the uses between two folders.
//! Why:
//!  A target folder is written `crate/folder`,
//!  group rows may spell a folder's group directly or under one of three member names,
//!  and a pair's two directions are read once for every pair record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-folders.ts
//! ```

/// Import the order-preserving JSON tree.
use crate::crate_loop_json_order::OrderedJson;
/// Import the use record shared with the graph steps.
use crate::crate_loop_use_shapes::Use;

/// What:
///  `GROUP_MEMBER_NAMES` are the three member names a group row may carry its group text under
///  (`group`,
///  `the group`,
///  `in the group`).
/// Why:
///  `groups_in` accepts any of these spellings when the row itself holds no plain text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GROUP_MEMBER_NAMES = ['group', 'the group', 'in the group'];
/// ```
const GROUP_MEMBER_NAMES: [&str; 3] = ["group", "the group", "in the group"];
/// What:
///  `TARGET_FOLDERS_MEMBER` is the member name under which rows name each target folder and its shelf.
/// Why:
///  `groups_in` reads that member first,
///  so a row there gives a folder's group without walking nested objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TARGET_FOLDERS_MEMBER = 'target_folders';
/// ```
const TARGET_FOLDERS_MEMBER: &str = "target_folders";
/// What:
///  `THE_SHELF_MEMBER` is the member name in one target-folder row that holds the shelf it stands under,
///  which is its group.
/// Why:
///  `groups_in` reads each row's shelf text as the folder's group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SHELF_MEMBER = 'stands_under';
/// ```
const THE_SHELF_MEMBER: &str = "stands_under";

/// The folder of one file after the move,
/// written `crate/folder`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// folderIdOf({ crate, folder });
/// ```
pub fn folder_id_of(
    crate_name: &str,
    folder: &str,
) -> String {
    if folder.is_empty() {
        return crate_name.to_string();
    }
    return format!("{crate_name}/{folder}");
}

/// The crate a folder id names,
/// which is its first segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// crateOfFolder({ folder });
/// ```
pub fn crate_of_folder(folder: &str) -> String {
    let cut: usize = match folder.find('/') {
        Some(index) => index,
        None => return folder.to_string(),
    };
    return folder[..cut].to_string();
}

/// What:
///  set the value of `key` in an ordered key-value list,
///  replacing the held value or appending a new pair at the end.
/// Why:
///  `groups_in` keeps first-seen folder order like a JavaScript `Map`,
///  while a later spelling of the same folder overwrites the earlier group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// groups.set(key, value);
/// ```
fn set_group(
    groups: &mut Vec<(String, String)>,
    key: String,
    value: String,
) {
    for (existing, held) in groups.iter_mut() {
        if *existing == key {
            *held = value;
            return;
        }
    }
    groups.push((key, value));
}

/// What:
///  find the first member of an ordered JSON object whose key equals one of `names`,
///  and answer its value.
/// Why:
///  `groups_in` reads `target_folders`,
///  `stands_under` and the three group spellings through one lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.entries(value).find(([k]) => names.includes(k))?.[1];
/// ```
fn member_named<'value>(
    value: &'value OrderedJson,
    names: &[&str],
) -> Option<&'value OrderedJson> {
    for (key, held) in value.members() {
        for name in names {
            if key == name {
                return Some(held);
            }
        }
    }
    return None;
}

/// Read the group of each target folder from the data's parsed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// groupsIn({ written });
/// ```
pub fn groups_in(written: &OrderedJson) -> Vec<(String, String)> {
    let mut groups: Vec<(String, String)> = Vec::new();
    if let Some(target_folders) = member_named(written, &[TARGET_FOLDERS_MEMBER]) {
        for (folder, row) in OrderedJson::entries_of(target_folders) {
            if let Some(shelf) = member_named(&row, &[THE_SHELF_MEMBER])
                && let Some(text) = shelf.as_str()
            {
                set_group(&mut groups, folder, text.to_string());
            }
        }
        return groups;
    }
    let mut pending: Vec<OrderedJson> = vec![written.clone()];
    let mut at: usize = 0;
    while at < pending.len() {
        let one: OrderedJson = pending[at].clone();
        at += 1;
        for (name, value) in OrderedJson::entries_of(&one) {
            if let Some(text) = value.as_str() {
                set_group(&mut groups, name, text.to_string());
                continue;
            }
            if let Some(named) = member_named(&value, &GROUP_MEMBER_NAMES)
                && let Some(text) = named.as_str()
            {
                set_group(&mut groups, name, text.to_string());
                continue;
            }
            pending.push(value);
        }
    }
    return groups;
}

/// The group one folder id stands in,
/// under any accepted spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// groupOf({ groups, folder });
/// ```
pub fn group_of(
    groups: &[(String, String)],
    folder: &str,
) -> Option<String> {
    let bare: &str = match folder.find('/') {
        Some(index) => &folder[index + 1..],
        None => folder,
    };
    for (key, value) in groups {
        if key == folder {
            return Some(value.clone());
        }
    }
    for (key, value) in groups {
        if key == bare {
            return Some(value.clone());
        }
    }
    let prefixed: String = format!("cli/{bare}");
    for (key, value) in groups {
        if *key == prefixed {
            return Some(value.clone());
        }
    }
    return None;
}

/// The uses between two folders in each direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// usesBetween({ uses, folderOfFile, pair });
/// ```
pub fn uses_between(
    uses: &[Use],
    folder_of_file: &std::collections::BTreeMap<String, String>,
    pair: &(String, String),
) -> (Vec<Use>, Vec<Use>) {
    let mut first_to_second: Vec<Use> = Vec::new();
    let mut second_to_first: Vec<Use> = Vec::new();
    for use_item in uses {
        let from: Option<&String> = folder_of_file.get(&use_item.from);
        let to: Option<&String> = folder_of_file.get(&use_item.to);
        if (from == Some(&pair.0)) && (to == Some(&pair.1)) {
            first_to_second.push(use_item.clone());
            continue;
        }
        if (from == Some(&pair.1)) && (to == Some(&pair.0)) {
            second_to_first.push(use_item.clone());
        }
    }
    return (first_to_second, second_to_first);
}
