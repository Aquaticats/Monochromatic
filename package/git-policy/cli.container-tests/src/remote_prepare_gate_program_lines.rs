//! The gate script's lines that get its program:
//! the copy built where the gate was started when it starts on the machine,
//! and a build on the machine otherwise.

/// Import the words for running a line as the machine's account and the build line.
use crate::remote_prepare_gate_script_words::{
    GATE_PROGRAM_BUILD_LINE,
    GATE_PROGRAM_WORDS,
    line_as_the_account,
    words_line_of,
};
/// Import the program's file name.
use crate::remote_ready_program_build::PROGRAM_NAME;
/// Import the words of the line that says the machine builds the program.
use crate::remote_ready_program_delivery::MACHINE_BUILDS_MARK;
/// Import the shell quoting of one word.
use git_policy_rented_try::rented_commit_shell_quote::shell_quote;

/// Where the copy is put to run,
/// from the crate's folder.
const READY_PROGRAM_PLACE: &str = "../cli.container-tests/target/ready-built";

/// The lines that leave the gate's program in the shell variable `gate_program`.
/// They run in the folder of the Git wrapper's crate.
///
/// `ready_copy` is where the machine finds the program built elsewhere,
/// and `gate_log` the log that takes the line saying why it was not used.
pub fn gate_program_lines_of(
    ready_copy: Option<&str>,
    gate_log: &str,
) -> Vec<String> {
    let build: String = line_as_the_account(GATE_PROGRAM_BUILD_LINE);
    let built_here: String = format!(
        "gate_program={}",
        words_line_of(GATE_PROGRAM_WORDS.as_slice())
    );
    let Some(copy) = ready_copy else {
        return vec![build, built_here];
    };
    let place: String = format!("{READY_PROGRAM_PLACE}/{PROGRAM_NAME}");
    let install: String = line_as_the_account(&format!(
        "install -D --mode=0755 {} {}",
        shell_quote(copy),
        shell_quote(&place)
    ));
    // `--help` answers at once or the copy is no use, so a hung one is given up too.
    let probe: String = line_as_the_account(&format!("timeout 60 {} --help", shell_quote(&place)));
    return vec![
        format!("if probe_answer=\"$({{ {install} && {probe}; }} 2>&1)\"; then"),
        format!("gate_program={}", shell_quote(&place)),
        String::from("else"),
        format!(
            "printf '%s %s %s\\n' \"$(date +%s)\" {} \"${{probe_answer%%$'\\n'*}}\" | tee --append {gate_log}",
            shell_quote(&format!(
                "{MACHINE_BUILDS_MARK} the program built where the gate was started does not start here:"
            ))
        ),
        build,
        built_here,
        String::from("fi"),
    ];
}
