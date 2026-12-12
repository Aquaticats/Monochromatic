# Git wrapper 0.6.1-alpha.69 loses the first commit attempt after an upgrade

## Symptom

Codex reproduced this on the workstation and on an OVH Kubernetes worker.
This record is unapproved.
With the service from `0.6.1-alpha.67` answering,
the first scoped `git commit` through `0.6.1-alpha.69` printed
`Updating the commit service...` and then the following diagnostic.

```text
The commit service did not start, so this commit was not made: no service manager could be asked about this worktree's commit service, so nothing started it.
```

The command exited with status 1.
The worktree still held the edit,
the branch had not moved and `git monochromatic-git-policy-cli service status` reported no answer.

## Root cause

The paths for the service here start in
`package/git-policy/cli/src/asking_the_commit_service_to_save_a_commit/`
under `sending_a_commit_request_to_the_service_and_starting_it/`.
Line numbers refer to `01e6022367` unless specified.

The command checks for a listener before it submits anything in `service_commit.rs:297`.
The starter recognizes a listener without learning its release in
`service_server_start_by_the_wrapper.rs:197`.

```rust
// service_commit.rs
make_the_service_exist(the.host.as_ref(), the.provisioned, &mut timing.provision)?;
// service_server_start_by_the_wrapper.rs
if accepts(&server.address) {
    return StartAttempt::AnotherCommandStartsIt;
}
```

Only the greeting identifies that service as older.
The client asks it to retire in its own protocol in `service_client_reach_service.rs:231`.
The worker log recorded the request and `exiting reason=retire`.

```rust
// service_client_reach_service.rs
let mut retire: String = encode_retire(version);
retire.push('\n');
let _sent = reader.get_mut().write_all(retire.as_bytes());
```

The old client had no host to start a replacement in the next wait.
At `280a8fc58b` the empty socket arm in
`service_client_reach_service_the_waits_own_steps.rs:209` counted the refusal.
The separate test at `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/`
in `binary_service_tests.rs:1936` provided its own replacement.
Its success could never establish that the command starts one.

```rust
// service_client_reach_service_the_waits_own_steps.rs
trace.refused += 1;
refused_here = true;
// binary_service_tests.rs
let service: Service = start_service(&fixture, name.as_str(), None);
```

The fix keeps the host selected for this worktree and reuses its ordinary starter and marker.
In `service_client_reach_service_the_waits_own_steps.rs:97` and `:218`,
a wait following a retirement request can make one start when the address has no listener.
Since `356ce102ed` the starter also requires time left in the greeting budget.
The same check cannot start anything after the command has already used a service.

```rust
// service_client_reach_service_the_waits_own_steps.rs
let mut may_replace: bool = after_retirement_request && !service_seen;
// In the empty-address arm
if may_replace
    && let Activation::ByWrapper(host) = &config.activation
    && let Some(remaining) = config.start_wait.checked_sub(started.elapsed())
    && !remaining.is_zero()
{
    may_replace = false;
    super::service_server_start_by_the_wrapper::start_the_server_within(host, remaining)?;
    continue;
}
```

## Verification

Run the executable control from a prepared checkout.
It supplies the earlier release's greeting,
checks that only the request to retire went to the old listener and checks the new commit's parent.

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:test:binary:host -- \
  the_first_commit_after_a_release_starts_its_own_replacement_service
```

- Failure at `280a8fc58b` matched the release pair.
  A disposable repository with a local bare remote and separate home and runtime directories also reproduced it.
  The published `alpha.67` made a scoped commit.
  The published `alpha.69` failed to make the next one and `HEAD` still held the old file.
- Success at `01e6022367` covered the same executable control and the same real `alpha.67` service.
  The first attempt returned zero.
  `git rev-list --count <before>..HEAD` returned `1`,
  `git show HEAD:state.txt` returned the new content and service status reported a live listener.
- The focused run at `6a28611028` passed 338 service and source checks and 10 executable tests,
  including simultaneous starts and the case of a newer service.

## Verified workaround

On an affected build,
first verify the diagnostic explicitly says no commit was made,
the tip is unchanged and the edit is still present.
Reissuing the same scoped commit then started the absent service and landed exactly one commit on the worker.
This costs a failed attempt.
A lost answer alone does not establish whether a commit landed.

## What does not work

Waiting for a manager to start the replacement left the socket unanswered.
The test that starts a second service on behalf of the command passed on the broken build.

## Upstream filing artifact

Nothing to file externally.
The defect and the starter belong to this repository.
