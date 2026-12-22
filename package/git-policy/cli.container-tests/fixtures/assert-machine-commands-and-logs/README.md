# Machine command and log-name controls fixture

`cases.json` records the TypeScript behavior this group's Rust controls compare with.
The values were captured from the TypeScript unit tests and from a disposable probe run with a closed inert PATH.
The probe used Node v26.15.1 with `HOME` in a disposable folder and `PATH=/usr/bin:/bin`.
The commands ran through a real `sh` on disposable files and stand-in programs.
No provider,
machine or network was reached.
The script lines,
changed-source lines,
sample text,
page marker and token shape are stored without a clock reading or temporary path.
The Rust suite `tests/assert_machine_commands_and_logs.rs` reads this document.
The shell controls execute the Rust helpers' own lines through `sh`.
The two-call controls drive the Rust `run_in_the_machine` against a folder-backed stand-in `mvm`.
