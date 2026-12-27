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
    exact(
        "IFS",
        "the shell splits words and fields by the characters in it",
        Door::Code,
    ),
    exact(
        "CDPATH",
        "the shell looks for a relative cd in the folders named by it",
        Door::Code,
    ),
    exact(
        "HOME",
        "programs look for configuration and start files in it",
        Door::Code,
    ),
    exact(
        "INPUTRC",
        "readline programs read key bindings and settings from it",
        Door::Code,
    ),
    exact(
        "BROWSER",
        "a program runs the browser named by it",
        Door::Code,
    ),
    exact(
        "GIT_DIR",
        "git reads its repository and hooks from the folder or file named by it",
        Door::Code,
    ),
    exact(
        "GIT_WORK_TREE",
        "git works on the files in the folder named by it",
        Door::Code,
    ),
    prefix(
        "FOLDER_VARIABLES_",
        "this program reads its hook number or record from it",
        Door::Code,
    ),
    prefix(
        "CHROMAPM_",
        "chromapm reads its folders or settings from it",
        Door::Code,
    ),
    prefix(
        "SECRET_",
        "the secret program reads its shell mark or settings from it",
        Door::Code,
    ),
];
