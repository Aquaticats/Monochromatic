//! What:
//!  The named facts one audit record carries beside the fields every record has,
//!  as the JSON object appended to its line.
//! Why:
//!  A record about a form that is only recorded,
//!  or about an exemption the environment chose,
//!  has to name what the decision saw (a worktree,
//!  a branch,
//!  the variable that exempted it),
//!  and a typed pair keeps the line valid JSON without a second reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recordAudit({ ..., facts: [{ kind: 'flag', name: 'force', value: true }] })
//! ```

/// Quoting one JSON string,
///  as every other field of the line is quoted.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;

/// What:
///  One nested Git repository a command deleted:
///  its path below the worktree,
///  and the references Git listed for it or the reason it could not list them.
/// Why:
///   The audit line names what went,
///  which is its path and the tips of its branches,
///  and a repository whose references could not be read is named with that fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NestedRepositoryAudit = { path: string; refs: [string, string][] | string; why?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NestedRepositoryAudit {
    /// The repository's path below the worktree.
    pub path: String,
    /// The references and their tips,
    ///  or the reason they could not be read.
    pub refs: Result<Vec<(String, String)>, String>,
}

/// What:
///  One named fact a record carries beside the fields every record has.
///  An `enum` is a closed set of named alternatives.
/// Why:
///   A record about a form that is only recorded,
///  or about an exemption the environment chose,
///  has to name what the decision saw (a worktree,
///  a branch,
///  the variable that exempted it),
/// and a typed pair keeps the line valid JSON without a second reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AuditFact = { kind: 'text'; name: string; value: string } | { kind: 'flag'; name: string; value: boolean }
///   | { kind: 'nestedRepositories'; value: NestedRepositoryAudit[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AuditFact {
    /// Text the decision read,
    ///  such as a path,
    ///  a branch name or a variable name.
    Text(&'static str, String),
    /// A yes-or-no answer,
    ///  written as JSON `true` or `false`.
    Flag(&'static str, bool),
    /// The nested repositories a forced clean deleted,
    ///  each with its path and branch tips.
    NestedRepositories(Vec<NestedRepositoryAudit>),
}

impl AuditFact {
    /// The field's name.
    pub fn name(&self) -> &'static str {
        match self {
            AuditFact::Text(name, _) | AuditFact::Flag(name, _) => return name,
            AuditFact::NestedRepositories(_) => return "nestedRepositories",
        }
    }

    /// The field's value as JSON.
    pub fn json(&self) -> String {
        match self {
            AuditFact::Text(_, value) => return quote(value),
            AuditFact::Flag(_, value) => {
                return String::from(if *value { "true" } else { "false" });
            }
            AuditFact::NestedRepositories(repositories) => {
                let mut rendered: Vec<String> = Vec::with_capacity(repositories.len());
                for repository in repositories {
                    rendered.push(nested_repository_json(repository));
                }
                return format!("[{}]", rendered.join(","));
            }
        }
    }
}

/// What:
///  One nested repository as the JSON object the audit line carries.
/// Why:
///   The keys are the ones the worktree removal's own record uses:
///  `path`,
///  `ref` and `object` for each tip,
///  and `refs` with `why` when they could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nestedRepositoryJson(repository: NestedRepositoryAudit): string;
/// ```
fn nested_repository_json(repository: &NestedRepositoryAudit) -> String {
    let path: String = quote(repository.path.as_str());
    return match &repository.refs {
        Ok(refs) => {
            let mut listed: Vec<String> = Vec::with_capacity(refs.len());
            for (name, object) in refs {
                listed.push(format!(
                    "{{\"ref\":{},\"object\":{}}}",
                    quote(name.as_str()),
                    quote(object.as_str())
                ));
            }
            format!("{{\"path\":{path},\"refs\":[{}]}}", listed.join(","))
        }
        Err(why) => format!(
            "{{\"path\":{path},\"refs\":\"cannot be read\",\"why\":{}}}",
            quote(why.as_str())
        ),
    };
}

/// What:
///  The named facts of one record as a JSON object,
/// or empty text when it has none.
/// Why:
///   The object is additive:
///  a reader that ignores unknown fields is unaffected,
/// and the line stays one valid JSON record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = facts.length === 0 ? '' : `,"facts":{${facts.map(f => `"${f.name()}":${f.json()}`).join(',')}}`;
/// ```
pub fn facts_object(facts: &[AuditFact]) -> String {
    if facts.is_empty() {
        return String::new();
    }
    let mut rendered: Vec<String> = Vec::with_capacity(facts.len());
    for fact in facts {
        rendered.push(format!("{}:{}", quote(fact.name()), fact.json()));
    }
    return format!(",\"facts\":{{{}}}", rendered.join(","));
}
