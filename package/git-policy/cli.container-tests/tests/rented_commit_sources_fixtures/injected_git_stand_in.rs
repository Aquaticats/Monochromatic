//! The scripted stand-in Git used by the injected-Git fixture cases.

use git_policy_cli_container_tests::rented_commit_git_query::GitQueries;
use git_policy_cli_container_tests::rented_commit_git_query::GitQueryOutcome;
use serde_json::Value;

use super::fixture_files_environment_and_programs::strings;

/// One scripted answer of the stand-in Git.
struct ScriptedAnswer {
    args: Vec<String>,
    status: i32,
    stdout: String,
}

/// A stand-in Git that answers exactly the commands a fixture names.
pub struct ScriptedGit {
    root: String,
    answers: Vec<ScriptedAnswer>,
}

impl ScriptedGit {
    /// Build a stand-in Git from one fixture case input.
    pub fn from_input(input: &Value) -> Self {
        let root: String = input["root"].as_str().expect("root").to_string();
        let entries: &Vec<Value> = input["answers"].as_array().expect("answers array");
        let mut answers: Vec<ScriptedAnswer> = Vec::new();
        for entry in entries {
            let status: i64 = entry["status"].as_i64().expect("status");
            answers.push(ScriptedAnswer {
                args: strings(&entry["args"]),
                status: i32::try_from(status).expect("status fits i32"),
                stdout: entry["stdout"].as_str().expect("stdout").to_string(),
            });
        }
        return Self {
            root,
            answers,
        };
    }
}

impl GitQueries for ScriptedGit {
    fn query(
        &self,
        root: &str,
        args: &[&str],
    ) -> GitQueryOutcome {
        assert_eq!(root, self.root.as_str(), "query root matches fixture");
        let mut words: Vec<String> = Vec::new();
        for word in args {
            words.push((*word).to_string());
        }
        for answer in &self.answers {
            if answer.args == words {
                return GitQueryOutcome {
                    status: answer.status,
                    stdout: answer.stdout.clone(),
                };
            }
        }
        panic!("no scripted answer for git words {words:?}");
    }
}
