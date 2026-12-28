# git-policy-cli-fuzz

Coverage-guided checks for the native monochromatic-git-policy-cli wrapper's pure boundaries.
The subject is `package/git-policy/cli/src`;
nothing here starts Git or touches a repository.

## Targets

### `global_arguments`

Runs `global_layout` over two views of every input:
the bytes split at NUL into arguments,
and the bytes mapped to real Git option,
command,
and boundary tokens.
It checks that the arguments are unchanged,
that the result is repeatable,
that the boundary token has the kind the outcome claims,
that the global prefix alone names no command,
and that nothing after a decided boundary changes the result.

### `config_loading`

Runs `classify_config_loading` over the same two views.
Skipping configuration skips policy,
so it checks that only native queries,
option errors,
and an independently restated list of inspection commands skip,
that an absent or unknown command never skips,
and that any `branch` or `tag` invocation gaining a mutating flag in first position requires configuration.

### `config_schema`

Builds a valid `monochromatic-git-policy-cli.config.jsonc` document from every input together with the settings it must parse to,
and compares the schema's result with that expectation.
For `security/forbidden-strings` the generator also writes `rulesFile` as a string or as an array of strings and
`{"path", "optional"}` objects,
with paths that hold a comma or a question mark (a configured path is never parsed as a list),
and the canonical restatement writes every file as an object with its `optional` flag.
Inputs that are UTF-8 are also parsed as written.
An accepted document must satisfy the registry-order and bound invariants
and survive being restated canonically.
A rejection must render as one `config-invalid` JSON line that decodes back to the same message.

The policy option keys the generator knows are listed in
`package/git-policy/cli/src/source_guard/fuzz_generator_policy_options.txt`,
which it embeds,
and the wrapper's own control `the_fuzz_configuration_generator_knows_every_policy_option` in
`package/git-policy/cli/src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/config_parse_value_tests.rs`
holds that list to the option keys `parse_config` accepts.
A policy or option the wrapper gains fails there,
and names this generator before a generated document reaches the schema.

### `wrapper_controls`

Runs wrapper-control removal and the wrapped-command lifecycle over four views of every input:
the bytes split at NUL into arguments,
the bytes mapped to commands,
Git options,
separators,
value options,
every wrapper control and hatch,
and near-misses of their spellings,
a `<command> <valueless options> -- <tokens>` list whose `--` is certainly Git's separator,
and the same tokens behind the first `MODE_BYTES` bytes,
little endian,
which choose a linked worktree or no repository
and the eleven other answers to the repository questions,
one bit each.
Removal must leave its input unchanged and be repeatable,
delete only whole tokens that spell a control or the commit hatch,
record exactly the effects the deleted tokens asked for,
find nothing more on a second pass,
and keep everything from the separator on.
The lifecycle runs with fixed repository answers and locations that do not exist on disk,
so it reads no configuration and starts no Git.
Whatever the arguments,
a forwarded command must not be a `git commit` without a dry-run or status-format option,
a `git push` without a dry-run option while the built-in content policy is on
unless the push asks Git for help and so publishes nothing,
or a `git add` in a worktree while that policy is on
(the fixed answers prepare no candidates,
so that policy cannot read them).
A worktree creation or possible alias run from a linked worktree is forwarded:
the executable settles the worktree copy around it.
An abort or skip form is judged by the operation its own word ends:
the fixed answers say whether that operation waits,
and whether the person's own work or an ignored or untracked file the restored tree tracks stands where its reset
writes,
so every answer its guard can give is reached.
A form that writes a tree is asked for the work an index mark hides,
and these answers cannot make that listing:
the subject's answer types keep their fields crate-private,
so a provider outside the crate cannot spell "nothing is hidden".
Such a form therefore stops as one whose facts are unavailable instead of being forwarded,
and the two questions behind that listing
(an untracked file at a path the tree writes,
and the entry a forced `git mv` writes over) are answered empty and reached by no mode.
A write of the settings every worktree shares is refused in a linked worktree,
naming the main checkout the fixed location puts beside it,
and left to Git where no other checkout shares them.
The dry-run options and the push help spellings are restated from Git's documentation instead of read from the subject's tables.

