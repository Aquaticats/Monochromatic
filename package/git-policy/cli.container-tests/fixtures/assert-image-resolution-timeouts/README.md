# Assert image resolution timeouts fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before the added Rust controls.

## Boundary and revision

`cases.json` records the behavior of
`package/git-policy/cli/bin/native-fuzz-base-image.ts`
at commit `0b697af5a5f776069bcaab1e25d8bbf6fbbafc9d`
for the three held cases of
`package/git-policy/cli/bin/native-fuzz-base-image-deadline.unit.test.ts`
whose stand-in starts a child process.

The captured cases are:

- line 628:
  a held pull whose deadline ended it,
  with a host copy,
  so the campaign continues from that copy with a warning.
- line 703:
  a held pull whose deadline ended it,
  with no host copy,
  so the campaign refuses and names the image and the deadline.
- line 751:
  a held inspect whose deadline ended it,
  so the campaign refuses and names the image and the deadline.

## Capture

The capture ran the real TypeScript module through
`node --input-type=module-typescript`
with a closed,
inert `PATH` holding only a disposable stand-in `podman`.
The stand-in wrote real calls to a fixture log,
spawned a sleeping child process when it held a call,
and answered inspect with a real captured image ID.

The capture overrode the timer delay to at most 100 ms
so a held call ended in the test's own time,
as the base image command corpus does.
The warning and refusal sentences still carry the production
120000 ms and 60000 ms bounds,
and no elapsed time is recorded in the fixture.
The capture waited until no process named the fixture directory
and recorded no surviving process.

The input image reference and resolver reason are normalized as
`<cachyos-image>` and `<resolver-reason>`,
as in the base image command corpus.
The fixture config expresses the inspect answers through the
repository Rust stand-in's inspect table with the `<cachyos-image>` wildcard;
the TypeScript stand-in answered inspect with one object holding the same value.

## Differences from the base image command corpus

The added Rust suite in `tests/assert_image_resolution_timeouts.rs`
replays these cases with `fuzz_base_image_with`
and `child: true` on each held stand-in answer.
Unlike the corpus replay,
it observes that the stand-in actually started its child before the deadline ended,
checks that no process naming the stand-in survives the resolver call,
and bounds the measured pull deadline with its own shortened deadline.
The shortened deadline is the test's own and is not recorded in the fixture.
