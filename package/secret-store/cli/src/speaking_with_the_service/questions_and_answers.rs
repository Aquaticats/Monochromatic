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
/// A text that is hidden from logs.
/// Why:
/// App passwords and real values are on their way between the command and the service.
/// Printing a message for a log must not show them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Hidden { toString() { return '(not shown)'; } }
/// ```
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Hidden(
    /// The text itself.
    pub String,
);

/// What:
/// Shows that there is a text and not which.
/// Why:
/// The usual `derive(Debug)` would print it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString() { return '(not shown)'; }
/// ```
impl std::fmt::Debug for Hidden {
    /// Writes the same words for every text.
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return out.write_str("(not shown)");
    }
}

/// What:
/// What an app asks for,
/// as the installed command passes it on.
/// Why:
/// The command found out itself which program and label it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppRequest = { secret: string; appPassword: string; password: string; program: string; label?: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppRequest {
    /// The name of the secret.
    pub secret: String,
    /// The name of the app password.
    pub app_password: String,
    /// The app password itself.
    pub password: Hidden,
    /// The full path of the program that asks.
    pub program: String,
    /// The label that AppArmor or SELinux gave it.
    pub label: Option<String>,
}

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
/// type Question = { ask: 'for-this-shell'; process?: number; folder: string } | { ask: 'for-a-program'; path: string; folder: string } | { ask: 'status' };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(
    tag = "ask",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Question {
    /// Which stand-ins does a shell get?
    ForThisShell {
        /// The number of the shell,
        /// if it is not the process that asks and becomes a shell right afterwards.
        process: Option<u32>,
        /// The folder it is in.
        folder: String,
    },
    /// What does this program get,
    /// which the command is about to start?
    ForAProgram {
        /// The full path of the program.
        path: String,
        /// The folder it is started in.
        folder: String,
    },
    /// May this app have this secret for its app password?
    ForAnApp(
        /// Everything that is checked.
        AppRequest,
    ),
    /// How is the service doing?
    /// The empty brackets are needed:
    /// without them the library would not notice an unknown part.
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
        /// Where SSH programs ask for signatures,
        /// if the rules name a key for SSH.
        for_ssh: Option<String>,
        /// Where programs send their connections,
        /// such as `127.0.0.1:41234`.
        go_between: String,
        /// Whether another folder can mean another answer.
        by_folder: bool,
        /// The programs that need `secret run`,
        /// each by its full path.
        programs: Vec<String>,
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
    /// The one secret that an app asked for.
    OneValue {
        /// Its real value.
        value: Hidden,
    },
    /// About the service itself.
    Status {
        /// Which version of this program it is.
        version: String,
        /// The secrets that shells get stand-ins for.
        stand_ins: Vec<String>,
        /// The master keys that could be opened.
        master_keys: Vec<String>,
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
