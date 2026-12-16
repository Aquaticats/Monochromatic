# A bounded wait this crate makes on a child does not close the child's standard input

Unapproved and non-final:
the owner declares completion.
Written by the round that paid the landing folder's test waits on 2026-12-08,
on a `c3-16-flex` machine that round made.

## Symptom

A control that starts `git update-index --index-info` with a piped standard input,
writes the listing and then waits on the child under `wait_within(child, FIXTURE_GIT_BOUND)`,
fails at the bound,
and its message says the stages were never made.
Measured 2026-12-08 on a rented `c3-16-flex` machine,
in a run of the whole `landing::` module:

```text
        FAIL [  60.065s] (1200/1201) monochromatic-git-policy-cli landing::service_land::owed_index_tests::a_check_that_cannot_be_made_still_leaves_the_moved_paths_out
        FAIL [  60.060s] (1201/1201) monochromatic-git-policy-cli landing::service_land::owed_index_tests::a_path_with_conflict_stages_is_left_alone
     Summary [  67.216s] 1201 tests run: 1199 passed, 2 failed, 11445 skipped
```

Sixty seconds is `FIXTURE_GIT_BOUND`:
its value stands at `package/git-policy/cli/src/testing/fixture_git_query_bounds.rs:30`,
and it is the value those sites were given,
so the duration names the bound and not a slow host.

## Root cause

`std::process::Child::wait` documents that it closes the child's standard input before it waits,
so Git reads the end of its listing and answers.
`wait_within` polls `try_wait` and keeps the `Child` it was handed,
which is the first statement of its body,
after `let began: Instant = Instant::now();`.
The write side of the pipe stays open in the control,
because the write was made through `child.stdin.as_mut()` and the handle was never taken,
so nothing the child reads is ever an end,
and its read waits for a writer that has stopped writing.

## Verification

The harness is the pair of controls in `src/landing/service_land_owed_index_tests.rs`,
and each of them writes a three-stage `--index-info` listing into a piped standard input,
then asserts that Git made the stages:
`a_path_with_conflict_stages_is_left_alone`,
and `a_check_that_cannot_be_made_still_leaves_the_moved_paths_out`.
Sibling control `conflicted_autostash` in `src/landing/service_land_witness_tests.rs` already took the
handle before its wait,
and it writes the same kind of listing,
and it never reached a bound in any run of that module.

## Verified workarounds

Take the handle and let it drop before the wait:
`child.stdin.take().expect("stdin").write_all(listing.as_bytes()).expect("the stages are fed");`.
Tradeoff:
the control can write to that pipe only until this line,
which is what `Child::wait` already did to every control that wrote its input through `as_mut`,
before this crate's waits were bounded,
so no control loses an ability it had.

## What does not work

A `try_wait` loop of the control's own followed by `wait_with_output` does not serve a site which
already holds a `Child`,
because `wait_with_output` is itself one of the waits the crate's own guard refuses
(`src/source_guard/every_test_wait_is_bounded_tests.rs`),
and a `Duration` beside the loop is no bound for it.

## Upstream filing decision

Nothing to add.
This is the standard library behaving exactly as its documentation says,
and the helper that differs is this crate's own,
so the fix is the line above and no issue is filed.
