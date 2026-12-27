//! What:
//! The option table of podman 6.2.1 that this shadow reads to know which words are options and which are their
//! values,
//! for the global options and for the `run`,
//! `create` and `build` commands.
//! Why:
//! A word after an option that takes a value is that option's value and not a command or an image;
//! reading the table from the installed user's own version keeps the grammar tied to what Podman accepts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type OptionSpec = { canonical: string; arity: 'none' | 'value' | 'optional-value' };
//! export function optionOf(family: CommandFamily, spelling: string): OptionSpec | undefined
//! ```

/// The commands whose options this shadow reads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandFamily {
    /// `podman run`.
    Run,
    /// `podman create`.
    Create,
    /// `podman build`,
    /// `podman image build` and `podman buildx build`.
    Build,
}

/// What one option takes besides its own spelling.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OptionArity {
    /// Nothing;
    /// an attached `=value` is still accepted for a boolean flag.
    None,
    /// The next word or an attached `=value`.
    Value,
    /// Only an attached `=value`;
    /// the next word stays where it is.
    OptionalValue,
}

/// One option as the table knows it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OptionSpec {
    /// The long name this option is recorded under.
    pub canonical: &'static str,
    /// What the option takes besides its spelling.
    pub arity: OptionArity,
}

/// The table text,
/// read from Podman 6.2.1's own help output.
const TABLE_TEXT: &str = include_str!("options_of_podman_commands.txt");

/// The family name as the table text spells it.
fn family_name(family: CommandFamily) -> &'static str {
    return match family {
        CommandFamily::Run => "run",
        CommandFamily::Create => "create",
        CommandFamily::Build => "build",
    };
}

/// Reads one arity word from the table text.
fn arity_from(text: &str) -> Option<OptionArity> {
    return match text {
        "none" => Some(OptionArity::None),
        "value" => Some(OptionArity::Value),
        "optional-value" => Some(OptionArity::OptionalValue),
        _ => None,
    };
}

/// Looks one spelling up in one table section.
fn lookup_in(
    section: &str,
    spelling: &str,
) -> Option<OptionSpec> {
    for line in TABLE_TEXT.lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let mut fields = line.split('\t');
        let command: &str = fields.next()?;
        let word: &str = fields.next()?;
        let canonical: &str = fields.next()?;
        let arity_text: &str = fields.next()?;
        if command != section || word != spelling {
            continue;
        }
        let arity: OptionArity = match arity_from(arity_text) {
            Some(found) => found,
            None => continue,
        };
        return Some(OptionSpec {
            canonical,
            arity,
        });
    }
    return None;
}

/// What:
/// `pub fn global_option(spelling: &str) -> Option<OptionSpec>` answers what one spelling is among the options
/// every Podman command reads before its subcommand.
/// Why:
/// Finding the command word means skipping global options together with the values they take.
pub fn global_option(spelling: &str) -> Option<OptionSpec> {
    return lookup_in("global", spelling);
}

/// What:
/// `pub fn command_option(family: CommandFamily, spelling: &str) -> Option<OptionSpec>` answers what one spelling
/// is for one command,
/// falling back to a global option that Podman still reads after that command's word.
/// Why:
/// An option such as `--root` is a global one that Podman accepts after `build` or `run` too,
/// and a command option of the same spelling wins over it.
pub fn command_option(
    family: CommandFamily,
    spelling: &str,
) -> Option<OptionSpec> {
    let section: &str = family_name(family);
    if let Some(found) = lookup_in(section, spelling) {
        return Some(found);
    }
    return global_option(spelling);
}
