//! Sidecar unit controls for the gate and scope caps.

use super::{
    GateCaps,
    MAXIMUM_UNIT_IO_WEIGHT,
    UnitCaps,
    checked_gate_caps,
    checked_unit_caps,
    default_gate_caps,
    gate_caps_problems,
    text_cap_problem,
    unit_caps_problems,
    whole_cap_problem,
};

/// The recorded defaults pass every check and keep every recorded value.
#[test]
fn recorded_defaults_are_usable() {
    let caps: GateCaps = default_gate_caps();
    assert!(gate_caps_problems(&caps).is_empty());
    match checked_gate_caps(caps.clone()) {
        Ok(chosen) => assert_eq!(chosen, caps),
        Err(error) => panic!("defaults refused: {}", error.message()),
    }
    assert_eq!(
        caps.unit_io_weight,
        MAXIMUM_UNIT_IO_WEIGHT as f64
    );
}

/// Text caps accept systemd value characters and refuse empty or foreign ones.
#[test]
fn text_caps_accept_only_systemd_values() {
    assert!(text_cap_problem("20G", "--unit-memory-max").is_empty());
    assert!(text_cap_problem("1000%", "--unit-cpu-quota").is_empty());
    assert!(text_cap_problem("", "--unit-cpu-quota")[0].contains("empty"));
    assert!(text_cap_problem("20 G", "--unit-memory-max")[0].contains("systemd does not read"));
}

/// Whole caps accept only integral values of at least one.
#[test]
fn whole_caps_refuse_zero_negative_and_fractional_values() {
    assert!(whole_cap_problem(1.0, "--unit-tasks-max").is_empty());
    assert!(whole_cap_problem(512.0, "--container-pids-limit").is_empty());
    assert!(whole_cap_problem(0.0, "--unit-tasks-max")[0].contains("0"));
    assert!(whole_cap_problem(-1.0, "--unit-tasks-max")[0].contains("-1"));
    assert!(whole_cap_problem(1.5, "--container-pids-limit")[0].contains("1.5"));
}

/// Container memory uses the shared mutation grammar and names the option on refusal.
#[test]
fn container_memory_uses_the_shared_memory_grammar() {
    let mut caps: GateCaps = default_gate_caps();
    caps.container_memory = Some(String::from("3g"));
    assert!(gate_caps_problems(&caps).is_empty());
    caps.container_memory = Some(String::from("2048m"));
    assert!(gate_caps_problems(&caps).is_empty());
    for bad in ["eight gigs", "", "0", "03g"] {
        caps.container_memory = Some(bad.to_string());
        let problems: Vec<String> = gate_caps_problems(&caps);
        assert_eq!(problems.len(), 1, "bad memory {bad}");
        assert!(problems[0].contains("--container-memory"));
    }
}

/// IO weight above the rule limit names the rule and the option.
#[test]
fn io_weight_above_the_limit_names_the_rule() {
    let mut caps: GateCaps = default_gate_caps();
    caps.unit_io_weight = (MAXIMUM_UNIT_IO_WEIGHT + 1) as f64;
    let problems: Vec<String> = gate_caps_problems(&caps);
    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains("--unit-io-weight"));
    assert!(problems[0].contains("RXI"));
}

/// A scope checks its four caps and refuses them under its own prefix.
#[test]
fn scope_caps_refuse_in_option_order() {
    let caps = UnitCaps {
        unit_cpu_quota: String::new(),
        unit_memory_max: String::from("20 G"),
        unit_tasks_max: 0.0,
        unit_io_weight: 1.5,
    };
    let problems: Vec<String> = unit_caps_problems(&caps);
    assert_eq!(problems.len(), 4);
    assert!(problems[0].contains("--unit-cpu-quota"));
    assert!(problems[1].contains("--unit-memory-max"));
    assert!(problems[2].contains("--unit-tasks-max"));
    assert!(problems[3].contains("--unit-io-weight"));
    match checked_unit_caps(caps) {
        Ok(_unexpected) => panic!("scope caps should be refused"),
        Err(error) => {
            assert!(
                error
                    .message()
                    .starts_with("the check scope's caps cannot be used:")
            );
        }
    }
}

/// Multiple gate problems are joined into one refusal sentence.
#[test]
fn gate_refusal_joins_every_problem_line() {
    let mut caps: GateCaps = default_gate_caps();
    caps.unit_cpu_quota = String::new();
    caps.unit_tasks_max = 0.0;
    match checked_gate_caps(caps) {
        Ok(_unexpected) => panic!("gate caps should be refused"),
        Err(error) => {
            let message: &str = error.message();
            assert!(message.starts_with("the gate's caps cannot be used: "));
            assert!(message.contains("--unit-cpu-quota"));
            assert!(message.contains("--unit-tasks-max"));
            assert!(message.contains('\n'));
        }
    }
}