### `batch_reply`

Runs `read_batch_reply`,
the reader of one `git cat-file --batch` reply,
over two views of every input:
the bytes split at the first line feed into a request and a raw stream,
and the bytes mapped to a built reply together with the outcome it must have
(a canonical reply,
a missing notice,
a reply for another object,
content shorter or longer than declared,
a stream that ends early,
an overlong header,
a header Git never prints,
or a reply above the subject's `CONTENT_CEILING`,
alone,
followed by further bytes,
cut short,
without its terminator,
or for another object).
Reply content is file content,
so it may imitate a reply.
It checks that reading is repeatable,
that an accepted reply is byte for byte Git's canonical rendering of the returned value,
that a reply to a request by name names that object,
that bytes after the reply change nothing,
that no sampled proper prefix of an accepted reply is accepted,
that a skipped reply holds exactly its header and the bytes it declares,
that only a reply above the ceiling is skipped,
and that a refusal is one of the four reply failures.
The generator shortens the ceiling instead of staging it,
because the reader takes the ceiling as an argument.
The target reads in-memory bytes only;
the process that produces real replies is controlled beside the subject.

### `stage_listing`

Runs `parse_stage_records`,
the reader of `git ls-files --stage -z` output that a `git add` prediction lists before and after the add,
over the raw bytes,
and `staged_delta` over two listings built from them in Git's index order,
with conflict stages,
every mode,
and pathnames holding tabs,
spaces and bytes that are not UTF-8.
An accepted listing must be byte for byte Git's rendering of the returned records,
and a refusal must be a malformed listing or an unsupported mode.
The delta must equal one recomputed from sorted maps:
every pathname whose records differ,
with its records afterwards,
pathnames of the first listing first and new ones after them.

### `rules_file`

Runs `check_rules_file`,
the check of the `rulesFile` option of `security/forbidden-strings`,
over text inputs as written and over values built from path words
(separators,
`.`,
`..`,
drive prefixes,
backslashes and NUL).
The answer must be the refusal restated from the value's words in the documented order,
and an accepted value joined to a root must stay below it,
with only ordinary components.

### `final_newline`

Runs `normalized_final_newline`,
the `final-newline` rule that also decides what `git monochromatic-git-policy-cli fix` writes,
over raw bytes and over text built with a chosen number of trailing line feeds.
A file is left alone only when it is empty,
holds NUL,
is not UTF-8,
or already ends with exactly one LF;
a replacement keeps every byte before the trailing LF run,
ends with exactly one LF,
and is itself left alone.

### `owner_records`

Runs the copy owner token reader,
the readers of the owner token in a journal name and a temporary file name,
the transaction owner record reader
and the `/proc/<pid>/stat` start-time reader over raw bytes and over tokens,
names,
records and stat lines built from the input.
A copy's journal,
stage claim and temporary file name their owner in the file name
(`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/the_failure_and_the_item_names_of_ignored_file_copies/worktree_copy_owner.rs`),
which replaced the owner lock record that commit `ee30d244f6` removed with the settlement lock.
A built owner is restated by the subject's token encoder
and then edited once by one of a fixed list of field edits
(a PID of 0,
negative,
fractional,
beyond the integer range,
empty or text,
an empty birth identity,
an escape cut short,
not hexadecimal,
or not UTF-8,
a fourth field,
a missing namespace field,
and a plain letter respelled as its equal escape),
and the reader must return exactly the outcome the edit implies.
The built token must hold only characters a part of a file name can carry,
and the journal and temporary names built around it must give it back.
Any accepted token must have a positive PID and a non-empty birth identity,
and must parse back to itself after being restated.
Any text read as a journal or temporary name must end in its suffix and give a non-empty token without a dot;
a journal is read through its path's last component,
so a text ending with a separator names the component before it.
A transaction owner record is parsed as written
and restated;
an accepted one must have a positive safe PID and a non-empty identity.
A built stat line carries a command name holding spaces,
parentheses and `) ` sequences,
a process state,
and the start time in field 22;
the reader must return that start time for a running process,
nothing for a zombie or dead one,
and refuse a line without the start time or without a closing parenthesis.

