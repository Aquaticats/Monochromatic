//! What:
//! Variables whose values make Node.js,
//! Python,
//! Perl,
//! Ruby and Java run or load other code.
//! Why:
//! Each of those runtimes reads its own variables at startup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const LISTED: ListedName[] = [];
//! ```

/// Import the entry type and its makers.
use crate::names_with_extra_power::{
    Door,
    ListedName,
    exact,
    prefix,
};

/// What Node.js loads.
const NODE_LOAD: &str = "Node.js loads code or modules named by it";
/// What Python loads.
const PYTHON_LOAD: &str = "Python loads code or modules named by it";
/// What Perl loads.
const PERL_LOAD: &str = "Perl loads code or modules named by it";
/// What Ruby loads.
const RUBY_LOAD: &str = "Ruby loads code or modules named by it";
/// What Java runs.
const JAVA_RUNS: &str = "Java runs the agent or class named by it";

/// What:
/// Every name that can make Node.js,
/// Python,
/// Perl,
/// Ruby or Java run code.
/// Why:
/// The list comes from the manuals of those runtimes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LISTED: ListedName[] = [];
/// ```
pub const LISTED: &[ListedName] = &[
    exact("NODE_OPTIONS", NODE_LOAD, Door::Code),
    exact("NODE_PATH", NODE_LOAD, Door::Code),
    exact(
        "NODE_REPL_EXTERNAL_MODULE",
        "Node.js loads this module as its REPL",
        Door::Code,
    ),
    exact(
        "NODE_EXTRA_CA_CERTS",
        "Node.js trusts another certificate file",
        Door::Code,
    ),
    exact("PYTHONSTARTUP", PYTHON_LOAD, Door::Code),
    exact("PYTHONPATH", PYTHON_LOAD, Door::Code),
    exact("PYTHONHOME", PYTHON_LOAD, Door::Code),
    exact("PYTHONUSERBASE", PYTHON_LOAD, Door::Code),
    exact(
        "PYTHONBREAKPOINT",
        "Python calls the breakpoint named by it",
        Door::Code,
    ),
    exact(
        "PYTHONEXECUTABLE",
        "Python runs the program named by it for some tasks",
        Door::Code,
    ),
    exact(
        "PYTHONPLATLIBDIR",
        "Python looks for its library in another folder",
        Door::Code,
    ),
    exact(
        "PYTHONWARNINGS",
        "Python reads warning filters from it",
        Door::Code,
    ),
    prefix(
        "PYTHON",
        "Python reads a variable that can load code or modules",
        Door::Code,
    ),
    exact("PERL5OPT", PERL_LOAD, Door::Code),
    exact("PERL5LIB", PERL_LOAD, Door::Code),
    exact("PERLLIB", PERL_LOAD, Door::Code),
    exact("PERL5DB", "Perl loads this debugger module", Door::Code),
    exact(
        "PERL_MB_OPT",
        "Perl loads modules named by these options",
        Door::Code,
    ),
    exact(
        "PERL_MM_OPT",
        "Perl loads modules named by these options",
        Door::Code,
    ),
    prefix(
        "PERL",
        "Perl reads a variable that can load code or modules",
        Door::Code,
    ),
    exact("RUBYOPT", RUBY_LOAD, Door::Code),
    exact("RUBYLIB", RUBY_LOAD, Door::Code),
    exact("GEM_HOME", RUBY_LOAD, Door::Code),
    exact("GEM_PATH", RUBY_LOAD, Door::Code),
    exact(
        "BUNDLE_GEMFILE",
        "bundler reads dependencies from it and can load them",
        Door::Code,
    ),
    prefix(
        "RUBY",
        "Ruby reads a variable that can load code or modules",
        Door::Code,
    ),
    prefix(
        "BUNDLE_",
        "bundler reads a variable that changes what it loads",
        Door::Code,
    ),
    exact(
        "DOTNET_STARTUP_HOOKS",
        ".NET runs the startup hook assemblies named by it",
        Door::Code,
    ),
    exact("JAVA_TOOL_OPTIONS", JAVA_RUNS, Door::Code),
    exact("_JAVA_OPTIONS", JAVA_RUNS, Door::Code),
    exact("JDK_JAVA_OPTIONS", JAVA_RUNS, Door::Code),
    exact("CLASSPATH", JAVA_RUNS, Door::Code),
    exact(
        "MAVEN_OPTS",
        "Maven runs the JVM options and agents named by it",
        Door::Code,
    ),
    exact(
        "GRADLE_OPTS",
        "Gradle runs the JVM options and agents named by it",
        Door::Code,
    ),
    exact(
        "ANT_OPTS",
        "Ant runs the JVM options and agents named by it",
        Door::Code,
    ),
];
