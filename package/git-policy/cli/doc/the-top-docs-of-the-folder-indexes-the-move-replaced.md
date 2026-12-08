# The top docs of the folder indexes the move replaced

Unapproved and non-final:
the owner declares completion.

When the folder mover moves a folder whose files go to several target folders,
the folder's one index becomes one index for each of them
(`package/git-policy/cli/doc/the-mover-splits-an-index-into-one-index-for-each-target-folder-2026-12-08.md`).
No new index carries the old one's `What:`/`Why:` paragraph,
because that paragraph speaks of a folder that no longer stands and would be false in each target folder
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Round 7:
what the index of a target folder opens with,
and what becomes of an old index's top doc").

So the move appends the paragraph here,
in the same commit as the move:
the old folder's path under `src/`,
the commit the move was made on,
and the paragraph's every line whole and unchanged.
Nothing else edits this page.

## The paragraphs

### `candidate/mod.rs`

The commit `refactor(cli): the source folder candidate moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Candidate content:
//!  what a commit or push would add,
//!  read from the index or objects,
//!  and the scanner run over it.
//! Why:
//!  Policies judge candidates,
//!  so the readers and the scanner adapter share a folder.
````

### `foundation/mod.rs`

The commit `refactor(cli): the source folder foundation moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Small shared building blocks:
//!  private files,
//!  scratch locations,
//!  JSON,
//!  time,
//!  random ids,
//!  paths and bounded parallelism.
//! Why:
//!  Subsystems depend on these and they depend on no subsystem.
````

### `command/mod.rs`

The commit `refactor(cli): the source folder command moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Per-command handling:
//!  the option grammar of each Git command the wrapper understands,
//!  and the rules that rewrite,
//!  refuse or hint at a command.
//! Why:
//!  The wrapper judges commands one by one,
//!  so everything that is about a single Git command lives together.
````

### `config/mod.rs`

The commit `refactor(cli): the source folder config moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Reading and validating `monochromatic-git-policy-cli.config.jsonc` and the Git configuration one invocation is judged by.
//! Why:
//!  Settings reach every other subsystem through these modules,
//!  so they are easy to find in one place.
````

### `conflict/mod.rs`

The commit `refactor(cli): the source folder conflict moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Conflict handling around commits and checkouts:
//!  side flags,
//!  the folder a save puts a copy in,
//!  and leftover markers.
//! Why:
//!  These modules answer one question,
//!  what happens to a file that has conflict state.
````

### `landing/mod.rs`

The commit `refactor(cli): the source folder landing moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  What the commit service does to land a commit:
//!  the serialized step,
//!  the index lock hold,
//!  preparation,
//!  replay and after-commit work.
//! Why:
//!  The landing is the service's core and changes together.
````

### `lfs/mod.rs`

The commit `refactor(cli): the source folder lfs moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Git LFS support:
//!  pre-push planning,
//!  pointer scanning and bounded uploads.
//! Why:
//!  LFS is an optional feature with its own vocabulary.
````

### `worktree/mod.rs`

The commit `refactor(cli): the source folder worktree moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Worktree commands:
//!  add,
//!  remove,
//!  clean,
//!  convert,
//!  trash,
//!  snapshots and the placement ladder.
//! Why:
//!  Worktree lifecycle code shares plans and journals.
````

### `process/mod.rs`

The commit `refactor(cli): the source folder process moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Processes:
//!  identities,
//!  trees,
//!  sockets,
//!  signals and quiet-time ledgers.
//! Why:
//!  The facts about processes are shared by locks and pushes.
````

### `merge/mod.rs`

The commit `refactor(cli): the source folder merge moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Merges:
//!  the word-level second pass,
//!  isolated merges and pull handling.
//! Why:
//!  Merge code shares fixtures and a journal,
//!  so it is kept together.
````

### `repair/mod.rs`

The commit `refactor(cli): the source folder repair moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Package-manager and toolchain repair after a worktree is created.
//! Why:
//!  Repair runs after worktree creation and has its own report.
````

### `service/mod.rs`

The commit `refactor(cli): the source folder service moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The resident commit service:
//!  protocol,
//!  server,
//!  client,
//!  journal and logging.
//! Why:
//!  The service is a mode of the one executable with a life of its own:
//! the operating system starts it on demand.
//!
//! The folder holds no layer that writes a unit file or asks a manager to start the commit service:
//! a command starts the service itself (`service_server_start_by_the_wrapper.rs`),
//! the unit templates and the provisioning that wrote them are deleted
//! (`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md`,
//! `:134` to `:143`),
//! and what still reads an earlier release's unit files is `service_server_earlier_release_units.rs`
//! over `the_earlier_releases_unit_files_and_their_markers.rs`.
//! What asks a manager at all is a stop of a unit that exists:
//! the two sockets a service stops,
//! over `systemd_dbus_the_calls_a_stop_asks.rs`.
````

### `shadow/mod.rs`

The commit `refactor(cli): the source folder shadow moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  The shadow repository and the replay of captured changes onto it.
//! Why:
//!  Commit preparation works on a shadow,
//!  so its helpers stay together.
````

### `transaction/mod.rs`

The commit `refactor(cli): the source folder transaction moves into the folders the placement data names` moved this folder.

````text
//! What:
//!  Durable transaction state:
//!  owner records,
//!  journal,
//!  phases and recovery.
//! Why:
//!  Every durable state shares one fail-closed recovery.
````