### `index_lock_records`

Runs `parse_pid_file_text`,
the reader of a Git PID file,
and `parse_linux_stat`,
the reader of the start time in `/proc/<pid>/stat`,
over raw bytes and over text built from the input.
The index-lock evidence decides between waiting without limit and retiring a lock,
so what these two readers accept must mean one thing.
A built PID file chooses its prefix
(the accepted `pid `,
three near misses and a text that is not a PID),
its suffix
(none,
JavaScript whitespace,
and text that is not whitespace),
and its digits
(a positive value,
zero,
a leading-zero spelling,
a value past the safe integer range,
and text).
Only the accepted prefix with a whitespace-only suffix may read as a PID,
that PID is from 1 to the safe-integer bound,
and rewriting the accepted text as `pid <pid>` with one line feed gives the same PID back.
A built stat line chooses up to three command-name pieces
(spaces,
parentheses,
`) ` sequences and text that is not ASCII),
a process state,
and a start-tick field
(a positive value,
a value past the safe integer range,
and non-digits).
The last `)` ends the command name,
so the reader finds the state and the start time after it,
a start tick is only ever a value from 0 to the safe-integer bound,
and a state carries no space.

### `owner_claim_record`

Runs `decode`,
the reader of a single-owner claim file
(`package/git-policy/cli/src/converting_the_main_checkout/single_owner_claim_record.rs`),
over raw text and over claim files built from the input.
A built file chooses its first line
(the current folder spelling,
the earlier one,
the current one in capitals,
or the header with no folder name) and then one of six shapes:
a released claim,
the same followed by a line no reader acts on,
a whole owned claim,
the same followed by such a line,
an owned claim one field edit leaves naming no process
(a process id that names none,
an empty birth identity,
or no namespace line),
or a released line a trailing space makes a near miss.
A whole owned claim chooses whether its owner is a command's own removal or a forced removal's detached child,
which writes the act line and the moment the act began after the three owner lines,
and the edit shapes also write an act line with no moment,
a moment with no act line,
and an act line whose moment is empty.
Its process id is a positive one,
zero,
a negative one,
a fraction,
a value past the integer range,
a leading-zero spelling,
or text;
its birth identity is text holding quotes,
escapes,
a NUL,
a space,
the released marker and non-ASCII characters,
or empty;
its namespace is the released marker,
empty,
that text,
or the line is left out.
An accepted claim must name one of the two folder spellings,
a released claim or a process id of at least one with a non-empty birth identity,
and a namespace that is never the released marker,
the act and its moment arrive together or not at all,
and it must hold exactly its own record when restated here in the current spelling.
A hand-written file whose field ends in a carriage return is read without that carriage return,
because line splitting removes it,
so that record is not restated;
raw bytes still reach the decoder for the refusal rules and for panics.

### `dependent_version`

Runs the dependent-version planner's two text scanners over three views of every input.
The first builds a manifest from the input bytes:
members before and after one top-level `version` key,
chosen from look-alikes
(a nested `version` key,
`"version"` as a value,
escaped quotes,
slashes and closing brackets inside strings),
in a byte-chosen layout,
together with the text the rewrite must produce,
assembled from the same parts with the new version.
The rewrite must produce exactly that text.
The second splits the input at its first two NUL bytes into `from`,
`to`,
and raw manifest text.
A successful rewrite must replace exactly one occurrence of the quoted `from` with the quoted `to`,
and rewriting back must restore the input;
a refusal must be a manifest shape problem;
and when the manifest reader accepts the text and it holds exactly one plainly spelled
top-level version equal to `from`,
the rewrite must succeed and the reader must then see `to` with every other fact unchanged.
The third splits the input at its first NUL byte into a package name and source text,
and requires the specifier scan to agree with a restatement of its rule written with index loops,
including for an empty name.
The controls rewrite every generated layout of every single-byte fill,
every sequence of up to four manifest tokens,
and scan every sequence of up to four specifier tokens for three names.
The planted controls add three defects:
a nested `version` key rewritten,
a subpath import missed,
and an escaped quote that ends a string literal
(`package/git-policy/cli.container-tests/src/fuzz_controls_plants_dependent_version.rs`).

