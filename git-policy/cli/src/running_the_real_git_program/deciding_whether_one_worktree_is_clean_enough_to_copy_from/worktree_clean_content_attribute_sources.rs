//! What:
//!  The environment and the attribute files a content check reads:
//! where the system and global attributes files are,
//! what `.gitattributes` lines convert content,
//! and which macros lead to such attributes.
//! Why:
//!  Git rewrites a file's bytes on the way into the index when an attribute converts it,
//! so a file can be proven equal to its committed bytes only when no attribute that applies to it converts anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const environment = ConversionEnvironment.fromVariables(variables);
//! const macros = convertingMacros(files); // names of macros that lead to a converting attribute
//! ```

use crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::configuration_scopes_scan::ScopeEnvironment;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::turning_the_text_of_a_git_settings_file_into_entries::repo_read_config_text::parse_bool;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_attributes::{
    AttributeLine,
    CONVERTING_ATTRIBUTES,
    attribute_name,
};
use std::collections::{
    HashMap,
    HashSet,
    VecDeque,
};
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

/// Where Git reads the system attributes file from,
/// as far as it can be established.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SystemAttributes {
    /// `GIT_ATTR_NOSYSTEM` turns the file off.
    Disabled,
    /// The file the executable reads,
    /// at its own prefix.
    File(PathBuf),
    /// The location,
    /// or the variable's value,
    /// could not be established without running Git.
    Unknown,
}

/// What:
///  The environment facts the content decision depends on:
/// the configuration files Git reads and the system attributes file.
/// Why:
///   A control injects both,
/// so a decision never depends on the machine it runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConversionEnvironment = { scope: ScopeEnvironment; systemAttributes: 'disabled' | { file: string } | 'unknown'; alternateAttributeSource?: string };
/// ```
#[derive(Clone, Debug)]
pub struct ConversionEnvironment {
    /// Which system and global configuration files Git reads.
    pub scope: ScopeEnvironment,
    /// Where the system attributes file is.
    pub system_attributes: SystemAttributes,
    /// Why Git would take its attributes from a tree instead of the worktree files read here (`GIT_ATTR_SOURCE`,
    /// `--attr-source`,
    ///  `attr.tree`),
    /// when it would;
    /// the content shortcut is then refused.
    pub alternate_attribute_source: Option<String>,
    /// The variables the facts were read from,
    /// which the configuration listing reads its `GIT_CONFIG_COUNT` entries from too,
    /// so one environment decides every fact;
    /// empty for a stand-in that names none.
    pub variables: Vec<(OsString, OsString)>,
}

impl ConversionEnvironment {
    /// What:
    ///  The facts of an environment given as variables,
    /// and the paths of the two system files the caller learned from the Git those variables name:
    ///  the configuration file and the attributes file.
    /// Why:
    ///   A builder that asked would start Git inside the job that makes the content decision,
    /// which is what the two call changes remove;
    /// the caller asks before it builds this value and hands nothing where no file is read.
    ///  Without a forward target nothing can be learned,
    /// so the system files are unknown and the content decision refuses,
    ///  as before.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const environment = ConversionEnvironment.fromVariables(variables, systemDefaultFor(variables), systemAttributesDefaultFor(variables));
    /// ```
    pub fn from_variables(
        variables: &[(OsString, OsString)],
        system_default: Option<PathBuf>,
        system_attributes: Option<PathBuf>,
    ) -> ConversionEnvironment {
        let selected: Option<String> = if sets_variable(variables, "GIT_ATTR_SOURCE") {
            Some(String::from("GIT_ATTR_SOURCE is set"))
        } else {
            None
        };
        return ConversionEnvironment {
            scope: ScopeEnvironment::from_variables(variables, system_default),
            system_attributes: system_attributes_from(variables, system_attributes),
            alternate_attribute_source: selected,
            variables: variables.to_vec(),
        };
    }
}

/// What:
///  The configuration and attributes files the real Git this command forwards to reads,
/// for a decision about how Git would convert a file,
///  and the place the wrapper records what it learned about that Git in.
/// Why:
///   Git rewrites a file's bytes on the way into the index where an attribute converts them,
/// so a file is only proven unchanged under the attributes Git would apply.
/// The facts are learned from the forward-target variable,
/// which names the Git this command resolved itself,
/// never from the wrapper's own environment,
/// which does not carry it.
/// The variables are the ones a child of this context runs with:
/// this process's own with the context's overlay over them,
///  so an entry the caller named wins over the process's own.
/// A control names `XDG_CACHE_HOME` in its overlay (`test_support::isolated_overlay`),
///  and hands its work a folder of its fixture that way.
/// Without that,
///  the wrapper recorded `git-system-attributes-<digest>` under the person's home cache
///  (issue 6571).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = ConversionEnvironment.fromVariables({ ...process.env, ...overlay, [FORWARD_TARGET]: realGit });
/// ```
pub fn for_context(
    context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext
) -> ConversionEnvironment {
    // What: this process's own variables, less every one the context's overlay replaces.
    // Why: the merge a child's environment gets is this one (`environment_with_overlay`),
    //  so the facts below are the child's facts and not a mixture in which the process's own entry of a name the caller
    //  named also counts.
    let own: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let inherited: Vec<(OsString, OsString)> =
        crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay(
            own.as_slice(),
            context.overlay.as_slice(),
        );
    let variables: Vec<(OsString, OsString)> = crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::with_real_git(
        inherited.as_slice(),
        context.real_git.as_path(),
    );
    return ConversionEnvironment::from_variables(
        variables.as_slice(),
        crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::system_default_for(variables.as_slice()),
        crate::reading_what_git_saved_on_disk::asking_the_real_git_which_settings_files_it_reads::git_system_config::system_attributes_default_for(variables.as_slice()),
    );
}

