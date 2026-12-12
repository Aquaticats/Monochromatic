# Git wrapper 0.6.1-alpha.67 boot checks can fail with `File name too long`

Codex reproduced this test fixture defect on 2026-12-11T19:59:22-05:00.
This record is for owner review.
It covers the local build tree and the two boot checks that failed.

## Symptom

The checks for an unencrypted response and an encrypted response without an encryption root panicked
before examining the key unit.
Rust printed the following diagnostic.

```text
# package/git-policy/cli, host nextest output
a fixture file's folder: Os { code: 36, kind: InvalidFilename, message: "File name too long" }
```

## Where the length came from

Paths in this section are relative to `package/git-policy/cli/src/`.
At `c18e062beb`,
`the_boot_setup_read_tests.rs:473` and `the_boot_setup_read_tests.rs:500`
in the doctor gather supplied the two case names.

```rust
// the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/the_boot_setup_read_tests.rs
        a_machine_with_the_plan("boot-setup-no-encryption-props", scripted, None);
        a_machine_with_the_plan("boot-setup-cipher-without-root", scripted, None);
```

The fixture installs the plan built from the checkout's full path.
The escape function in `boot_unit_names.rs:299` to `303` preserves underscores and expands each dash to `\x2d`.

```rust
// the_programs_a_machine_start_runs_and_the_dataset_it_reads/the_boot_units_that_reconcile_zfs_clones/boot_unit_names.rs
    match byte {
        b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' | b':' | b'_' | b'.' => {
            escaped.push(char::from(byte))
        }
        other => escaped.push_str(format!("\\x{other:02x}").as_str()),
```

The drop-in folder ends in `.mount.d`.
At `57f7927029`,
`one_fixtures_places_and_readers.rs:327` passes the file to the writer at line 758.

```rust
// the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/one_fixtures_places_and_readers.rs
            write_file(target.as_path(), file.text.as_str());
        std::fs::create_dir_all(folder).expect("a fixture file's folder");
```

On this ZFS build tree,
`getconf NAME_MAX` returned 255.
A trace of `mkdir` and `mkdirat` found two 258-byte folder names rejected with `ENAMETOOLONG`.
The control with a 250-byte name succeeded.
The failed component included the toolchain directory and build prefix.

## Verify the correction

Run from the repository root with the package's configured toolchain.

```sh
# package/git-policy/cli
mise run //package/git-policy/cli:native:test:host -- \
  a_reply_that_names_no_encryption_root_reads_as_no_key_unit \
  an_encrypted_reply_without_a_root_stays_unknown \
  a_machine_with_no_key_loading_unit_says_so
```

Commit `57f7927029` keeps the case label and lets the disposable folder helper isolate calls and processes.
The change is in `one_fixtures_places_and_readers.rs:232` to `233`.

```rust
// the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/one_fixtures_places_and_readers.rs
        let label: String = name.replace('-', "_");
        let root: PathBuf = fixture_with_prefix("doctor", label.as_str());
```

The same trace measured 238 bytes for each formerly failing case and 230 for the control.
All three passed.
The 513 selected host checks also passed.
A shorter build tree can conceal the failure,
so a pass elsewhere cannot rule it out.
A longer build prefix can still exhaust the name limit.
Inspect the full escaped component if this recurs.

This was a repository fixture defect.
The kernel enforced its reported filename limit and the unit escaping code did its job.
No external workaround or upstream report was needed.
