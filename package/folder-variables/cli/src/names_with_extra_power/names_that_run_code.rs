//! What:
//! Variables whose values make a program load or run other code.
//! Why:
//! A downloaded project could put its own code into a program the person starts.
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

/// What the dynamic linker and the C library read.
const DYNAMIC_LINKER: &str = "the dynamic linker reads it and runs code it names";
/// What shells read at startup or before a prompt or command.
const SHELL_START: &str = "the shell runs code named by it";
/// What Git runs as a program or reads as configuration that names one.
const GIT_PROGRAM: &str = "git runs the program or configuration named by it";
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
/// What make reads.
const MAKE_READS: &str = "make reads rules or runs the program named by it";
/// What less runs.
const LESS_RUNS: &str = "less runs the filter named by it";
/// What editors and pagers run.
const RUNS_A_PROGRAM: &str = "a program runs the editor or pager named by it";
/// What build tools run.
const BUILD_RUNS: &str = "a build tool runs the compiler or wrapper named by it";

/// What:
/// Every name that can make a program run other code,
/// with what each does.
/// Why:
/// The list comes from the manuals of the shells,
/// git,
/// ssh,
/// Node.js,
/// Python,
/// Perl,
/// Ruby,
/// Java,
/// make,
/// less,
/// the dynamic linker and common build tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const LISTED: ListedName[] = [];
/// ```
pub const LISTED: &[ListedName] = &[
    exact("LD_PRELOAD", DYNAMIC_LINKER, Door::Code),
    exact(
        "LD_AUDIT",
        "the dynamic linker loads an audit library",
        Door::Code,
    ),
    exact(
        "LD_LIBRARY_PATH",
        "the dynamic linker looks for libraries in these folders",
        Door::Code,
    ),
    exact(
        "LD_DEBUG",
        "the dynamic linker writes its debug output",
        Door::Code,
    ),
    exact(
        "LD_DEBUG_OUTPUT",
        "the dynamic linker writes debug output to this file",
        Door::Code,
    ),
    exact(
        "LD_PROFILE",
        "the dynamic linker profiles a shared library",
        Door::Code,
    ),
    exact(
        "LD_PROFILE_OUTPUT",
        "the dynamic linker writes a profile to this file",
        Door::Code,
    ),
    exact(
        "LD_ORIGIN_PATH",
        "the dynamic linker looks for libraries at this path",
        Door::Code,
    ),
    exact(
        "LD_DYNAMIC_WEAK",
        "the dynamic linker changes how weak symbols resolve",
        Door::Code,
    ),
    exact(
        "LD_BIND_NOW",
        "the dynamic linker resolves every symbol at start",
        Door::Code,
    ),
    exact(
        "LD_BIND_NOT",
        "the dynamic linker leaves symbols unresolved until used",
        Door::Code,
    ),
    exact(
        "LD_SHOW_AUXV",
        "the dynamic linker prints the auxiliary vector",
        Door::Code,
    ),
    exact(
        "LD_TRACE_LOADED_OBJECTS",
        "the dynamic linker lists loaded libraries instead of running",
        Door::Code,
    ),
    exact(
        "LD_WARN",
        "the dynamic linker warns about unresolved symbols",
        Door::Code,
    ),
    exact(
        "LD_VERBOSE",
        "the dynamic linker prints verbose output",
        Door::Code,
    ),
    exact(
        "LD_USE_LOAD_BIAS",
        "the dynamic linker changes load addresses",
        Door::Code,
    ),
    exact(
        "LD_PREFER_MAP_32BIT_EXEC",
        "the dynamic linker maps code in the low 32 bits",
        Door::Code,
    ),
    exact(
        "LD_HWCAP_MASK",
        "the dynamic linker changes which CPU features it uses",
        Door::Code,
    ),
    exact(
        "LD_ASSUME_KERNEL",
        "the dynamic linker pretends to run an older kernel",
        Door::Code,
    ),
    exact(
        "LD_POINTER_GUARD",
        "the dynamic linker turns pointer guards on or off",
        Door::Code,
    ),
    exact(
        "LD_TUNABLES",
        "the dynamic linker reads tunables from it",
        Door::Code,
    ),
    exact(
        "GLIBC_TUNABLES",
        "the C library reads tunables that can load code",
        Door::Code,
    ),
    exact(
        "GCONV_PATH",
        "the C library loads character conversion modules from it",
        Door::Code,
    ),
    exact(
        "LOCPATH",
        "the C library loads locale data from it",
        Door::Code,
    ),
    exact(
        "NLSPATH",
        "the C library loads message catalogs from it",
        Door::Code,
    ),
    exact(
        "MALLOC_TRACE",
        "the C library writes a memory trace to it",
        Door::Code,
    ),
    prefix(
        "LD_",
        "a dynamic linker variable that changes loading or debugging",
        Door::Code,
    ),
    exact("BASH_ENV", SHELL_START, Door::Code),
    exact("ENV", SHELL_START, Door::Code),
    exact(
        "PROMPT_COMMAND",
        "bash runs this before every prompt",
        Door::Code,
    ),
    exact(
        "PS0",
        "bash expands this before running a command",
        Door::Code,
    ),
    exact(
        "PS4",
        "bash expands this while tracing a command",
        Door::Code,
    ),
    exact("SHELLOPTS", "bash reads shell options from it", Door::Code),
    exact("BASHOPTS", "bash reads shell options from it", Door::Code),
    exact(
        "FPATH",
        "zsh and ksh autoload functions from these folders",
        Door::Code,
    ),
    exact(
        "ZDOTDIR",
        "zsh reads its start files from this folder",
        Door::Code,
    ),
    prefix(
        "BASH_FUNC_",
        "bash imports an exported shell function from it",
        Door::Code,
    ),
    exact(
        "fish_function_path",
        "fish autoloads functions from these folders",
        Door::Code,
    ),
    exact("SHELL", "a program runs this shell", Door::Code),
    exact(
        "CONFIG_SHELL",
        "a configure script runs this shell",
        Door::Code,
    ),
    exact("GIT_SSH_COMMAND", GIT_PROGRAM, Door::Code),
    exact("GIT_SSH", GIT_PROGRAM, Door::Code),
    exact(
        "GIT_SSH_VARIANT",
        "git changes how it talks to its ssh program",
        Door::Code,
    ),
    exact(
        "GIT_EXEC_PATH",
        "git finds its own subcommands in this folder",
        Door::Code,
    ),
    exact(
        "GIT_TEMPLATE_DIR",
        "git copies hooks and templates from this folder",
        Door::Code,
    ),
    exact("GIT_PAGER", GIT_PROGRAM, Door::Code),
    exact("GIT_EDITOR", GIT_PROGRAM, Door::Code),
    exact("GIT_SEQUENCE_EDITOR", GIT_PROGRAM, Door::Code),
    exact("GIT_ASKPASS", GIT_PROGRAM, Door::Code),
    exact("GIT_EXTERNAL_DIFF", GIT_PROGRAM, Door::Code),
    exact("GIT_PROXY_COMMAND", GIT_PROGRAM, Door::Code),
    exact(
        "GIT_CONFIG",
        "git reads configuration that can name a program or hook",
        Door::Code,
    ),
    prefix(
        "GIT_CONFIG_",
        "git reads configuration that can name a program or hook",
        Door::Code,
    ),
    exact(
        "SSH_ASKPASS",
        "ssh runs the program named by it to ask for a password",
        Door::Code,
    ),
    exact(
        "SSH_ASKPASS_REQUIRE",
        "ssh is told when to use its askpass program",
        Door::Code,
    ),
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
    exact("MAKEFLAGS", MAKE_READS, Door::Code),
    exact("MAKEFILES", MAKE_READS, Door::Code),
    exact("MFLAGS", MAKE_READS, Door::Code),
    exact("GNUMAKEFLAGS", MAKE_READS, Door::Code),
    exact("LESSOPEN", LESS_RUNS, Door::Code),
    exact("LESSCLOSE", LESS_RUNS, Door::Code),
    exact("LESSKEY", "less reads key bindings from it", Door::Code),
    exact("EDITOR", RUNS_A_PROGRAM, Door::Code),
    exact("VISUAL", RUNS_A_PROGRAM, Door::Code),
    exact("PAGER", RUNS_A_PROGRAM, Door::Code),
    exact("MANPAGER", RUNS_A_PROGRAM, Door::Code),
    exact("SYSTEMD_PAGER", RUNS_A_PROGRAM, Door::Code),
    exact("PSQL_PAGER", RUNS_A_PROGRAM, Door::Code),
    exact("MYSQL_PAGER", RUNS_A_PROGRAM, Door::Code),
    exact(
        "SUDO_ASKPASS",
        "sudo runs the program named by it to ask for a password",
        Door::Code,
    ),
    exact(
        "SUDO_EDITOR",
        "sudo runs the editor named by it",
        Door::Code,
    ),
    exact("RUSTC", BUILD_RUNS, Door::Code),
    exact("RUSTC_WRAPPER", BUILD_RUNS, Door::Code),
    exact("RUSTC_WORKSPACE_WRAPPER", BUILD_RUNS, Door::Code),
    exact("RUSTDOC", BUILD_RUNS, Door::Code),
    exact("CARGO_BUILD_RUSTC_WRAPPER", BUILD_RUNS, Door::Code),
    exact(
        "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
        BUILD_RUNS,
        Door::Code,
    ),
    prefix(
        "CARGO_TARGET_",
        "Cargo uses the linker or runner named by it",
        Door::Code,
    ),
    exact(
        "GOFLAGS",
        "Go reads flags that can name a tool to run",
        Door::Code,
    ),
    exact("CC", BUILD_RUNS, Door::Code),
    exact("CXX", BUILD_RUNS, Door::Code),
    exact("CPP", BUILD_RUNS, Door::Code),
    exact("LD", BUILD_RUNS, Door::Code),
    exact("AR", BUILD_RUNS, Door::Code),
    exact("AS", BUILD_RUNS, Door::Code),
    exact("NM", BUILD_RUNS, Door::Code),
    exact("RANLIB", BUILD_RUNS, Door::Code),
    exact("STRIP", BUILD_RUNS, Door::Code),
    exact("OBJCOPY", BUILD_RUNS, Door::Code),
    exact("OBJDUMP", BUILD_RUNS, Door::Code),
    exact(
        "KUBECONFIG",
        "kubectl reads configuration that can run a credential plugin",
        Door::Code,
    ),
    exact(
        "OPENSSL_CONF",
        "OpenSSL reads configuration that can load providers",
        Door::Code,
    ),
    exact(
        "XDG_CONFIG_HOME",
        "shells and tools read their configuration from this folder",
        Door::Code,
    ),
];