### `linter_output`

Runs `interpret_embedded_run`,
the reader of one in-process `monochromatic-lint` fix run that the Markdown policy trusts,
over two views of every input:
the bytes mapped to how the run ended
(a usable run,
or a failure with status 1,
status 2 or another status),
a fixed source and findings,
and the bytes mapped to findings with one planted corruption
(another rule,
no code,
an error severity,
no label,
a code without the `markdown/` prefix,
or a code with a suffix).
Only a usable run whose fixed source is not empty for a non-empty file,
and whose findings are all warnings of the selected rule with a position,
may be used,
and then exactly as stated,
with the position of the first label;
every other run must be refused with a reason that names the status,
the finding or the empty source.
The two size bounds are far above the input limit,
so a control builds the two oversized runs instead.

### `event_path`

Runs the event form of a pathname,
its standard base64,
and the rendered finding and fix-summary lines over raw bytes.
Git allows any byte in a name,
so a line must carry the readable text and,
for a name that is not UTF-8,
the exact bytes,
without breaking its JSON line.
The text is the lossy reading of the bytes,
`path` is that reading,
`pathBytes` is present exactly when the name is not UTF-8,
and the base64 holds `ceil(len / 3) * 4` characters and decodes back to the same bytes.
A line ends with exactly one line feed,
and a fix summary lists the base64 of every changed path,
the plain one first,
only when one of them is not UTF-8.

### `linter_config`

Runs `one_rule_configuration`,
which builds the single-rule linter configuration the Markdown policy runs,
over exclude patterns built from the input,
and reads the document back with an independent JSONC parser.
The repository chooses the patterns,
so none may change the document's structure:
it holds one block whose `files` is the shipped pattern list and whose `rules` holds one rule,
`markdown/lfs-image-url` at `warn`,
with exactly the chosen patterns as `exclude`.

### `dbus_reply`

Runs `decode_reply`,
the reply reader of the session bus client,
over raw bytes and over an error or method-return message built from the input.
The bytes come from a socket another process writes,
so the reader answers every input without panicking,
and an error name or a text it reports is never longer than the message it came from.
A built message chooses its reply serial,
whether it is a return or an error,
an error name and a first text,
and the reader gives back exactly those fields;
every prefix of that message is read without a panic as well.

### Verification records

The verification targets call the same readers as the commands.
Each target owns its named seed folder and dictionary.

- `commit_shape_log` checks that empty separators preserve commit boundaries and that a parsed path stays in one record.
- `commit_shape_trace` checks path identifiers and round trips accepted traces through the serializer.
- `policy_events` checks that ordinary output cannot change the events,
  conceal a sequence error or turn a trust warning into a policy event.
- `gate_record` accepts JSON objects,
  distinguishes other JSON values and rejects trailing non-JSON input.
- `controls_record` checks the recorded digest and sorted names.
  Changing the digest or retaining a non-string name cannot prove a match.

The test suite uses separate examples to prove that both successful and refused inputs reach the readers.
It leaves campaign seeds to the instrumented targets.
Neither evidence reader starts a job or changes a recorded result.

## Controls