/// What:
///  Whether the environment sets the variable `wanted`,
/// to any value.
/// Why:
///   Setting `GIT_ATTR_SOURCE` makes Git read attributes from a tree,
/// which the content check does not model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// variables.some(([name]) => name === wanted)
/// ```
fn sets_variable(
    variables: &[(OsString, OsString)],
    wanted: &str,
) -> bool {
    for (name, _value) in variables {
        if name == wanted {
            return true;
        }
    }
    return false;
}

/// What:
///  Where the system attributes file is for a Git started with `variables`,
///  given the path its caller learned from that Git.
/// Why:
///   `GIT_ATTR_NOSYSTEM` is read as Git reads a boolean environment variable (empty is false);
/// the file is where the executable says it is,
/// never derived from the system configuration path,
/// which `GIT_CONFIG_SYSTEM` moves alone.
///  A gate that says the file is read and a caller that learned nothing is `Unknown`,
/// which refuses rather than assumes a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemAttributesFrom(variables: [string, string][], learned?: string): SystemAttributes;
/// ```
pub fn system_attributes_from(
    variables: &[(OsString, OsString)],
    learned: Option<PathBuf>,
) -> SystemAttributes {
    // The last setting of the variable wins, so the search runs from the end.
    let mut switch: Option<&OsString> = None;
    for (name, value) in variables.iter().rev() {
        if name == "GIT_ATTR_NOSYSTEM" {
            switch = Some(value);
            break;
        }
    }
    let disabled: Option<bool> = match switch {
        None => Some(false),
        Some(value) if value.is_empty() => Some(false),
        Some(value) => parse_bool(Some(value.as_bytes())),
    };
    return match disabled {
        Some(true) => SystemAttributes::Disabled,
        Some(false) => learned.map_or(SystemAttributes::Unknown, SystemAttributes::File),
        None => SystemAttributes::Unknown,
    };
}

/// One attributes file as it was read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttributeFile {
    /// How the reason names the file.
    pub label: String,
    /// The directory of the file relative to the worktree root,
    /// `/` separated,
    /// empty for the root.
    pub base: Vec<u8>,
    /// Its lines.
    pub lines: Vec<AttributeLine>,
}

/// The attributes files that apply whatever the path is,
/// and the macros among them that set a converting attribute.
#[derive(Clone, Debug)]
pub struct FixedSources {
    /// The files,
    /// in no particular order:
    /// any of them may apply.
    pub files: Vec<AttributeFile>,
    /// Macro names that set a converting attribute,
    /// directly or through another macro.
    pub macros: HashSet<Vec<u8>>,
}

/// What:
///  Whether any line of an attributes file is quoted.
/// Why:
///   A quoted line's pattern and attributes are not modelled,
/// so the file may set anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lines.some((line) => line.quoted)
/// ```
pub fn has_quoted_line(lines: &[AttributeLine]) -> bool {
    for line in lines {
        if line.quoted {
            return true;
        }
    }
    return false;
}

/// What:
///  Every token of a line that sets an attribute converting content.
/// Why:
///   One converting token on a line that applies to the path makes the file's committed bytes unprovable by stat data,
/// and a line that sets two conversions must show both so a caller can refuse the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tokens.filter((token) => converts(token, macros))
/// ```
pub(crate) fn converting_tokens<'a>(
    tokens: &'a [Vec<u8>],
    macros: &HashSet<Vec<u8>>,
) -> Vec<&'a Vec<u8>> {
    // What: `Vec::new()` is an empty growable list.
    // Why:  the answer may hold no token at all.
    let mut found: Vec<&'a Vec<u8>> = Vec::new();
    for token in tokens {
        if converts(token.as_slice(), macros) {
            // What: `.push` appends the borrowed token.
            // Why:  the caller needs every converting token of this line.
            found.push(token);
        }
    }
    return found;
}

/// Whether a token or a macro name can change a file's bytes on the way into the index.
pub fn converts(
    token: &[u8],
    macros: &HashSet<Vec<u8>>,
) -> bool {
    let name: &[u8] = attribute_name(token);
    return CONVERTING_ATTRIBUTES.contains(&name) || macros.contains(name);
}

/// What:
///  The names of the macros that set a converting attribute,
/// directly or through other macros.
/// Why:
///   Reverse edges (attribute name to the macros that mention it) and a queue visit every definition once,
/// whatever the order of the lines,
/// so a long chain costs work in proportion to its length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function convertingMacros(files: AttributeFile[]): Set<string>;
/// ```
pub fn converting_macros(files: &[AttributeFile]) -> HashSet<Vec<u8>> {
    let mut mentioned_by: HashMap<Vec<u8>, Vec<Vec<u8>>> = HashMap::new();
    for file in files {
        for line in &file.lines {
            if !line.is_macro {
                continue;
            }
            for token in &line.tokens {
                mentioned_by
                    .entry(attribute_name(token.as_slice()).to_vec())
                    .or_default()
                    .push(line.subject.clone());
            }
        }
    }
    let mut known: HashSet<Vec<u8>> = HashSet::new();
    let mut queue: VecDeque<Vec<u8>> = CONVERTING_ATTRIBUTES
        .iter()
        .copied()
        .map(<[u8]>::to_vec)
        .collect();
    while let Some(name) = queue.pop_front() {
        for macro_name in mentioned_by.get(&name).into_iter().flatten() {
            if known.insert(macro_name.clone()) {
                queue.push_back(macro_name.clone());
            }
        }
    }
    return known;
}
