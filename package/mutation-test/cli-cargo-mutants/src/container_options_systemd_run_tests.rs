//! What:
//!  Unit controls for the capped systemd-run argument builder.
//! Why:
//!  The TypeScript suite checks the argument order,
//!  IOWeight limit,
//!  Task limit and untouched shell body.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(buildSystemdRunArguments(input)).toEqual([...]);
//! ```

/// Import the parent builder and its typed input.
use super::{
    SystemdRunArgumentsInput,
    build_systemd_run_arguments,
};
/// Import the constants bounded by the TypeScript test.
use crate::container_options_constants::{
    MAXIMUM_UNIT_IO_WEIGHT,
    SHELL_PROGRAM,
    UNIT_IO_WEIGHT,
};

/// Builds a unit input with two environment entries.
fn two_environment_input<'text>(environment: &'text [String]) -> SystemdRunArgumentsInput<'text> {
    return SystemdRunArgumentsInput {
        unit: "u",
        memory_max: "12G",
        cpu_quota: "500%",
        tasks_max: 256,
        working_directory: "/w",
        environment,
        body: "echo hi",
    };
}

/// A capped,
///  collected user unit runs the body under the shell with negative c.
#[test]
fn builds_capped_collected_user_unit() {
    let environment: Vec<String> = vec!["A=1".to_string(), "B=2".to_string()];
    let input: SystemdRunArgumentsInput<'_> = SystemdRunArgumentsInput {
        environment: environment.as_slice(),
        ..two_environment_input(environment.as_slice())
    };
    let expected: Vec<String> = vec![
        "--user".to_string(),
        "--unit=u".to_string(),
        "--collect".to_string(),
        "--expand-environment=no".to_string(),
        "--property=MemoryMax=12G".to_string(),
        "--property=CPUQuota=500%".to_string(),
        "--property=TasksMax=256".to_string(),
        format!("--property=IOWeight={UNIT_IO_WEIGHT}"),
        "--working-directory=/w".to_string(),
        "--setenv=A=1".to_string(),
        "--setenv=B=2".to_string(),
        SHELL_PROGRAM.to_string(),
        "-c".to_string(),
        "echo hi".to_string(),
    ];
    assert_eq!(build_systemd_run_arguments(&input), expected);
}

/// The disk weight stays within the owner limit and the task limit is positive.
#[test]
fn sets_bounded_disk_weight_and_positive_task_limit() {
    let environment: Vec<String> = Vec::<String>::new();
    let input: SystemdRunArgumentsInput<'_> = two_environment_input(environment.as_slice());
    let built: Vec<String> = build_systemd_run_arguments(&input);
    let mut weights: Vec<u64> = Vec::<u64>::new();
    let mut task_limits: Vec<u64> = Vec::<u64>::new();
    for argument in &built {
        if let Some(text) = argument.strip_prefix("--property=IOWeight=") {
            weights.push(text.parse::<u64>().expect("IOWeight is a number"));
        }
        if let Some(text) = argument.strip_prefix("--property=TasksMax=") {
            task_limits.push(text.parse::<u64>().expect("TasksMax is a number"));
        }
    }
    assert_eq!(weights.len(), 1);
    assert!(weights[0] <= MAXIMUM_UNIT_IO_WEIGHT);
    assert_eq!(task_limits.len(), 1);
    assert!(task_limits[0] > 0);
}

/// A shell body with quotes and newlines stays one final argument.
#[test]
fn passes_body_as_one_untouched_argument() {
    let body: &str = "for a in 1; do echo \"$a\" 'b c'; done\nnext";
    let environment: Vec<String> = Vec::<String>::new();
    let input: SystemdRunArgumentsInput<'_> = SystemdRunArgumentsInput {
        unit: "u",
        memory_max: "1G",
        cpu_quota: "100%",
        tasks_max: 64,
        working_directory: "/w",
        environment: environment.as_slice(),
        body,
    };
    let built: Vec<String> = build_systemd_run_arguments(&input);
    assert_eq!(built.last().map(String::as_str), Some(body));
}

/// Dollar forms stay whole arguments after expansion is switched off before the shell name.
#[test]
fn disables_expansion_before_shell_for_dollar_forms() {
    let environment: Vec<String> = Vec::<String>::new();
    for form in ["${NAME}", "$NAME", "$$"] {
        let input: SystemdRunArgumentsInput<'_> = SystemdRunArgumentsInput {
            unit: "u",
            memory_max: "1G",
            cpu_quota: "100%",
            tasks_max: 64,
            working_directory: "/w",
            environment: environment.as_slice(),
            body: form,
        };
        let built: Vec<String> = build_systemd_run_arguments(&input);
        let expand_position: Option<usize> = built
            .iter()
            .position(|argument| return argument == "--expand-environment=no");
        let shell_position: Option<usize> = built
            .iter()
            .position(|argument| return argument == SHELL_PROGRAM);
        assert!(expand_position.is_some(), "expansion switch must exist");
        assert!(shell_position.is_some(), "shell program must exist");
        assert!(expand_position.expect("position") < shell_position.expect("position"));
        assert_eq!(built.last().map(String::as_str), Some(form));
    }
}