`pants --no-pantsd export-codegen //package/git-policy/cli.fuzz:test` runs the generator controls.
They count that the generators reach every layout outcome,
both loading decisions,
non-default accepted configurations,
every way a command region is read,
every control effect,
a control spelling that survives as a value or path,
every ending of the lifecycle,
every reply kind and reply failure,
equal,
changed,
removed and new paths of a staged delta,
every `rulesFile` refusal,
every final-newline outcome,
accepted and refused owner tokens,
every claim outcome
(a released claim,
an owned claim,
the same held by a forced removal's child and a refusal),
running,
exited and malformed stat lines,
so an invariant that is never reached cannot pass unnoticed.

`pants --no-pantsd export-codegen //package/git-policy/cli.fuzz:test.planted` proves the invariants can fail.
It copies the subject and this package to a temporary directory,
plants one defect at a time
(a mutating `branch` letter accepted as presentation,
a bare `git` skipping configuration,
an unconsumed global option value,
`warn` read as `error`,
a rejected `landing` section,
a control spelling removed anywhere in a region read without a table,
keep-going removed without being recorded,
a forwarded real commit,
a publishing push that skips the manual-push gate,
object content accepted past its declared size,
a reply accepted for another object,
a changed path left out of the staged delta,
a `rulesFile` value with `..` accepted,
an owner token naming PID 0 accepted,
a claim naming PID 0 accepted,
the start time read from the field before it,
extra final line feeds kept),
and requires a generator control to fail for each.
Results are retained under `target/verification/planted-*`.
Removing a flag from a mutation list alone is not a usable plant:
unlisted `branch` and `tag` flags already require configuration.

The `fuzz_target!` input looks like a closure signature but is macro input grammar.

`pants --no-pantsd export-codegen //package/git-policy/cli.fuzz:format.rust` lays the Rust out as the root `rustfmt.toml` says,
with the `rustfmt` of the toolchain `chromapm.lock.json` names,
and `pants --no-pantsd export-codegen //package/git-policy/cli.fuzz:format.rust.check` is the check,
which changes nothing.
The check is part of `lint.types`,
which a push that touches this package runs.
Words after `--` do not reach these two tasks.

## The lockfile

`Cargo.lock` here must lock every package the subject locks,
at the same version.
A sidecar links the subject by path,
so it resolves the subject's whole dependency graph,
and a dependency the subject gains,
drops or moves makes this lock stale.
The subject's `lint.sidecar-locks`
(`package/git-policy/cli.container-tests/src/bin/check_sidecar_locks.rs`) fails on a lock that fell behind,
and the subject's container gate runs the same check before it builds anything;
the root `lint` still reaches this package's own `lint`,
which compiles the targets against the subject,
and the subject's own `lint` compiles this package with `lint.sidecar-compiles`
(`package/git-policy/cli.container-tests/src/bin/check_sidecar_builds.rs`),
so a type the subject publishes that moves fails the subject's own lint in the run that moved it
(issue 6683:
two fields moved and this package did not compile on `main` for two days,
while only the workflow below was red).

None of those three is a task a round runs.
A round runs the wrapper's check,
its Clippy and its tests on a rented machine,
and until 2026-12-04 none of them compiled this package:
the check call was `cargo check --locked --offline --all-targets` in the subject's own folder,
and this package was not even in the snapshot the machine unpacked.
So this package did not compile from 2026-12-02,
when the subject gained two `RepositoryFacts` items at `c8e41dd3ca`,
and the `forced_act_since` field of `ClaimRecord` at `47a3eef288`,
until the round that mended it on 2026-12-04,
while every check of the subject stayed green.
Now the rented check action compiles this package after the subject's own cargo line,
with the first command of this package's `lint.types` task,
and `package/git-policy/cli.container-tests/src/remote_prepare_sidecar_check.rs`
(`sidecar_check_lines_of`,
over `SIDECAR_CHECK_WORDS`) holds those words beside its own;
the action's snapshot carries this package's manifest,
lock,
sources,
targets,
example and seeds
(`sidecar_entries_of` in `package/git-policy/cli.container-tests/src/remote_prepare_snapshot_entries.rs`),
and `sidecar_words_and_action_lines_match_the_flag_terms` in
`package/git-policy/cli.container-tests/tests/remote_prepare_sidecar_terms_tests.rs` fails when the check action stops
naming this package,
when the words drift from this package's task,
or when the snapshot stops carrying the files its compile reads.
`pants --no-pantsd export-codegen //package/git-policy/cli.fuzz:lock.members` records the versions again,
and `lock.subject` seeds this lock from the subject's,
so both lock the same registry versions.

`.github/workflows/git-policy-cli-fuzz.yml` compiles this package against the subject
on every pull request and push that touches either one
(Note 2026-12-06T15:40:00-05:00:
that workflow was deleted this day,
and the `git-policy-cli-fuzz` check of `.github/workflows/push-checks.yml` compiles it instead,
on a push whose plan selects it:
when anything under this package,
`package/git-policy/cli`,
a crate it links by path,
or a shared input changed,
and on a day the scheduled run covers,),
by running `lint.types` through the Pants target CI uses
(`//package/git-policy/cli.fuzz:lint.types`).
So a stale lock and a subject change that moved a public type both fail CI before a campaign would have hit them;
the failure was measured in `doc/planning/catching-a-stale-fuzz-sidecar-lockfile.md`,
and the local path stays the root `lint` and this package's `lint`.

## Seeds, the dictionary and the corpus

A seed is an input the fuzzer starts from,
and each one spends its first `MODE_BYTES` bytes on the repository answers of the frontier view
and the rest on the argument list that view reads.
`src/seeds.rs` holds every seed as the answers it asks for and the arguments it spells,
and `Seed::bytes` writes the answers little endian in the width of `Mode` and separates the arguments with NUL,
so a seed's bytes are decided in one place
and a wider mode re-encodes every seed instead of leaving a byte count to a person.
`pants --no-pantsd export-codegen //package/git-policy/cli.fuzz:seed.write` writes `seed/wrapper_controls/` from that table
and prints what each seed asks for and spells.
`controls::tests::every_seed_spells_its_scenario` reads the files back,
fails while one disagrees with its entry,
and prints,
with `--nocapture`,
what every seed spells in both frontier views:
the raw bytes as arguments,
and the bytes as the tokens the generator maps them to.

`dictionary/controls.dict` holds the spellings the raw-bytes view is mutated towards,
so a command word or a wrapper control is reachable without the generator's byte table,
and `seed/wrapper_controls/` holds one named scenario per file,
which is why a seed's name is the scenario it must spell.

## Build bounds

Pants 2.34.0 ignores `timeout` on `adhoc_tool` targets.
The two build steps,
`_build_step_0` and `_build_step_1`,
are `shell_command` targets,
so their timeouts hold
(see [Pants ignores `adhoc_tool` timeout](../../../doc/troubleshooting/pants-adhoc-tool-timeout-is-ignored.md)).
`_build_step_1` has a 60-minute timeout,
above a clean checkout's 29-minute `//:prepareAndBuild` of this package on 2026-12-19
([the measured time](../../../doc/troubleshooting/pants-adhoc-tool-timeout-is-ignored.md#verified-workarounds)).
The package `build` target itself stays an `adhoc_tool` with an ignored `timeout`
and an empty command;
it runs those steps.
Other `adhoc_tool` targets in this file still carry an ignored `timeout`.

## Campaigns

`pants --no-pantsd run //package/git-policy/cli.fuzz:smoke` builds AddressSanitizer targets with the read-only nightly compiler,
runs the controls and Clippy in the same bounded container,
then fuzzes each target for 30 seconds without host mounts under the shared container bounds
(`default_container_limits` in `package/git-policy/cli.container-tests/src/fuzz_options_images.rs`:
2 CPUs,
512 PIDs),
and a 4,096-byte input limit
(`MAX_INPUT_BYTES` in the same file).
The containers that compile and lint the targets take more memory than the shared 2 GiB,
because cargo-fuzz asks for one code generator for the whole wrapper library:
the AddressSanitizer build of every target peaked at 4.71 GiB,
and at 2 GiB the kernel killed the compiler of `monochromatic-git-policy-cli`.
On 2026-12-25 an ordinary test build of that crate alone took 12.28 GiB on a rented machine,
so `BUILD_MEMORY` in the same file is 13g:
it holds one instrumented compiler with its Cargo driver,
and leaves the rest of GitHub's 16 GiB machine for the runner itself.
The build image sets `CARGO_BUILD_JOBS` to four (`BUILD_JOBS` in the same file),
build containers get four CPUs (`BUILD_CPUS`),
`cargo fuzz build` gets 16 codegen units (`BUILD_CODEGEN_UNITS`),
Clippy runs with `--no-deps` so it lints the fuzz crate alone,
and dependency crates build with `debug = false` through `[profile.release.package."*"]` in this package's `Cargo.toml`.
One job left each rustc one codegen thread and used one of the runner's four processors;
an 82-minute run ended on a full 20 GB disk with no green verdict.
On 2026-12-25 the whole smoke check ended green in 39 minutes on a rented machine of GitHub's size
(4 processors,
16 GiB):
the instrumented build took 17 of them.
The machine used at most 6.3 GiB,
and the check added 7 GB to its disk.
GitHub's job for it may take 180 minutes (`timeout-minutes` of `fuzz` in `.github/workflows/push-checks.yml`).
The containers that run a target keep the shared bound,
which the manifest's `memory` records beside `buildMemory`.
A target must exit 0 and report at least one executed unit.
A longer campaign passes the time per target after the task name,
for example `pants --no-pantsd run //package/git-policy/cli.fuzz:smoke -- --seconds-per-target=1800`;
the value is a whole number of seconds from 1 to 86,400,
and the manifest in the evidence directory records it.
`--targets=<name,...>` limits the run to the named targets.
Each target's standard output and standard error go straight to `stdout.log` and `stderr.log` in the evidence directory,
because a target such as `wrapper_controls` prints a line for every commit it forwards
(about 140 KiB per second measured on 2026-10-17),
which overflowed the earlier in-memory capture.
Corpora,
artifacts,
and logs are retained under `target/verification/campaign-*`.

Retain and replay minimized failures,
and convert them into deterministic tests beside the subject.
These targets do not cover real-Git resolution,
forwarding,
configuration file reading,
repository facts read from Git,
transaction recovery on disk,
or the management grammar.

### The base image

Both container images start from the newest CachyOS image this host's CPU can run,
always on its `latest` tag,
as `doc/decision/container-base-distro.md` decides.
`fuzz_command_base_image.rs` in `package/git-policy/cli.container-tests/src` picks the image,
pulls that tag once per campaign
(and says so when the registry cannot be reached,
continuing on the copy the host holds),
and hands the reference to each Containerfile's `CACHYOS_IMAGE` build argument.
The pull and the inspect that reads the pulled copy's ID each end at their own deadline,
sized in the same file:
120,000 ms for the pull,
from a measured cold pull of 12,222 ms that downloaded the registry's 423,793,231-byte layer,
and 60,000 ms for the ID read,
which took 25 ms on this host's store.
A pull its deadline ends is no verdict on the registry:
the campaign goes on from the copy the host holds when there is one,
saying the image and the deadline,
and stops with the pull's failure when there is none.
No image ID,
version tag or digest is written anywhere;
[Why it matters](../../../doc/troubleshooting/podman-build-from-a-bare-image-id.md#why-it-matters)
in the podman note explains how a sweep of the image store removes an image pinned by an ID,
which had broken this task once (issue 6694).
A host that is not x86-64 is refused with the resolver's own refusal,
because these Containerfiles are pacman-based and have no Alpine variant.

The instrumented build image installs nothing:
the CachyOS image already carries the compiler that build needs,
because `libfuzzer-sys` compiles its bundled C++ through the `cc` crate and links `libstdc++`
(its `build.rs`,
`build.cpp(true)` and `build.std("c++17")`),
and `rustc` links through `cc`.
A container of that image reports `gcc`,
`g++`,
`cc`,
`make`,
`ld` and `ar` on `PATH`,
so both the build image and the mount-free run image build offline.
Both Containerfiles are checked against this rule before podman reads them,
and the tests of `package/git-policy/cli.container-tests` cover the naming rules and the refusals.

## Owner answers of 2026-11-10

- Asked whether the wrapper's checked-in fuzz seeds should be replayed in normal tests,
  the owner answered at 2026-11-10T08:24:33-05:00:
  "Leave them to campaigns".
  So the seeds stay a fuzz-campaign input and no normal test replays them.
