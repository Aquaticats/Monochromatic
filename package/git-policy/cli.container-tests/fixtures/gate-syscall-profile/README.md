# Gate syscall profile reference fixtures

Status:
captured reference corpus for issue 6360;
the Rust port and its bounds live under the `gate_profile` module prefix.

## Boundary and source commit

These fixtures capture the defensive seccomp profile derivation and its input validation from:

- `package/git-policy/cli/bin/native-gate-syscall-profile.ts`
- `package/git-policy/cli/bin/native-gate-syscall-profile-the-profile-rules.ts`
- `package/git-policy/cli/bin/native-gate-syscall-profile.unit.test.ts`

The captured source revision is `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
The two source modules were last changed at `3cb0fba3992470f190d66028512655b23e55fcb8`.
The capture ran Node `v26.15.1` on the checked-in source.

`native-gate-check-lines.ts` is already frozen in
`fixtures/gate-verdicts/verdict/check-answers.json` and ported as
`gate_verdict_check_lines.rs`.
This corpus adds no duplicate cases for it.

The boundary covers:

- the profile and reported-security shape validation,
  JSON reading and refusal branches,
- the mount family rule lookup and refusal branch,
- alphabetical insertion of call names for ASCII call names,
- adding names to a rule while keeping every other field and field order,
- the derived profile text and added-call list,
- the container profile arguments,
  printed lines,
  evidence files and podman invocation,
  including rejected inputs.

The boundary excludes any real podman query,
real seccomp installation or host configuration change.
The capture probe used a disposable fake `podman` program under its scratch root.

## Fixtures

- `profiles/`:
  captured profile inputs.
  `host-seccomp.json`,
  `already-allows.json` and `narrowed-mount.json` use the
  shapes from the TypeScript unit test;
  the others cover unnamed and unknown fields,
  unsorted names,
  escaping,
  number normalization and absent or empty syscall lists.
- `cases.json`:
  `about`,
  `captureRevision`,
  `nodeVersion`,
  `sources`,
  `normalizedFields` and `cases`.
  Each case has `name`,
  `operation`,
  `input` and `expected`.
  Case names begin `accepted-` or `rejected-`.
- `REPRODUCE.md`:
  the live TypeScript unit command and the Node recheck command for the pure cases.

Operations in `cases.json`:

- `constants`:
  exported calls,
  variable,
  deadline and file name.
- `parsed-json`:
  a read value serialized with tab indentation,
  or the unread marker.
- `is-reported-security`:
  boolean shape acceptance.
- `parsed-profile`,
  `mount-family-rule` and `added-to-rule`:
  the profile value or rule serialized with tab indentation,
  or the refusal.
- `in-alphabetical-order`:
  the sorted list.
- `derived-seccomp-profile`:
  exact derived text and added calls,
  or the refusal.
- `syscall-profile-for-containers`:
  arguments and lines with the disposable root recorded as `<root>`,
  evidence file bytes,
  the recorded podman invocation,
  or the refusal.

## Normalizations

- The disposable fixture root in arguments,
  lines,
  messages and mentions is recorded as `<root>`.
- A JSON parse error message is recorded as `<json-error>`.
  The Rust reader records its own parser message.
- A filesystem error message from `readFile`,
  `copyFile` or `writeFile` is not frozen.
  Its error name `Error` and the normalized paths its message mentions are frozen.
- Object keys in `cases.json` are written by the capture probe in insertion order.
- Each capture ran twice into separate disposable directories.
  `diff -r` reported the two generated trees byte-identical.
- The TypeScript capture probe is not committed.

## TS test map

Each `it(` of `native-gate-syscall-profile.unit.test.ts` is covered by:

- adds statmount and listmount to the unconditional rule that names mount:
  `derived-seccomp-profile-accepted-adds-both-host-profile`.
- keeps the rule narrowed by a capability out of the derivation:
  the same case's unchanged narrowed rule,
  plus `derived-seccomp-profile-rejected-narrowed-mount`.
- keeps every other fact of the host's profile,
  including its default action:
  the same case's `defaultAction` and `defaultErrnoRet`,
  plus `derived-seccomp-profile-accepted-sorts-host-names`.
- leaves a profile that already allows both calls as the host wrote it:
  `derived-seccomp-profile-accepted-already-allows`.
- refuses a profile whose rule naming mount would allow the calls only under a capability:
  `derived-seccomp-profile-rejected-narrowed-mount`.
- refuses text that is not a profile,
  naming the file it came from:
  `derived-seccomp-profile-rejected-not-profile-text` and
  `derived-seccomp-profile-rejected-null-profile`.
- names the calls the sweep asks and the variable the controls read:
  `constants-match`.

## Limitations and gaps

- The podman query's 60-second deadline branch and its 64 MiB capture-limit branch are not
  captured live because the probe does not wait a minute or write that much output.
  Rust controls cover both branches with shortened injected ceilings and limits.
- Sorting is captured for ASCII call names and compared against the existing
  `sidecar_locks_collation` comparator;
  non-ASCII collation is outside this corpus.
- JSON texts outside a seccomp profile's domain,
  such as lone surrogate escapes or out-of-range exponent numbers,
  are not captured.
- File permission bits of the copied host profile are not frozen,
  only its bytes.
- No real podman,
  container,
  seccomp profile installation or host configuration edit ran.
