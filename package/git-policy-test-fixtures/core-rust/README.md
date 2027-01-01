# monochromatic-git-policy-test-fixtures

Makes the disposable folders,
run statements and real Git repositories the tests of the Git policy program use.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

This crate is test support.
The program's tests take it as a dev-dependency,
and its controls stand with the program's tests that call these helpers.

## What it holds

Its one source folder is `src/the_fixtures_a_git_policy_test_starts/`,
and each file does one job:

- `the_statements_of_the_run.rs`:
  reads `CLI_GIT_*` switches from a test run's environment and hands them to `monochromatic-disposable-test-folders`.
- `fixture_environment_naming_a_cache_place.rs`:
  the overlay that isolates a fixture's Git children from the account's configuration,
  with cache and configuration homes of the test thread's own.
- `fixture_root_taking_any_name_of_unit_tests.rs`:
  whether a control may make a name that is not UTF-8 under this run's fixture root.
- `git_fixtures_shared_by_the_controls.rs`:
  the real Git executable,
  the global configuration every fixture Git reads,
  the disposable folder and named home helpers,
  and the module tree that runs a bounded real-Git query and makes a fixture repository.

## Standing alone

The crate builds,
lints and tests from its own folder,
with its own `Cargo.toml` and `Cargo.lock`,
and names the crates it uses as path dependencies pinned to one version.
Its own `BUILD` file holds the same targets as its siblings.

Unapproved and non-final:
what this page says was checked when the crate was made,
and only the project's owner declares the split finished.
