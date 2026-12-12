# Git wrapper 0.6.1-alpha.68 reported Sanoid drift without the repair

## Symptom

On a ZFS checkout,
`git monochromatic-git-policy-cli doctor` printed a field name on standard error.
It returned zero even when it found drift.
Two examples from an OpenZFS guest follow.

```text
# package/git-policy/cli, doctor output for two separate configurations
zfs: sanoid: finding: exclusion-marker: 1 finding(s): exclusion-marker
zfs: sanoid: finding: recursion: 1 finding(s): recursion
```

Neither output named the affected dataset or the change to make.

## Cause

At release commit `7ebc6e08db`,
the comparison kept the details.
The excerpts use paths relative to `package/git-policy/cli/src/`.

```rust
// the_doctor_report_of_your_setup/checking_the_coverage_and_the_space_guard_and_naming_each_drift/coverage_checks.rs:137
let lines: Vec<String> = answer.lines();
return SanoidReport::new(answer.outcome, lines);
```

The list of checks held the summary.

```rust
// the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/later_checks_report_lines.rs:106
CheckReport::new(Check::Sanoid, facts.sanoid.outcome.clone()),
```

The section printed the summaries and moved on to the clone group.
The detail lines never reached standard error.

```rust
// extra_working_folders_for_one_project/printing_the_zfs_route_section_from_one_gather_of_facts/the_route_section.rs:111
for report in the_lines_the_section_prints(facts) {
    section.push_str(report.line().as_str());
    section.push('\n');
}
if facts.route.clones.is_empty() {
```

The renderer in `7b27b17c73` keeps the details beside the Sanoid result.
It omits a repeated reason and withholds earlier advice when a failed read replaced the check.

```rust
// extra_working_folders_for_one_project/printing_the_zfs_route_section_from_one_gather_of_facts/the_route_section.rs:155
for detail in the_sanoid_details(facts) {
    section.push_str(detail);
    section.push('\n');
}
```

## Verification

Codex used a disposable guest.
This is an unapproved check of configuration reporting.
It does not establish backup recovery.

```sh
# package/git-policy/cli/mise.toml, from the repository root
mise run //package/git-policy/cli:native:test:host -- the_route_section::tests::
```

The Sanoid detail test failed at `b61813fa00`.
The other seven selected tests passed.
All 47 tests selected across the section,
comparison and read paths passed at `7b27b17c73`.

For a live check use a disposable checkout on a mounted ZFS dataset
and [the documented Sanoid layout](../runbook/zfs-sanoid-coverage-and-the-space-guard.md).
Confirm the first command names ZFS.
The second command uses the wrapper on the search path.

```sh
# package/git-policy/cli, inside the disposable main checkout
findmnt --noheadings --output FSTYPE --target "$PWD"
git monochromatic-git-policy-cli doctor
```

- A missing configuration,
  missing home dataset and missing store each gave an unknown with its own reason.
- The configured guest reported a pass before and after the changes.
- Setting the `varcache` exclusion marker to `true` reproduced the missing command with the released archive.
  The corrected program printed the affected dataset and the command.
- Changing the recursive home section from `yes` to `zfs` reproduced the missing configuration advice.
  The corrected program named the file,
  section,
  current setting and replacement.
- A combined run printed both repairs.
  A symlink in place of the configuration produced one unknown and no correction.

```text
# package/git-policy/cli, corrected output from the disposable guest
correction: zfs set com.sun:auto-snapshot=false zpcachyos/ROOT/cos/varcache
```

The property still read `true` after the report.
The file digest matched before and after each check.
Only the test changed the settings.

## Released correction checked at 2026-12-12T03:36:04+00:00

Codex downloaded the x86-64 GitHub archive for `0.6.1-alpha.69` and verified its SHA-256 against the lock.
That executable reproduced the corrected output for each change and for both changes together.
After restoration it reported a pass.
Pointing `sanoid.conf` at the file through a symlink produced one unknown and no stale correction.
This check used the disposable OpenZFS guest and left the workstation configuration alone.

## Using a build without the fix

The [snapshot runbook](../runbook/zfs-sanoid-coverage-and-the-space-guard.md) lists the settings for this layout.
Comparing those by hand requires checking each dataset and its mount.
A summary alone cannot tell which exclusion was affected.

## What missed the defect

The comparison tests read the correction before the terminal output was assembled.
A checkout on the guest's ordinary filesystem also returned zero and printed no ZFS section.
Only a mounted checkout and a check of the actual lines identified both failures.

## Upstream filing

There is nothing to report to Sanoid or OpenZFS.
Both commands exposed the values that the wrapper needed.
