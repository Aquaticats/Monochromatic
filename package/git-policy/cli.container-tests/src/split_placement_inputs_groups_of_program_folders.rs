//! What:
//!  The group each target folder of the program stands under,
//!  read from the plan's own group map.
//! Why:
//!  The plan's sentence is one level of groups:
//!  a program folder sits in a group folder one level deep,
//!  and an entry of one folder sits directly under the program's `src` by its own name.
//!  The map is a goal and never a status,
//!  and a folder the map does not name gets no group.
//!  The result keeps TypeScript's Map insertion order as pairs,
//!  because a later group setting an already named child updates its value in place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-groups-of-program-folders.ts
//! ```

/// Import the parsed JSON tree.
use crate::crate_loop_json_order::OrderedJson;
/// Import the guard that reads one member of a JSON object.
///
/// What:
///     `member_of` answers one named member of a parsed JSON object;
///     its sibling indexing the tree would lose the object check.
/// Why:
///     the group map is read from the plan JSON's own members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const groups = plan['groups'] as Record<string, unknown>;
/// ```
use crate::split_placement_inputs_data_shapes::member_of;

//region Ordered map helpers

/// What:
///  Set one text entry in an insertion-ordered map represented as pairs.
/// Why:
///  TypeScript's `Map.set` updates an existing key's value without moving its position;
///  scanning the pairs keeps that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setText(map: [string, string][], key: string, value: string)
/// ```
fn set_text(
    pairs: &mut Vec<(String, String)>,
    key: String,
    value: String,
) {
    for (existing, held) in pairs.iter_mut() {
        if *existing == key {
            *held = value;
            return;
        }
    }
    pairs.push((key, value));
}

/// What:
///  Set one list entry in an insertion-ordered map represented as pairs.
/// Why:
///  The group list map needs the same update-in-place rule as the text map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setList(map: [string, string[]][], key: string, value: string[])
/// ```
fn set_list(
    pairs: &mut Vec<(String, Vec<String>)>,
    key: String,
    value: Vec<String>,
) {
    for (existing, held) in pairs.iter_mut() {
        if *existing == key {
            *held = value;
            return;
        }
    }
    pairs.push((key, value));
}

/// What:
///  The text value of one key in an insertion-ordered pair map.
/// Why:
///  Group entries map a working name to the folder it becomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookupText(entries: [string, string][], key: string): string | undefined
/// ```
fn lookup_text(
    pairs: &[(String, String)],
    key: &str,
) -> Option<String> {
    for (existing, value) in pairs {
        if existing == key {
            return Some(value.clone());
        }
    }
    return None;
}

/// What:
///  Whether an insertion-ordered pair map already holds a key.
/// Why:
///  Entries whose value is already a group key keep the group's value instead of being reset to empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasKey(entries: [string, string][], key: string): boolean
/// ```
fn has_key(
    pairs: &[(String, String)],
    key: &str,
) -> bool {
    return pairs.iter().any(|(existing, _)| return existing == key);
}

//endregion Ordered map helpers

//region Reading the plan's members

/// What:
///  The text entries of one object member,
///  ignoring entries whose value is not a string.
/// Why:
///  The plan's `entries` map names the folder each working name becomes;
///  malformed entries are skipped as `textsOf` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textsOf({ holder, name }): ReadonlyMap<string, string> {
///   const { member } = memberOf({ holder, name });
///   const texts = new Map();
///   if (member === undefined) return texts;
///   for (const [key, value] of Object.entries(member)) {
///     if (typeof value !== 'string') continue;
///     texts.set(key, value);
///   }
///   return texts;
/// }
/// ```
fn texts_of(
    holder: &OrderedJson,
    name: &str,
) -> Vec<(String, String)> {
    // The entries found so far.
    let mut texts: Vec<(String, String)> = Vec::new();
    let member: &OrderedJson = match member_of(holder, name) {
        Some(found) => found,
        None => return texts,
    };
    for (key, value) in OrderedJson::entries_of(member) {
        let text = match value.as_str() {
            Some(found) => found.to_string(),
            None => continue,
        };
        set_text(&mut texts, key, text);
    }
    return texts;
}

