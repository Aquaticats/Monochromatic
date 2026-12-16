# Crate release at `d13487abb6` stops on a moved branch while signing the Git wrapper bump

## Symptom

At `2026-12-13T09:24:31Z`,
GitHub Actions run `49092326033` reached the signed push of `0.6.1-alpha.92`.
The `Push the bump to main as a signed commit` step printed

```text
# package/crate-release/cli/src/push-run.ts
PUSH REFUSED: is at b41476c730496f66cf9698f7181c3c432dc0fa57 but expected d13487abb697da8a23513b7dc055b13357697f16
```

A Cargo test comment had moved `main` during the release.
The tool stopped before it checked whether any release input changed.

## Root cause

At `d13487abb6`,
`package/crate-release/cli/src/constants.ts:165` supplied one phrase.

```ts
// package/crate-release/cli/src/constants.ts
export const staleHeadMessage = 'Expected branch to point to';
```

In `package/crate-release/cli/src/commit-request.ts:189` to `191`,
the tool looked for that phrase in each GraphQL error.

```ts
// package/crate-release/cli/src/commit-request.ts
return graphqlErrorMessages(answer.value)
  .some(function isStale(message) {
    return message.includes(staleHeadMessage);
  });
```

The observed reply lacked the phrase.
In `package/crate-release/cli/src/push-run.ts:292` to `302`
the command took the refusal path and returned `failureExitCode`.
The branch comparison was never reached.

```ts
// package/crate-release/cli/src/push-run.ts
if (!isStaleHeadRefusal(result.stdout)) {
  print(`PUSH REFUSED: ${created.reason}`);
```

## Verification

Run the release tool's tests from the repository root.

```sh
# package/crate-release/cli/mise.toml
mise run //package/crate-release/cli:test:unit
```

- With the regression tests at `2562b227ca`,
  the command refused to read the live branch for this response.
  The test expected a successful retry and received exit status `1`.
- With `17b6a0990d` and `09d5ec2976`,
  the original wording and an exact pair of distinct full commit IDs both enter the comparison.
  The test changes the branch again before the read.
  The next send must use the freshly read head after checking the release inputs.
- Truncated IDs,
  identical IDs,
  a different expected ID and extra text fail the new check.
  A change to a watched path still stops the send.

The deciding comparison in `package/crate-release/cli/src/commit-request.ts:219` to `222` is

```ts
// package/crate-release/cli/src/commit-request.ts
return (actual !== expectedHeadOid)
  && isObjectName(actual)
  && isObjectName(expectedHeadOid)
  && (message === `${prefix}${actual} but expected ${expectedHeadOid}`);
```

These are fixture results.
The evidence for the original failure is a live run.
A second live collision has not been induced.

### Run the next release at 2026-12-13T10:13:54+00:00

Codex checked the [next signed update][next-update] and its [publish run][next-publish].
The update produced `1784a7d614` and the release published both Linux archives.
There was no stale head in that run.
The fixtures remain the evidence for recovery from the changed branch.
The release package's 133 checks passed at `876a5467fc`,
including the stale-head comparison,
the second branch movement and the order of Git reads.
Review is open.

[next-update]: https://github.com/Aquaticats/Monochromatic/actions/runs/49095004634
[next-publish]: https://github.com/Aquaticats/Monochromatic/actions/runs/49095117769

## Verified workarounds

With the old tool,
check that the bump did not land and that the tag and release are absent.
After checking the intervening change,
dispatch the same request from the new head.
For the recorded run the command was

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:release -- \
  0.6.1-alpha.91 0.6.1-alpha.92 \
  'Git doctor checks the live ZFS checkout before reading bindings, reports each managed clone and '\
'claim owner, and recognizes ordinary Git worktrees with absolute or relative registrations.'
```

These versions have since shipped.
Use the pending request's versions and description for a new incident.
Run `49092505006` produced signed commit `cd0406bb68` on `b41476c730`.
Run `49092644398` published the archives.
A fresh dispatch repeats the release checks and can meet another moving branch.

## What does not work

Repeating the mutation with its original expected head leaves the same mismatch.
Using the head in the error as the next base would skip the live comparison.
In the test that head is already stale by the time the branch is read.

## Upstream filing artifact

Nothing to add upstream.
GitHub refused a stale update and the repository owns the retry decision.
Codex verified the failure,
the manual recovery and the tests.
The live retry remains unverified and this record is unapproved.
