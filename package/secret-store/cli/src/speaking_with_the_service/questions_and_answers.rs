//! What:
//! Everything that can be asked and answered.
//! Why:
//! There is no question that gives out all secrets,
//! and none that shows one to a person.
//! A person who wants to see one does that as the administrator,
//! without the service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Question = { ask: 'for-this-shell' } | { ask: 'for-a-program'; path: string } | { ask: 'status' };
//! ```

/// What:
/// The promises of a type that it can be written and read.
/// `#[derive(...)]` above a type writes the code for both while the program is built.
/// Why:
/// The messages are JSON on the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify and JSON.parse.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
/// What the command asks.
/// `tag` puts the kind into a field called `ask`.
/// Why:
/// None of them says who is asking.
/// The service finds that out from Linux,
/// because a program could lie about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Question = { ask: 'for-this-shell' } | { ask: 'for-a-program'; path: string } | { ask: 'status' };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    tag = "ask",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Question {
    /// Which stand-ins does the process that asks get?
    /// It becomes the shell right afterwards.
    /// The empty brackets are needed:
    /// without them the library would not notice an unknown part.
    ForThisShell {},
    /// What does this program get,
    /// which the command is about to start?
    ForAProgram {
        /// The full path of the program.
        path: String,
    },
    /// How is the service doing?
    Status {},
}

/// What:
/// One variable for a program.
/// Why:
/// The order stays the same as in the rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Variable = { name: string; value: string };
/// ```
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Variable {
    /// What it is called.
    pub name: String,
    /// A stand-in or a real value.
    pub value: String,
}

/// What:
/// Shows a variable in tests and logs without its value.
/// Why:
/// The value can be a real secret.
/// The usual `derive(Debug)` would print it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString() { return `${this.name}=(not shown)`; }
/// ```
impl std::fmt::Debug for Variable {
    /// Writes the name only.
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return write!(out, "{}=(not shown)", self.name);
    }
}

/// What:
/// What the service answers.
/// Why:
/// Each question has one kind of good answer,
/// and `Refused` fits all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { answer: 'shell'; variables: Variable[]; goBetween: string } | /* ... */ { answer: 'refused'; why: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    tag = "answer",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Answer {
    /// For a shell.
    Shell {
        /// The stand-ins.
        variables: Vec<Variable>,
        /// Where programs send their connections,
        /// such as `127.0.0.1:41234`.
        go_between: String,
    },
    /// For a program that the rules say nothing special about.
    /// It keeps its stand-ins,
    /// and its connections are led to the service.
    Nothing {
        /// Where the connections are led to.
        go_between: String,
        /// Where packets of HTTP/3 are led to.
        for_http3: String,
    },
    /// For a program that gets real values and can only reach certain sites.
    RealValuesWithLimits {
        /// The real values.
        variables: Vec<Variable>,
        /// Patterns for the sites.
        only_to: Vec<String>,
    },
    /// For a program that gets real values and can reach everything.
    RealValuesWithoutLimits {
        /// The real values.
        variables: Vec<Variable>,
    },
    /// About the service itself.
    Status {
        /// Which version of this program it is.
        version: String,
        /// The secrets that shells get stand-ins for.
        stand_ins: Vec<String>,
    },
    /// The answer is no.
    Refused {
        /// Why,
        /// in words for a person.
        why: String,
    },
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // questions_and_answers.unit.test.ts
/// ```
#[cfg(test)]
#[path = "questions_and_answers_tests.rs"]
mod tests;