/// What:
///  The list entries of one object member,
///  keeping only the string items of each array value.
/// Why:
///  The plan's `groups` map lists the child folder names of each group;
///  non-arrays are skipped and non-string children are filtered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listsOf({ holder, name }): ReadonlyMap<string, readonly string[]> {
///   const { member } = memberOf({ holder, name });
///   const lists = new Map();
///   if (member === undefined) return lists;
///   for (const [key, value] of Object.entries(member)) {
///     if (!Array.isArray(value)) continue;
///     lists.set(key, value.filter((entry) => typeof entry === 'string'));
///   }
///   return lists;
/// }
/// ```
fn lists_of(
    holder: &OrderedJson,
    name: &str,
) -> Vec<(String, Vec<String>)> {
    // The lists found so far.
    let mut lists: Vec<(String, Vec<String>)> = Vec::new();
    let member: &OrderedJson = match member_of(holder, name) {
        Some(found) => found,
        None => return lists,
    };
    for (key, value) in OrderedJson::entries_of(member) {
        let items = match value {
            OrderedJson::Array(found) => found,
            _ => continue,
        };
        // Only string children name folders a group holds.
        let mut children: Vec<String> = Vec::new();
        for item in items {
            if let Some(text) = item.as_str() {
                children.push(text.to_string());
            }
        }
        set_list(&mut lists, key, children);
    }
    return lists;
}

//endregion Reading the plan's members

/// What:
///  The group each target folder of the program stands under,
///  and the empty text for a folder the data puts directly under `src`.
/// Why:
///  A group of one child is the one-folder entry the plan gives no group folder,
///  so its child stands directly under `src`.
///  A group of two or more children becomes that group folder,
///  and the group's working name is read through `entries` for the folder it becomes.
///  An entry whose folder no group names stands directly under `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupsOfProgramFolders({ data }): ReadonlyMap<string, string> {
///   const groups = new Map<string, string>();
///   const { member: adopted } = memberOf({ holder: data, name: 'after_adopted_crates' });
///   if (adopted === undefined) return groups;
///   const { member: programGroups } = memberOf({ holder: adopted, name: 'program_groups' });
///   if (programGroups === undefined) return groups;
///   const entries = textsOf({ holder: programGroups, name: 'entries' });
///   for (const [group, children] of listsOf({ holder: programGroups, name: 'groups' })) {
///     const [only] = children;
///     if (only === undefined) continue;
///     if (children.length === 1) { groups.set(only, ''); continue; }
///     const folder = entries.get(group) ?? group;
///     for (const child of children) groups.set(child, folder);
///   }
///   for (const folder of entries.values()) {
///     if (!groups.has(folder)) groups.set(folder, '');
///   }
///   return groups;
/// }
/// ```
pub fn groups_of_program_folders(data: &OrderedJson) -> Vec<(String, String)> {
    // The group each folder stands under, as the data names it.
    let mut groups: Vec<(String, String)> = Vec::new();
    // The plan's section about the adopted crates.
    let adopted: &OrderedJson = match member_of(data, "after_adopted_crates") {
        Some(found) => found,
        None => return groups,
    };
    // The group map itself.
    let program_groups: &OrderedJson = match member_of(adopted, "program_groups") {
        Some(found) => found,
        None => return groups,
    };
    // The folder each entry's working name becomes.
    let entries: Vec<(String, String)> = texts_of(program_groups, "entries");
    for (group, children) in lists_of(program_groups, "groups") {
        // A group with no child names no folder.
        let only: &String = match children.first() {
            Some(found) => found,
            None => continue,
        };
        if children.len() == 1 {
            set_text(&mut groups, only.clone(), String::new());
            continue;
        }
        // The folder the group's own entry becomes, or the group name itself.
        let folder: String = match lookup_text(&entries, group.as_str()) {
            Some(found) => found,
            None => group.clone(),
        };
        for child in children {
            set_text(&mut groups, child, folder.clone());
        }
    }
    // An entry not already named as a group child stands directly under src.
    for (_, folder) in &entries {
        if !has_key(&groups, folder.as_str()) {
            set_text(&mut groups, folder.clone(), String::new());
        }
    }
    return groups;
}
