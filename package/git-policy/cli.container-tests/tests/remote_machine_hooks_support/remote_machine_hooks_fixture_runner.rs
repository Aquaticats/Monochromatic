//! Inert stand-in program runner that answers from fixture rules.

use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use git_policy_cli_container_tests::remote_machine_program_runner::RemoteMachineProgramRunner;
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct FixtureRule {
    pub program: Option<String>,
    pub match_parts: Vec<String>,
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
    pub problem: Option<String>,
}

impl FixtureRule {
    pub fn from_value(value: &Value) -> Self {
        let match_parts: Vec<String> = match value.get("match").and_then(Value::as_array) {
            Some(items) => items
                .iter()
                .map(|item| {
                    return item.as_str().expect("rule match entry is text").to_owned();
                })
                .collect(),
            None => Vec::new(),
        };
        return Self {
            program: value
                .get("program")
                .and_then(Value::as_str)
                .map(str::to_owned),
            match_parts,
            status: i32::try_from(value.get("status").and_then(Value::as_i64).unwrap_or(0))
                .expect("rule status fits i32"),
            stdout: value
                .get("stdout")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            stderr: value
                .get("stderr")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            timed_out: value
                .get("timedOut")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            problem: value
                .get("problem")
                .and_then(Value::as_str)
                .map(str::to_owned),
        };
    }

    pub fn matches(
        &self,
        program: &str,
        args: &[String],
    ) -> bool {
        if let Some(expected_program) = self.program.as_deref()
            && expected_program != program
        {
            return false;
        }
        let joined: String = args.join(" ");
        return self
            .match_parts
            .iter()
            .all(|part| return joined.contains(part.as_str()));
    }
}

pub struct RecordedCall {
    pub program: String,
    pub args: Vec<String>,
}

pub struct FixtureRunner {
    rules: Vec<FixtureRule>,
    pub calls: Vec<RecordedCall>,
}

impl FixtureRunner {
    pub fn from_rules(rules: Vec<FixtureRule>) -> Self {
        return Self {
            rules,
            calls: Vec::new(),
        };
    }

    pub fn from_input_rules(input: &Value) -> Self {
        let rules: Vec<FixtureRule> = match input.get("fakeProgramRules").and_then(Value::as_array)
        {
            Some(items) => items.iter().map(FixtureRule::from_value).collect(),
            None => Vec::new(),
        };
        return Self::from_rules(rules);
    }
}

impl RemoteMachineProgramRunner for FixtureRunner {
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        _timeout_milliseconds: i64,
    ) -> CommandOutcome {
        self.calls.push(RecordedCall {
            program: program.to_owned(),
            args: args.to_vec(),
        });
        let answer: Option<&FixtureRule> = self
            .rules
            .iter()
            .find(|rule| return rule.matches(program, args));
        return match answer {
            Some(rule) => CommandOutcome {
                status: rule.status,
                stdout: rule.stdout.clone(),
                stderr: rule.stderr.clone(),
                timed_out: rule.timed_out,
                problem: rule.problem.clone(),
            },
            None => CommandOutcome {
                status: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: None,
            },
        };
    }
}
