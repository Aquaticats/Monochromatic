# Running the `git` program for reading Git status in a prompt (2026-12-20)

Not final and not approved.
No recommendation is made and no candidate is scored in this file.
This file holds one candidate's ledger row,
its outcome at each screening hard gate,
and targeted source evidence,
each as evidence records for the choosing-technology skill.
Only the project declares work complete (rule `SGO`).
Claims about Git's behavior rest on Git source at tag `v2.56.1`
or on a real invocation named in the record;
measured timings are quoted from the brief and [the planning record][planning] and were not rerun;
no stand-in is used.

## What was done, checked and left open

- Done:
  read [rules-every-pi-brief-carries.md][brief-rules],
  [choosing-technology][skill],
  [the planning record][planning],
  [the Starship timeout incident][incident],
  [the older wrapper timeout record][wrapper-timeout],
  and the wrapper package README and source;
  ran plain `git --version`;
  cloned Git tag `v2.56.1` into the scratch clone;
  read its status documentation,
  status collection and printing source,
  index,
  directory,
  fsmonitor,
  submodule,
  worktree,
  config,
  reference,
  split-index and sparse-index source,
  license and build files,
  status tests,
  CI workflows and maintenance records;
  sampled GitHub metadata,
  the 10 most recently updated pull requests,
  and commits in the window 2025-12-20 to 2026-12-20 with `gh`.
- Checked:
  source paths and line ranges cited in every evidence record;
  the three readings in the brief against Git source,
  the wrapper source and the repository records.
  No Git status,
  test,
  build,
  benchmark or script of the candidate was run.
  No timing was taken.
  Source inspection commands exited 0.
- Left open:
  no candidate execution or measurement;
  the execution manifest is written and not run;
  finalist validation,
  scoring and recommendation are not done;
  GitHub issues are disabled for `git/git`,
  and the mailing list archive was not enumerated;
  the local installed binary's package metadata,
  build flags and checksum were not inspected beyond `git --version`;
  the `sha1collisiondetection` submodule was not fetched by the shallow clone;
  the PGP signature on tag `v2.56.1` was read but not verified;
  no second reviewer checked this file.
- Who checked:
  this Pi run wrote and checked this file.
  No second reviewer or independent check ran.

## Shared evidence fields

Every evidence record in this file inherits these fields unless it states otherwise.

- Candidate and exact version:
  Git,
  `https://github.com/git/git`,
  tag `v2.56.1`,
  annotated tag object `766ce5124ba61f18476de30c3b3cc8ee846eeb34`,
  pointing at commit `03b41523c576f26ad34085378717a0c1b287470f`,
  committed 2026-10-23T09:18:14+02:00,
  subject `Git 2.56.1`;
  tag object tagged 2026-10-26T10:48:42-07:00 by Junio C Hamano
  and holding a PGP signature block that this run did not verify.
  The candidate use is the program `git` started as a child process
  and its `git status --porcelain=v2` output.
  Plain `git --version` on this machine printed:
  `git version 2.56.1` followed by `monochromatic-git-policy-cli 0.6.1-alpha.121, shadowing git at /usr/bin/git`.
- Clone location used for inspection:
  `~/temp/agent/pi-vet-running-git-for-reading-git-status-in-a-prompt-1-scratch/git`.
  This is a process record of where the read-only inspection ran,
  not a source reference.
  Source references name the upstream repository path and commit.
- Discovery source:
  the owner requirement record
  [`doc/planning/bash-prompt-to-replace-starship.md`](../planning/bash-prompt-to-replace-starship.md),
  section `What is still to choose`,
  item `How a segment gets its value`,
  which names reading Git in process or through `git`;
  [the handover](../handover/bash-prompt-to-replace-starship.md),
  section `Runs still going`;
  [the older wrapper timeout record](../troubleshooting/starship-cli-git-command-timeout.md),
  which records Starship executing external `git`;
  and general knowledge of Git.
  This is not broad discovery:
  the candidate comes from general knowledge and repository precedent,
  so the skill's check-in before broad discovery does not apply.
  No registry or web enumeration was run for candidate discovery.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement
  (Starship's in-process `gix` status path);
  high-trust execution inside the owner's prompt path
  (a child process in a user's repository);
  native boundary
  (compiled C and optional Rust executable).
- Environment:
  Linux x86-64,
  CachyOS host;
  source reads ran directly on the host without a container or VM;
  GitHub reads ran with `gh`;
  access date 2026-12-20.
- Container or VM image and digest for source checks:
  not applicable;
  no container or VM was started.
  The planned image for a future execution is in section `Execution manifest (not run)`.
- Environment boundaries for source checks:
  read-only file reads and `gh` GET requests;
  no candidate status,
  build,
  test,
  binary or script was run;
  `git --version` and the source clone used plain `git`;
  no write went to GitHub or any other service;
  no credentials were read or printed.
- Exit status and elapsed time:
  source inspection commands exited 0;
  worktree clone and `gh` metadata commands exited 0;
  no candidate command was timed.
- Score fields:
  not applicable.
  This file scores nothing:
  no criterion,
  weight,
  rating,
  confidence,
  score effect or sensitivity range applies.

## Candidate ledger row

### Running the `git` program

- Candidate:
  Git at tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`,
  annotated tag object `766ce5124ba61f18476de30c3b3cc8ee846eeb34`.
  The installed machine prints `git version 2.56.1` from plain `git`.
  Remote tags also name later release candidates
  (`v2.98.0-rc0`,
  `v2.98.0-rc1`,
  `v2.98.0-rc2`),
  and the default branch at 2026-12-20 carries later release work;
  the candidate pin remains the installed release `v2.56.1`.
- Discovery source:
  planning record section `What is still to choose`,
  handover section `Runs still going`,
  and wrapper timeout record section `Symptom`.
- Base category:
  inspectable open-source local technology.
- Overlays:
  incumbent dependency replacement;
  high-trust prompt execution;
  native boundary.
- Screening result:
  no screening hard gate failed.
  Targeted source evidence is recorded in this file.
  No finalist validation or execution was run.
  No score is assigned and no recommendation is made.

## Screening hard-gate outcomes

Each item is a screening hard gate from the skill.
The evidence record named in each item carries the source citations.

- Category mismatch:
  **pass**.
  `git status --porcelain=v2` reports working tree and index status in a stable machine format,
  including branch headers and optional stash count (E-01).
- Hard-constraint failure:
  **pass** with limits by source.
  Asynchronous use:
  the candidate is a one-shot process the caller can start per prompt or segment
  and signal or kill,
  and it stays synchronous only inside its own process (E-02,
  E-03).
  Git status markers:
  staged,
  modified,
  deleted,
  untracked,
  renamed,
  conflicted and stash states are reported by source (E-01).
  The first version's Git status is covered by porcelain v2 with `--branch` and `--show-stash`;
  operation in progress is not printed by porcelain v2
  and needs the long format or another read (E-01).
  Rust program and no process left between prompts:
  the prompt program needs no Git crate or link,
  and the status process exits after printing;
  exceptions in design are per-submodule child processes
  and an fsmonitor daemon or hook when the user enables `core.fsmonitor` (E-02,
  E-06).
  Linux x86-64:
  the installed plain `git` reports version 2.56.1 on this machine (shared fields).
- Incompatible license or terms:
  **pass** for separate child-process use with a license boundary.
  Git is GPL-2.0-only with some LGPL-2.1-or-later and other-licensed files;
  the repository is LGPL-3.0-or-later.
  No Git source is linked or redistributed into the prompt program.
  Bundling or linking Git would need a different license review (E-05).
- Required source unavailable:
  **pass** with one clone limit.
  Git source,
  documentation and tests are available at the cited tag.
  One submodule,
  `sha1collisiondetection`,
  was not fetched by the shallow clone;
  an in-tree `sha1dc/` copy is the default fallback
  and the submodule URL is recorded (E-06,
  E-07).
- High-trust code proprietary or uninspectable:
  **pass**.
  The status,
  index,
  directory,
  fsmonitor,
  submodule and build source is inspectable C and Rust source in the repository
  (E-01 to E-08).
- Native,
  Wasm or prebuilt provenance cannot be mapped to source:
  **pass** with one local-binary limit.
  The Git source builds a native executable from checked-out C and optional Rust source,
  and tag `v2.56.1` maps to commit `03b41523c576f26ad34085378717a0c1b287470f`.
  The installed distro binary's package build flags and checksum were not inspected beyond its version string (E-07).
- Build provenance is unknown:
  **pass** for the candidate's own source build and for the prompt program.
  The repository does not build Git;
  running `git` adds no build input to the prompt program.
  Git's own `Makefile`,
  `meson.build`,
  `Cargo.toml`,
  `INSTALL` and CI define its build (E-06,
  E-07,
  E-08).
- Security boundary required by use cannot be established:
  **pass** with limits.
  Status reads the working tree,
  index,
  objects,
  refs,
  configuration and ignore files;
  it may spawn one `git status --porcelain=2` child per submodule entry,
  may run a configured fsmonitor hook or start its daemon,
  and writes the index unless optional locks are disabled.
  Its source has no network path on the status path itself (E-02,
  E-03,
  E-04).
- Reproducible validation has no inspectable path:
  **pass** by source without a run.
  Status tests and CI jobs are inspectable,
  and the execution manifest is written in section `Execution manifest (not run)`.
  No candidate test or build was executed (E-08,
  section `Execution manifest (not run)`).
- Required platform or browser unsupported:
  **pass** by source without a run.
  The installed plain `git` is 2.56.1 on Linux x86-64;
  the candidate is a command-line process with no browser surface (shared fields,
  E-08).

## Targeted source evidence

### E-01 States reported and the work behind each state

- Candidate and exact version:
  Git at tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`.
- Claim and decision relevance:
  this settles which Git states a status read reports and from what work,
  for the owner's Git branch and Git status segments.
  `git status --porcelain=v2` reports staged entries from the index-versus-HEAD diff,
  modified,
  deleted and type-changed entries from the working-tree-versus-index diff,
  renamed and copied entries from diff rename detection,
  untracked entries from the directory walk,
  conflicted entries from index stages,
  branch and detached-head headers and ahead or behind counts with `--branch`,
  and a stash count with `--show-stash`.
  Operation-in-progress state is detected by `wt_status_get_state`
  but printed only in the long format,
  not in porcelain v2.
- Gate and status:
  targeted source evidence for category fit and hard-constraint fit;
  outcome **pass** with the limits named in the Outcome field.
- Primary URL,
  document section and access date:
  [git-status documentation][doc-status] sections `OPTIONS`,
  `Porcelain Format Version 2`,
  `Branch Headers` and `Stash Information`;
  [wt-status.c][src-wt-status],
  [builtin/commit.c][src-commit],
  [remote.c][src-remote],
  [submodule.c][src-submodule];
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  the documentation and source agree that porcelain v2 has optional headers in response to options,
  and entries in undefined order across changed,
  unmerged,
  untracked and ignored line types.
  `status.aheadBehind` is ignored by porcelain v2:
  `finalize_deferred_config` keeps the full ahead/behind default for porcelain formats,
  and `t/t7064-wtstatus-pv2.sh:463-468` asserts that config value has no effect there.
  `status.branch` is likewise deferred only outside porcelain formats,
  so `--branch` is needed for branch headers.
  The stash line appears only when `--show-stash` (or `status.showStash` config) is set
  and count is nonzero.
  Operation in progress is absent from `wt_porcelain_v2_print`;
  the long format prints sentences for merge,
  am,
  rebase,
  cherry-pick,
  revert and bisect through `wt_longstatus_print_state`,
  which `wt_longstatus_print` calls at `wt-status.c:2029`.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `Documentation/git-status.adoc:17-23`:
    status compares index against HEAD,
    working tree against index,
    and untracked paths.
  - `Documentation/git-status.adoc:305-327`:
    `--branch` headers and `--show-stash` line format.
  - `Documentation/git-status.adoc:338-421`:
    v2 ordinary `1`,
    rename `2`,
    unmerged `u`,
    untracked `?` and ignored `!` lines.
  - `builtin/commit.c:1629-1638` and `builtin/commit.c:1655-1666`:
    read and refresh index,
    hold optional index lock,
    collect status,
    update index if able,
    print,
    and return 0.
  - `wt-status.c:865-888`:
    `wt_status_collect` calls worktree diff,
    initial or index diff,
    untracked walk,
    and state detection in that order.
  - `wt-status.c:460-525` and `wt-status.c:547-605`:
    diff callbacks record worktree and index status,
    submodule state,
    renames with score,
    and unmerged stage masks.
  - `wt-status.c:639-664` and `wt-status.c:666-710`:
    worktree diff calls `run_diff_files` with `dirty_submodules = 1`;
    index diff calls `run_diff_index` with `DIFF_INDEX_CACHED`
    and recursive sparse-dir handling.
  - `wt-status.c:806-850`:
    untracked collection calls `fill_directory`
    and filters through `index_name_is_other`.
  - `wt-status.c:1001-1019`:
    stash count iterates reflog entries of `refs/stash`.
  - `wt-status.c:2335-2392`:
    v2 branch headers print `branch.oid`,
    `branch.head` with `(initial)`,
    `(detached)` or branch name,
    `branch.upstream`,
    and `branch.ab` with ahead and behind counts or `?`.
  - `wt-status.c:2397-2404` and `wt-status.c:2658-2693`:
    v2 prints optional branch and stash headers,
    then changed,
    unmerged,
    untracked and ignored entries,
    with no state sentence.
  - `wt-status.c:2544-2621`:
    unmerged entries print `u` and stage modes and object names,
    mapping stage masks to `DD`,
    `AU`,
    `UD`,
    `UA`,
    `DU`,
    `AA` and `UU`.
  - `wt-status.c:1925-1990`:
    `wt_status_get_state` checks merge,
    rebase-apply and rebase-merge directories,
    `CHERRY_PICK_HEAD`,
    `REVERT_HEAD`,
    sequencer state,
    `BISECT_LOG` and sparse checkout;
    `wt_longstatus_print_state` prints those sentences only in long format.
  - `remote.c:2249-2311` and `remote.c:2333-2348`:
    ahead and behind counts come from an in-process left-right revision walk over the branch and upstream commits.
  Excerpts:
```text
# git Documentation/git-status.adoc:314-327
|`# branch.oid <commit> \| (initial)`     |Current commit.
|`# branch.head <branch> \| (detached)`   |Current branch.
|`# branch.upstream <upstream-branch>`    |If upstream is set.
|`# branch.ab +<ahead> -<behind>`         |If upstream is set and
					  the commit is present.
|===

Stash Information
^^^^^^^^^^^^^^^^^

If `--show-stash` is given, one line is printed showing the number of stash
entries if non-zero:

    # stash <N>
```
```text
# git wt-status.c:2343-2364
	fprintf(s->fp, "# branch.oid %s%c",
			(s->is_initial ? "(initial)" : oid_to_hex(&s->oid_commit)),
			eol);

	if (!s->branch)
		fprintf(s->fp, "# branch.head %s%c", "(unknown)", eol);
	else {
		if (!strcmp(s->branch, "HEAD")) {
			fprintf(s->fp, "# branch.head %s%c", "(detached)", eol);

			if (s->state.rebase_in_progress ||
			    s->state.rebase_interactive_in_progress)
				branch_name = s->state.onto;
			else if (s->state.detached_from)
				branch_name = s->state.detached_from;
			else
				branch_name = "";
		} else {
			branch_name = NULL;
			skip_prefix(s->branch, "refs/heads/", &branch_name);

			fprintf(s->fp, "# branch.head %s%c", branch_name, eol);
		}
```
```text
# git wt-status.c:2664-2693
	if (s->show_branch)
		wt_porcelain_v2_print_tracking(s);

	if (s->show_stash)
		wt_porcelain_v2_print_stash(s);

	for (i = 0; i < s->change.nr; i++) {
		it = &(s->change.items[i]);
		d = it->util;
		if (!d->stagemask)
			wt_porcelain_v2_print_changed_entry(it, s);
	}

	for (i = 0; i < s->change.nr; i++) {
		it = &(s->change.items[i]);
		d = it->util;
		if (d->stagemask)
			wt_porcelain_v2_print_unmerged_entry(it, s);
	}

	for (i = 0; i < s->untracked.nr; i++) {
		it = &(s->untracked.items[i]);
		wt_porcelain_v2_print_other(it, s, '?');
	}

	for (i = 0; i < s->ignored.nr; i++) {
		it = &(s->ignored.items[i]);
		wt_porcelain_v2_print_other(it, s, '!');
	}
}
```
- Command and environment:
  `rg -n`,
  `nl -ba`,
  `sed` and `git cat-file` source reads in the clone;
  Linux x86-64 host without a container or VM;
  exit status 0;
  source reads not timed;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  Staged,
  modified,
  deleted,
  type-changed,
  renamed,
  copied,
  untracked,
  ignored and conflicted entries are reported from the diffs,
  directory walk and index stages named in the source ranges.
  Untracked entries use the configured mode;
  the default `normal` mode reports an untracked directory as one `? dir/` entry,
  while `--untracked-files=all` lists individual files inside it.
  The branch headers report the branch name,
  a detached head,
  the current commit or `(initial)`,
  upstream name,
  and ahead and behind counts when `--branch` is passed.
  The stash count is reported only with `--show-stash` (or config) and is omitted at zero.
  An operation in progress is detected from repository state files and refs,
  but `git status --porcelain=v2` has no header or line for it;
  only the long format prints merge,
  rebase,
  cherry-pick,
  revert,
  am and bisect sentences.
  In porcelain v2 a rebase shows a detached `(detached)` head
  and any conflicts as `u` entries,
  and a caller wanting the operation state needs the long format
  or separate state-file reads.

### E-02 What a status read costs in its design

- Candidate and exact version:
  Git at tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`.
- Claim and decision relevance:
  this settles what a status read reads and walks,
  whether it uses index stat data,
  the untracked cache and a file-system monitor,
  and how many threads or processes it starts,
  for the prompt latency and process-lifetime requirements.
  No timing is measured in this record;
  it records the design cost from source.
- Gate and status:
  targeted source evidence for hard-constraint fit,
  performance design and security boundary;
  outcome **pass with limits**.
- Primary URL,
  document section and access date:
  [git-status documentation][doc-status] section `BACKGROUND REFRESH`
  and `UNTRACKED FILES AND PERFORMANCE`;
  [git documentation][doc-git] sections `--no-optional-locks` and `GIT_OPTIONAL_LOCKS`;
  [builtin/commit.c][src-commit],
  [wt-status.c][src-wt-status],
  [read-cache.c][src-read-cache],
  [preload-index.c][src-preload-index],
  [statinfo.c][src-statinfo],
  [dir.c][src-dir],
  [fsmonitor.c][src-fsmonitor],
  [fsmonitor-ipc.c][src-fsmonitor-ipc],
  [fsmonitor-settings.c][src-fsmonitor-settings],
  [diff-lib.c][src-diff-lib],
  [submodule.c][src-submodule],
  [remote.c][src-remote],
  [pager.c][src-pager],
  [git.c][src-git];
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  the documentation says status refreshes the index and writes it by default,
  and recommends `git --no-optional-locks status` for background scripts.
  The documentation also says untracked cache and fsmonitor avoid directory searches,
  and that `--untracked-files=no` is the fastest option.
  Source confirms that the main status command is a builtin run in the same process,
  with no external diff-index or diff-files command.
  Child processes still arise from submodule dirty checks
  and from fsmonitor when configured.
  On the measured checkout of 41,834 tracked files,
  the given configuration has `core.untrackedCache` true and `core.fsmonitor` false;
  by source the untracked cache extension is used,
  while fsmonitor returns at its disabled branch without querying a hook or daemon.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `builtin/commit.c:1629-1638` and `builtin/commit.c:1655-1666`:
    `repo_read_index`,
    `refresh_index` with quiet and unmerged flags,
    optional index lock,
    `wt_status_collect`,
    `repo_update_index_if_able`,
    and `wt_status_print`.
  - `wt-status.c:865-888`:
    collect calls worktree diff,
    initial or index diff,
    untracked walk,
    and state detection.
  - `read-cache.c:1546-1556`:
    `refresh_index` calls `preload_index` and then loops over all cache entries.
  - `preload-index.c:23-30` and `preload-index.c:106-166`:
    `core.preloadindex` defaults true,
    threads are `cache_nr / 500`,
    capped at 20,
    and joined before return.
  - `read-cache.c:1376-1457`:
    each unmarked entry is `lstat`ed,
    compared through `ie_match_stat`,
    and scanned when stat differs or the entry is racy.
  - `statinfo.c:64-105`:
    `match_stat_data` compares mtime,
    ctime when trusted and check-stat is on,
    uid,
    gid,
    inode,
    device,
    and size.
  - `read-cache.c:318-357`:
    mode,
    type,
    executable bit and gitlink checks join the stat comparison.
  - `read-cache.c:392-450`:
    skip-worktree,
    `CE_VALID` and fsmonitor-valid entries can skip the worktree check;
    racy entries read file content in `ce_modified_check_fs`.
  - `read-cache.c:1760-1794`:
    index extensions read include cache tree,
    resolve undo,
    split-index `link`,
    untracked cache,
    fsmonitor and sparse-index indicator.
  - `read-cache.c:1959-1980`:
    split index,
    untracked cache and fsmonitor config are applied after reading the index.
  - `read-cache.c:2284-2304`:
    index read threads default to one unless `index.threads` config asks for more.
  - `read-cache.c:2395-2436`:
    a split index reads `sharedindex.<oid>` from the same Git directory.
  - `wt-status.c:639-664`:
    the worktree diff sets `dirty_submodules = 1`
    and passes ignore-submodule `none` unless configured;
    `run_diff_files` runs in process.
  - `diff-lib.c:88-107`:
    for a gitlink entry,
    `match_stat_with_submodule` calls `is_submodule_modified`
    unless the submodule is ignored or dirty checks are off.
  - `submodule.c:1880-1956`:
    `is_submodule_modified` starts a `git status --porcelain=2` child with `start_command`,
    reads its output,
    and reaps it with `finish_command`.
  - `wt-status.c:806-850`:
    untracked collection calls `fill_directory` unless untracked files are off.
  - `dir.c:277-299` and `dir.c:3154-3182`:
    `fill_directory` calls `read_directory`,
    which validates the untracked cache and walks the tree.
  - `dir.c:2529-2574`:
    `valid_cached_dir` trusts fsmonitor-valid directory cache when fsmonitor is on,
    otherwise `lstat`s the directory and compares racy stat data.
  - `dir.c:2576-2600` and `dir.c:2703-2747`:
    invalid directories are opened with `opendir` and walked recursively.
  - `dir.c:3487-3500`:
    standard excludes load `core.excludesFile`,
    the default XDG ignore file,
    and `$GIT_DIR/info/exclude` beside per-directory `.gitignore`.
  - `environment.c:155-162`:
    the default excludes file is `$XDG_CONFIG_HOME/git/ignore`.
  - `fsmonitor.c:506-575` and `fsmonitor-ipc.c:58-112`:
    with IPC mode the read can start `git fsmonitor--daemon start`;
    with hook mode `fsmonitor.c:159-188` runs the configured hook through a shell with `capture_command`.
  - `fsmonitor-settings.c:103-146`:
    `core.fsmonitor=false` selects disabled,
    `true` selects IPC,
    and a string selects the hook path.
  - `remote.c:2249-2311`:
    ahead and behind counts run an in-process left-right revision walk,
    not a child command.
  - `builtin/commit.c:1256-1292`:
    porcelain v2 keeps `AHEAD_BEHIND_FULL` by default.
  - `git.c:510-530` and `git.c:754-790`:
    the builtin returns from the command function in the same process
    and exits with its status;
    `pager.c:93-98` selects no pager when stdout is not a terminal.
  - `Documentation/git-status.adoc:458-469`:
    default status refreshes and writes the index;
    background scripts should use `git --no-optional-locks status`.
  - `Documentation/git-status.adoc:500-520`:
    untracked cache stores per-directory results in `.git/index`;
    fsmonitor avoids searching modified directories.
  - `read-cache.c:2775-2784`:
    `repo_update_index_if_able` writes the index when changed or racy
    and rolls the lock back otherwise.
  - `builtin/commit.c:1634-1637` and `environment.c:228-231`:
    the optional index lock is taken only when `GIT_OPTIONAL_LOCKS` is not false,
    and it defaults to true.
  - `Documentation/git.adoc:191-193` and `Documentation/git.adoc:1024-1030`:
    `--no-optional-locks` sets `GIT_OPTIONAL_LOCKS=0`
    and prevents the status index refresh side effect.
  Excerpts:
```text
# git builtin/commit.c:1629-1638
	repo_read_index(the_repository);
	refresh_index(the_repository->index,
		      REFRESH_QUIET|REFRESH_UNMERGED|progress_flag,
		      &s.pathspec, NULL, NULL);

	if (use_optional_locks())
		fd = repo_hold_locked_index(the_repository, &index_lock, 0);
	else
		fd = -1;
```
```text
# git read-cache.c:1551-1556
	preload_index(istate, pathspec, 0);
	trace2_region_enter("index", "refresh", NULL);

	for (i = 0; i < istate->cache_nr; i++) {
```
```text
# git preload-index.c:23-30
/*
 * Mostly randomly chosen maximum thread counts: we
 * cap the parallelism to 20 threads, and we want
 * to have at least 500 lstat's per thread for it to
 * be worth starting a thread.
 */
#define MAX_PARALLEL (20)
#define THREAD_COST (500)
```
```text
# git submodule.c:1905-1915
	strvec_pushl(&cp.args, "status", "--porcelain=2", NULL);
	if (ignore_untracked)
		strvec_push(&cp.args, "-uno");

	prepare_submodule_repo_env(&cp.env);
	cp.git_cmd = 1;
	cp.no_stdin = 1;
	cp.out = -1;
	cp.dir = path;
	if (start_command(&cp))
		die(_("Could not run 'git status --porcelain=2' in submodule %s"), path);
```
```text
# git dir.c:2543-2553
	if (!(dir->untracked->use_fsmonitor && untracked->valid)) {
		if (lstat(path->len ? path->buf : ".", &st)) {
			memset(&untracked->stat_data, 0, sizeof(untracked->stat_data));
			return 0;
		}
		if (!untracked->valid ||
			match_stat_data_racy(istate, &untracked->stat_data, &st)) {
			fill_stat_data(&untracked->stat_data, &st);
			return 0;
		}
	}
```
- Command and environment:
  `rg -n`,
  `nl -ba` and `sed` source reads in the clone;
  measured checkout facts quoted from the brief and planning record;
  Linux x86-64 host without a container or VM;
  exit status 0;
  source reads not timed;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  A status read loads the index and its extensions,
  refreshes stat data for every index entry with up to 20 preload `lstat` threads by default,
  diffs worktree against index and index against HEAD in process,
  walks directories for untracked entries with the untracked cache when present,
  and computes ahead and behind counts in process when `--branch` is used.
  It reads configuration and ignore files,
  skips skip-worktree and sparse-index entries as marked,
  and writes the refreshed index unless optional locks are disabled.
  The main command is one process,
  with one `git status --porcelain=2` child per gitlink entry encountered by the worktree diff
  and a configured fsmonitor hook or daemon when `core.fsmonitor` is enabled.
  On the measured checkout the untracked cache is on and fsmonitor is off,
  so the design uses the untracked cache and no fsmonitor child or daemon.
  No pager starts when stdout is a pipe.
  In addition,
  on this machine plain `git` is the wrapper program named in the shared fields,
  so each plain `git` call also pays wrapper startup and its forwarding work;
  the wrapper's cost for one older call is recorded in [the older wrapper timeout record][wrapper-timeout].

### E-03 Stopping a read and telling an unfinished read from a finished one

- Candidate and exact version:
  Git at tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`.
- Claim and decision relevance:
  this settles how a read is stopped before it finishes,
  what the caller gets then,
  and whether an unfinished read can be told from a finished one,
  for the prompt's no-process-left-running and timeout behavior.
  The Starship timeout incident in [the Starship timeout incident][incident]
  is the case where a cut-off scan left a changed tree looking clean;
  this record states what Git gives a caller that stops it.
- Gate and status:
  targeted source evidence for hard-constraint fit,
  security boundary and integration design;
  outcome **pass with limits**.
- Primary URL,
  document section and access date:
  [builtin/commit.c][src-commit],
  [wt-status.c][src-wt-status],
  [git.c][src-git],
  [common-main.c][src-common-main],
  [usage.c][src-usage],
  [tempfile.c][src-tempfile],
  [sigchain.c][src-sigchain],
  [common-init.c][src-common-init],
  [environment.c][src-environment],
  [git documentation][doc-git] sections `--no-optional-locks` and `GIT_OPTIONAL_LOCKS`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  Git's status command option table and collect loops have no timeout or cancellation switch.
  The caller stops it by sending a signal or closing the read end of its stdout pipe.
  Git installs common signal cleanup handlers only after a tempfile is activated,
  which for status happens when the optional index lock is taken.
  Those handlers remove temp files and re-raise the original signal;
  they do not print a completion marker or flush user output.
  A SIGKILL cannot run handlers and can leave the optional `index.lock` behind.
  `GIT_OPTIONAL_LOCKS=0` or `--no-optional-locks` avoids taking that lock and writing the index.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `builtin/commit.c:1548-1600`:
    the status option table has no timeout,
    cancellation or interrupt option.
  - `builtin/commit.c:1655-1666`:
    all collection finishes before `wt_status_print`,
    and `cmd_status` returns 0 after print.
  - `wt-status.c:658-664` and `wt-status.c:2658-2693`:
    v2 output is written as headers and loops of entries with `fprintf`,
    with no end marker,
    count trailer or checksum.
  - `wt-status.c:2695-2724`:
    `wt_status_print` switches on the format and returns after printing;
    it writes no completion line.
  - `wt-status.c:144-167`:
    `s->fp` is `stdout`.
  - `git.c:510-530`:
    after the builtin returns,
    non-pipe stdout is flushed and checked,
    while FIFO and socket stdout returns 0 without that check;
    `git.c:786-790` exits with the returned status.
  - `common-main.c:8-12` and `common-exit.c:12-25`:
    the process exits with the command's status.
  - `usage.c:82-88`:
    `die` prints to stderr and exits 128.
  - `tempfile.c:93-98` and `tempfile.c:112-124`:
    the signal handler removes active temp files,
    pops itself and re-raises the signal;
    it is installed with the common signal list on first tempfile activation.
  - `sigchain.c:45-52`:
    common signals are `SIGINT`,
    `SIGHUP`,
    `SIGTERM`,
    `SIGQUIT` and `SIGPIPE`.
  - `common-init.c:27-35`:
    Git restores `SIGPIPE` to default at startup.
  - `tempfile.c:135-151` and `lockfile.c:182-189`:
    lock files are tempfiles and activate the cleanup handlers.
  - `builtin/commit.c:1634-1637` and `environment.c:228-231`:
    the index lock is taken only when optional locks are enabled,
    which defaults to true.
  - `read-cache.c:2775-2784`:
    the refreshed index is written when the lock exists and the index changed or is racy.
  - `Documentation/git.adoc:191-193` and `Documentation/git.adoc:1024-1030`:
    `--no-optional-locks` or `GIT_OPTIONAL_LOCKS=0` suppresses optional lock operations,
    including the status index refresh.
  - `read-cache.c:1551-1562` and `preload-index.c:144-166`:
    the refresh loop runs over every cache entry and joins all preload threads without checking an interrupt flag;
    no cancellation check exists in the status collect paths.
  Excerpts:
```text
# git builtin/commit.c:1655-1666
	wt_status_collect(&s);

	if (0 <= fd)
		repo_update_index_if_able(the_repository, &index_lock);

	if (s.relative_paths)
		s.prefix = prefix;

	wt_status_print(&s);
	wt_status_collect_free_buffers(&s);

	return 0;
```
```text
# git wt-status.c:2658-2693
static void wt_porcelain_v2_print(struct wt_status *s)
{
	struct wt_status_change_data *d;
	struct string_list_item *it;
	int i;

	if (s->show_branch)
		wt_porcelain_v2_print_tracking(s);

	if (s->show_stash)
		wt_porcelain_v2_print_stash(s);

	for (i = 0; i < s->change.nr; i++) {
		it = &(s->change.items[i]);
		d = it->util;
		if (!d->stagemask)
			wt_porcelain_v2_print_changed_entry(it, s);
	}

	for (i = 0; i < s->change.nr; i++) {
		it = &(s->change.items[i]);
		d = it->util;
		if (d->stagemask)
			wt_porcelain_v2_print_unmerged_entry(it, s);
	}

	for (i = 0; i < s->untracked.nr; i++) {
		it = &(s->untracked.items[i]);
		wt_porcelain_v2_print_other(it, s, '?');
	}

	for (i = 0; i < s->ignored.nr; i++) {
		it = &(s->ignored.items[i]);
		wt_porcelain_v2_print_other(it, s, '!');
	}
}
```
```text
# git tempfile.c:93-98
static void remove_tempfiles_on_signal(int signo)
{
	remove_tempfiles(1);
	sigchain_pop(signo);
	raise(signo);
}
```
```text
# git common-init.c:27-35
static void restore_sigpipe_to_default(void)
{
	sigset_t unblock;

	sigemptyset(&unblock);
	sigaddset(&unblock, SIGPIPE);
	sigprocmask(SIG_UNBLOCK, &unblock, NULL);
	signal(SIGPIPE, SIG_DFL);
}
```
- Command and environment:
  `rg -n`,
  `nl -ba` and `sed` source reads in the clone;
  Linux x86-64 host without a container or VM;
  exit status 0;
  source reads not timed;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  Git has no status timeout or cancellation switch.
  A caller stops the child by sending a signal or closing the stdout pipe.
  If the read is stopped during collection,
  stdout is empty because collection finishes before printing;
  if stopped during printing,
  stdout can be a prefix of complete lines.
  The porcelain v2 output has no trailer,
  count or completion marker,
  so a prefix cut at a line boundary is indistinguishable from a complete status
  for some tree state from the bytes alone.
  A finished read is told by the child exit status 0;
  a signaled child has a signal termination status,
  and a fatal error exits 128 with a stderr message.
  The caller that kills the child knows it did and must not use its captured bytes
  unless the wait status is a normal zero exit.
  Signal cleanup removes an active index lock for catchable signals,
  while SIGKILL can leave `.git/index.lock`;
  disabling optional locks avoids that lock and the index write entirely.
  Child submodule status processes and an fsmonitor daemon are separate processes,
  so killing only the main child does not by itself guarantee that an fsmonitor daemon started by that read is gone.

### E-04 Repository features and configuration files honored

- Candidate and exact version:
  Git at tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`.
- Claim and decision relevance:
  this settles whether a status read reads what plain Git reads in this checkout:
  linked worktrees,
  submodules,
  sparse checkouts,
  a split index,
  the reference backends,
  and the configuration files Git honors.
  Because the candidate is the plain Git program itself,
  the same binary reads its own worktree,
  index,
  refs and configuration;
  the source cited in this record names the paths used.
- Gate and status:
  targeted source evidence for category fit,
  hard-constraint fit and security boundary;
  outcome **pass with limits**.
- Primary URL,
  document section and access date:
  [setup.c][src-setup],
  [worktree.c][src-worktree],
  [repository.c][src-repository],
  [wt-status.c][src-wt-status],
  [submodule-config.c][src-submodule-config],
  [submodule.c][src-submodule],
  [diff-lib.c][src-diff-lib],
  [read-cache.c][src-read-cache],
  [split-index.c][src-split-index],
  [sparse-index.c][src-sparse-index],
  [refs.c][src-refs],
  [config.c][src-config],
  [dir.c][src-dir],
  [environment.c][src-environment],
  [git-config documentation][doc-config] sections `FILES`,
  `SCOPES` and `ENVIRONMENT`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  linked worktrees and submodules are handled by the same repository setup and status source as the main worktree.
  Submodule ignore modes come from `diff.ignoreSubmodules` and
  `submodule.<name>.ignore` through the standard config and `.gitmodules` readers.
  Sparse-index rules deliberately forbid writing a split index for a sparse index;
  reading the `link` extension and reading a sparse-index extension are both present.
  Reference backends are files and reftable,
  selected by `extensions.refstorage` or environment defaults.
  Configuration reads system,
  XDG and home global,
  common repository,
  worktree config when `extensions.worktreeConfig` is set,
  and command-line or environment pairs,
  with includes enabled.
  On this machine plain `git` is the wrapper,
  which forwards to real Git;
  that wrapper is part of the machine's command path,
  not part of Git's repository format handling.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `setup.c:321-343`:
    a `commondir` file in a linked worktree Git directory sets the common directory.
  - `setup.c:785-794`:
    `config.worktree` is read when `extensions.worktreeConfig` is present.
  - `worktree.c:68-86`:
    `get_current_worktree` identifies the current worktree by comparing its gitdir with the common dir.
  - `wt-status.c:1932`:
    state detection uses `get_current_worktree(r)`.
  - `repository.c:180-192` and `setup.c:1062-1074`:
    the index file defaults to `$gitdir/index` and honors `GIT_INDEX_FILE`;
    the common directory honors `GIT_COMMON_DIR`.
  - `submodule-config.c:683-687` and `submodule-config.c:788-810`:
    `.gitmodules` is read from the worktree,
    index or HEAD as available.
  - `wt-status.c:639-662` and `diff-lib.c:88-107`:
    submodule ignore settings are applied and dirty submodules are checked.
  - `wt-status.c:2410-2427` and `wt-status.c:2544-2621`:
    porcelain v2 prints `S<c><m><u>` submodule tokens for changed and unmerged entries.
  - `submodule.c:1880-1956`:
    a checked-out submodule is queried by a recursive `git status --porcelain=2`.
  - `wt-status.c:699-708`:
    index diff enables recursion for sparse directory entries.
  - `wt-status.c:1893-1922`:
    sparse checkout state is detected from skip-worktree entries or sparse index.
  - `read-cache.c:1769-1786`:
    index extensions include split-index `link`,
    untracked cache,
    fsmonitor and sparse-index indicator.
  - `read-cache.c:2395-2436`:
    a split index reads its `sharedindex.<oid>` base.
  - `split-index.c:25-54`:
    the `link` extension reads the base object id and delete and replace bitmaps.
  - `sparse-index.c:160-206`:
    sparse index needs sparse checkout and cone mode,
    and is not integrated with a split index.
  - `read-cache.c:3008-3018`:
    writing a split index for a sparse index is refused.
  - `refs.c:36-39` and `refs.c:2329-2350`:
    the files and reftable backends are both registered and initialized by format.
  - `setup.c:690-707`:
    `extensions.refstorage` selects the reference storage format.
  - `setup.c:2824-2835`:
    `GIT_REFERENCE_BACKEND` environment can override the reference backend.
  - `wt-status.c:153-157`:
    branch resolution reads `HEAD` from the main ref store and the index file from repository setup.
  - `config.c:1508-1554`:
    system and global config paths honor `GIT_CONFIG_SYSTEM`,
    `GIT_CONFIG_GLOBAL`,
    `~/.gitconfig`,
    `$XDG_CONFIG_HOME/git/config` and `GIT_CONFIG_NOSYSTEM`.
  - `config.c:1556-1621`:
    the config sequence reads system,
    global,
    repository,
    worktree and command-line config.
  - `config.c:419-450`:
    `include.path` and `includeIf` includes are handled.
  - `config.c:2299-2314`:
    repository config is read with includes enabled.
  - `Documentation/git-config.adoc:374-394` and `Documentation/git-config.adoc:425-443`:
    the documented file and scope list matches the source sequence.
  - `Documentation/git-config.adoc:473-490`:
    `GIT_CONFIG_GLOBAL`,
    `GIT_CONFIG_SYSTEM`,
    `GIT_CONFIG_NOSYSTEM` and `GIT_CONFIG_COUNT` pairs are documented.
  - `builtin/commit.c:208-215`:
    status initializes its config through `repo_config`.
  - `builtin/commit.c:1451-1535`:
    status honors `status.*`,
    color status,
    relative paths,
    untracked mode,
    rename settings and submodule summary config,
    then delegates other diff config.
  - `dir.c:3487-3500` and `environment.c:155-162`:
    ignores come from `.gitignore`,
    `$GIT_COMMON_DIR/info/exclude`,
    `core.excludesFile` and default `$XDG_CONFIG_HOME/git/ignore`.
  Excerpts:
```text
# git setup.c:327-340
	strbuf_addf(&path, "%s/commondir", gitdir);
	if (file_exists(path.buf)) {
		if (strbuf_read_file(&data, path.buf, 0) <= 0)
			die_errno(_("failed to read %s"), path.buf);
		while (data.len && (data.buf[data.len - 1] == '\n' ||
				    data.buf[data.len - 1] == '\r'))
			data.len--;
		data.buf[data.len] = '\0';
		strbuf_reset(&path);
		if (!is_absolute_path(data.buf))
			strbuf_addf(&path, "%s/", gitdir);
		strbuf_addbuf(&path, &data);
		strbuf_add_real_path(sb, path.buf);
		ret = 1;
	} else {
```
```text
# git refs.c:36-39
static const struct ref_storage_be *refs_backends[] = {
	[REF_STORAGE_FORMAT_FILES] = &refs_be_files,
	[REF_STORAGE_FORMAT_REFTABLE] = &refs_be_reftable,
};
```
```text
# git config.c:1583-1614
	if (git_config_system() && system_config &&
	    !access_or_die(system_config, R_OK,
			   opts->system_gently ? ACCESS_EACCES_OK : 0))
		ret += git_config_from_file_with_options(fn, system_config,
							 data, CONFIG_SCOPE_SYSTEM,
							 NULL);

	git_global_config_paths(&user_config, &xdg_config);

	if (xdg_config && !access_or_die(xdg_config, R_OK, ACCESS_EACCES_OK))
		ret += git_config_from_file_with_options(fn, xdg_config, data,
							 CONFIG_SCOPE_GLOBAL, NULL);

	if (user_config && !access_or_die(user_config, R_OK, ACCESS_EACCES_OK))
		ret += git_config_from_file_with_options(fn, user_config, data,
							 CONFIG_SCOPE_GLOBAL, NULL);

	if (!opts->ignore_repo && repo_config &&
	    !access_or_die(repo_config, R_OK, 0))
		ret += git_config_from_file_with_options(fn, repo_config, data,
							 CONFIG_SCOPE_LOCAL, NULL);

	if (!opts->ignore_worktree && worktree_config &&
	    repo && repo->repository_format_worktree_config &&
	    !access_or_die(worktree_config, R_OK, 0)) {
			ret += git_config_from_file_with_options(fn, worktree_config, data,
								 CONFIG_SCOPE_WORKTREE,
								 NULL);
	}

	if (!opts->ignore_cmdline && git_config_from_parameters(fn, data) < 0)
		die(_("unable to parse command-line config"));
```
- Command and environment:
  `rg -n`,
  `nl -ba` and `sed` source reads in the clone;
  Linux x86-64 host without a container or VM;
  exit status 0;
  source reads not timed;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with limits**.
  As plain Git itself,
  the candidate reads linked worktrees through `commondir` and per-worktree Git directories,
  submodules through `.gitmodules` and recursive child status,
  sparse checkouts and sparse index entries,
  split indexes and their shared base index,
  files and reftable reference backends,
  and the full system,
  global,
  local,
  worktree,
  include and command-line configuration sequence.
  It also honors the documented ignore files and environment overrides.
  Limits:
  user configuration can change output and process behavior;
  porcelain v2 ignores the deferred format,
  branch and ahead-behind config values,
  so explicit `--branch` and `--show-stash` options are needed;
  on this machine plain `git` passes through the policy wrapper first.

### E-05 License and terms

- Candidate and exact version:
  Git at tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`.
- Claim and decision relevance:
  whether the candidate license and terms fit use beside this repository's LGPL-3.0-or-later license.
- Gate and status:
  open-source gate,
  license and terms;
  outcome **pass for separate child-process use with a license boundary**.
- Primary URL,
  document section and access date:
  Git `COPYING`,
  `README.md`,
  `LGPL-2.1`,
  `src/loose.rs`,
  `build.rs`;
  repository `LICENSE` and `package.json`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  `COPYING` states that only GPL version 2 is valid as far as the project is concerned
  unless explicitly stated otherwise.
  `README.md` says Git is covered by GPL version 2 with some parts under other compatible licenses.
  `LGPL-2.1` says the `xdiff/` library and some `compat/` libc code are
  LGPL-2.1-or-later and some other files have other licenses.
  The Rust source files and `build.rs` carry GPL-2.0-only headers.
  The repository `LICENSE` is LGPL-3.0 and `package.json` declares `LGPL-3.0-or-later AND CC-BY-SA-4.0`.
  Running a separate `git` executable does not copy or link Git source into the prompt program.
  If Git were bundled,
  linked as a library,
  or its Rust crate copied into the prompt program,
  the GPL-2.0-only terms and the repository's LGPL-3.0-or-later terms would need a separate review.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `COPYING:1-3`:
    the project accepts only GPL version 2
    (not v2.2 or v3.x) unless explicitly stated otherwise.
  - `README.md:11-13`:
    GPL version 2 with some different-licensed parts compatible with GPLv2.
  - `LGPL-2.1:1-6`:
    xdiff and some compat code are LGPL-2.1-or-later,
    and other files have other licenses.
  - `src/loose.rs:1-10` and `build.rs:1-11`:
    GPL-2.0-only file headers.
  Excerpts:
```text
# git COPYING:1-3
 Note that the only valid version of the GPL as far as this project
 is concerned is _this_ particular version of the license (ie v2, not
 v2.2 or v3.x or whatever), unless explicitly otherwise stated.
```
```text
# git LGPL-2.1:1-6
 While most of this project is under the GPL (see COPYING), the xdiff/
 library and some libc code from compat/ are licensed under the
 GNU LGPL, version 2.1 or (at your option) any later version and some
 other files are under other licenses.  Check the individual files to
 be sure.
```
- Command and environment:
  `nl -ba`,
  `sed` and `head` source reads in the clone and repository;
  Linux x86-64 host without a container or VM;
  exit status 0;
  source reads not timed;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass for separate child-process use**.
  The prompt program starts an external executable and links or redistributes no Git source,
  so no combined work is formed by the source licenses.
  Git's main license is GPL-2.0-only with LGPL-2.1-or-later and other-licensed parts;
  this repository is LGPL-3.0-or-later.
  A future decision to bundle Git or link its code would cross the license boundary
  and is not covered by this pass.

### E-06 Dependency surface and what it adds to a build

- Candidate and exact version:
  Git at tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`.
- Claim and decision relevance:
  what the candidate adds to the prompt program's build and runtime,
  and what Git itself needs when built from source.
- Gate and status:
  open-source gate,
  dependency surface and build inputs;
  outcome **pass with the runtime wrapper note**.
- Primary URL,
  document section and access date:
  Git `INSTALL`,
  `Makefile`,
  `Cargo.toml`,
  `build.rs`,
  `meson.build`,
  `.gitmodules`,
  `subprojects/`;
  wrapper package `package/git-policy/cli/README.md`,
  `src/main.rs` and `src/reading_what_git_saved_on_disk/finding_the_git_folders/repository_location_without_git.rs`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  Running `git` from a Rust program adds no Cargo dependency,
  no linked library and no build step to the prompt program;
  it requires an external `git` program on `PATH`.
  On this machine that name resolves to the wrapper,
  which its README says is installed as `git` ahead of real Git and forwards every command.
  The wrapper source says a forwarded command replaces its process
  and that repository-location discovery is the only extra Git start of most forwarded commands.
  The older wrapper timeout record gives an older wrapper's measured overhead
  against direct Git for one `for-each-ref` query;
  that measurement is historical and is checked in E-10.
  Git's own build adds C toolchain tools and libraries when built from source:
  zlib is required;
  libcurl,
  expat,
  gettext,
  Perl,
  Tcl/Tk,
  Python and documentation tools are optional.
  Rust is an optional build input now,
  requires Cargo,
  and the Makefile says it becomes always enabled with Git 3.0.
  The Rust crate has no external crate dependencies,
  declares a staticlib and links libgit and z,
  and its five source files total 1,580 lines beside a 10-line manifest and 17-line build script.
  Separate contrib crates `contrib/libgit-sys` and `contrib/libgit-rs` add Cargo dependencies (`libz-sys`,
  `autocfg`,
  `make-cmd`) and are built by their own targets unless `INCLUDE_LIBGIT_RS` is set.
  The one `.gitmodules` submodule is `sha1collisiondetection`;
  the Makefile uses the in-tree `sha1dc/` copy when the submodule header is absent.
  Meson also carries wraps for zlib,
  curl,
  expat,
  pcre2,
  openssl,
  git-gui and gitk.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `INSTALL:110-162`:
    the external library and tool list,
    with zlib required and the others optional through `NO_*` switches.
  - `Makefile:495-504`:
    Rust is optional through `NO_RUST`,
    requires Cargo,
    and is stated to become always enabled with Git 3.0.
  - `Makefile:952-965` and `Makefile:3041-3068`:
    the Rust staticlib is built by `cargo build` unless `NO_RUST` is set.
  - `Cargo.toml:1-10`:
    crate `gitcore`,
    edition 2018,
    rust-version 1.49.0,
    staticlib crate type,
    empty dependencies.
  - `build.rs:13-17`:
    links libgit and z.
  - `meson.build:1796-1808`:
    Meson enables Rust through its `rust` option and includes `src`.
  - `.gitmodules:1-4`:
    one submodule `sha1collisiondetection`.
  - `Makefile:972-974`:
    the presence of the submodule header selects the submodule SHA-1 implementation.
  - `Makefile:4095-4102`:
    contrib Rust crates are separate targets and join `all` only with `INCLUDE_LIBGIT_RS`.
  - `contrib/libgit-sys/Cargo.toml:14-19` and `contrib/libgit-rs/Cargo.toml:13-17`:
    the contrib crates name `libz-sys`,
    `autocfg`,
    `make-cmd` and `libgit-sys` dependencies.
  - `package/git-policy/cli/README.md:5-10`:
    the wrapper is installed as `git` ahead of real Git and forwards every command.
  - `package/git-policy/cli/src/main.rs:45`:
    a forwarded command replaces the wrapper process.
  - `package/git-policy/cli/src/reading_what_git_saved_on_disk/finding_the_git_folders/repository_location_without_git.rs:5-7`:
    repository location is normally found without a Git process,
    and is the only extra Git start of most forwarded commands.
  Excerpts:
```text
# git INSTALL:110-116
 - Git is reasonably self-sufficient, but does depend on a few external
   programs and libraries.  Git can be used without most of them by adding
   the appropriate "NO_<LIBRARY>=YesPlease" to the make command line or
   config.mak file.

	- "zlib", the compression library. Git won't build without it.
```
```text
# git Makefile:495-501
# == Optional Rust support ==
#
# Define NO_RUST if you want to disable features and subsystems written in Rust
# from being compiled into Git. For now, Rust is still an optional feature of
# the build process. With Git 3.0 though, Rust will always be enabled.
#
# Building Rust code requires Cargo.
```
```text
# git Cargo.toml:1-10
[package]
name = "gitcore"
version = "0.1.0"
edition = "2018"
rust-version = "1.49.0"

[lib]
crate-type = ["staticlib"]

[dependencies]
```
```text
# repository package/git-policy/cli/README.md:5-10
A Git wrapper that enforces repository-owned policies.
It is installed as `git` ahead of the real Git on `PATH`,
forwards every command to the real Git,
and checks the commands and the commits that pass through it against policies the repository configures as data.

The executable a caller runs is `monochromatic-git-policy-cli`.
```
- Command and environment:
  `rg -n`,
  `nl -ba`,
  `sed`,
  `head` and `wc -l` source reads in the clone and repository;
  `git --version` real invocation;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate build,
  status or test executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with the runtime wrapper note**.
  The prompt program gains no Cargo dependency,
  linked library or build step by running `git`;
  it gains a runtime requirement for a `git` executable on `PATH`
  and on this machine executes the policy wrapper first.
  Git's own source build has a documented C toolchain and library surface,
  an optional Rust staticlib with no external crates,
  one submodule with an in-tree fallback,
  and Meson wraps for optional libraries and GUI tools.
  No downloaded prebuilt artifact is part of the source tree.

### E-07 Native code and provenance

- Candidate and exact version:
  Git at tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`,
  tag object `766ce5124ba61f18476de30c3b3cc8ee846eeb34`.
- Claim and decision relevance:
  whether the native executable's provenance maps to source and a release,
  and what the repository would need to reproduce it.
- Gate and status:
  native and prebuilt provenance gate;
  outcome **pass with a local-binary limit**.
- Primary URL,
  document section and access date:
  Git tag `v2.56.1`,
  `GIT-VERSION-GEN`,
  `Makefile`,
  `meson.build`,
  `src/`,
  `package.json` not applicable;
  GitHub repository metadata and commits;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  `GIT-VERSION-GEN` starts with `DEF_VER=v2.56.1`,
  matching the tag and the installed version.
  The annotated tag object names commit `03b41523c576f26ad34085378717a0c1b287470f`,
  was tagged 2026-10-26T10:48:42-07:00 by Junio C Hamano,
  and contains a PGP signature block that this run read but did not verify.
  The source builds native C objects and an optional Rust staticlib;
  no prebuilt binary is checked into the source tree for the `git` program.
  The machine's plain `git --version` reports version 2.56.1
  and the wrapper line.
  The distro package's build flags,
  patch set and checksum were not inspected;
  the evidence maps source to tag,
  not the local package to a reproducible build.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `GIT-VERSION-GEN:3`:
    default version `v2.56.1`.
  - `Makefile:3041-3068`:
    native C library and optional Rust staticlib rules.
  - `meson.build:1796-1808`:
    Meson native build with optional Rust.
  - `src/` files:
    five Rust source files,
    `Cargo.toml` and `build.rs`.
  - Tag object from `git cat-file -p v2.56.1`:
    object `03b41523c576f26ad34085378717a0c1b287470f`,
    type commit,
    tagger Junio C Hamano,
    `Git 2.56.1`,
    and PGP signature block.
  Excerpts:
```text
# git GIT-VERSION-GEN:3
DEF_VER=v2.56.1
```
```text
# git tag object v2.56.1, first four lines
object 03b41523c576f26ad34085378717a0c1b287470f
type commit
tag v2.56.1
tagger Junio C Hamano <gitster@pobox.com> 1793036922 -0700
```
- Command and environment:
  plain `git --version`;
  `git cat-file -p v2.56.1`;
  `git for-each-ref --format=... refs/tags/v2.56.1`;
  `gh api` repository and commit metadata;
  `rg`,
  `nl -ba` and `sed` source reads in the clone;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no candidate build or binary executed beyond plain `git --version` and source clone commands.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass with a local-binary limit**.
  The release tag,
  version file,
  source tree and native build rules map the native executable to source.
  The tag is annotated,
  signed by Junio C Hamano and points to the expected commit;
  signature validity was not checked by this run.
  The installed machine binary reports 2.56.1,
  while its package build flags and checksum remain unverified.

### E-08 Tests, CI, fuzzing, coverage and source quality

- Candidate and exact version:
  Git at tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`.
- Claim and decision relevance:
  what tests and CI cover the status path and related repository features,
  whether fuzzing and mutation testing exist,
  and what source-quality and auditability evidence exists.
- Gate and status:
  open-source gate,
  tests and CI,
  source quality;
  outcome **pass by source without a run**.
- Primary URL,
  document section and access date:
  Git `t/`,
  `.github/workflows/main.yml`,
  `.github/workflows/check-style.yml`,
  `.github/workflows/check-whitespace.yml`,
  `ci/run-build-and-tests.sh`,
  `ci/run-static-analysis.sh`,
  `ci/run-rust-checks.sh`,
  `ci/run-build-and-minimal-fuzzers.sh`,
  `oss-fuzz/`,
  `t/README`,
  `Makefile`,
  `Documentation/CodingGuidelines`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  the status test suite is shell-based and includes porcelain v2 tests,
  untracked cache tests,
  fsmonitor tests,
  submodule status tests,
  split-index tests,
  sparse-checkout compatibility tests,
  worktree tests and reftable tests.
  `t/t7064-wtstatus-pv2.sh` exercises `--show-stash`,
  submodule tokens,
  branch headers and `status.aheadbehind` being ignored in v2.
  CI runs Linux and macOS builds and tests,
  Windows builds and tests,
  Linux container variants for sha256,
  reftable,
  TEST vars,
  breaking changes,
  leaks,
  ASAN and UBSAN,
  Meson,
  musl,
  32-bit,
  AlmaLinux and Debian,
  plus static analysis,
  Rust clippy and format checks,
  sparse,
  documentation,
  fuzz smoke tests,
  style and whitespace checks,
  Coverity and localization.
  Fuzzing has nine targets in `oss-fuzz/` and a CI smoke job;
  none targets `wt-status.c` or porcelain output.
  No mutation testing configuration or harness was found in the searched CI,
  test,
  build and tool paths.
  Test coverage exists as a local `make coverage` target using GCC gcov;
  no CI job running it or published coverage report was found.
  Source quality:
  the status implementation is C with a large surface of related modules,
  and the optional Rust library has its own clippy,
  rustfmt and MSRV checks.
  C style,
  whitespace,
  coccinelle,
  sparse,
  header and unsafe-assertion checks exist.
  No module-size claim beyond the measured status-path files is made.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`.
  - `t/t7064-wtstatus-pv2.sh:1-7`:
    test description is `git status --porcelain=v2`.
  - `t/t7064-wtstatus-pv2.sh:121-124`:
    `--show-stash` test.
  - `t/t7064-wtstatus-pv2.sh:460-468`:
    ahead-behind tests and `status.aheadbehind` ignored by v2.
  - `t/t7064-wtstatus-pv2.sh:652-671`:
    submodule dirty status line with `S.M.` token.
  - `t/t7063-status-untracked-cache.sh:3`:
    untracked cache test description.
  - `t/t7519-status-fsmonitor.sh:3`:
    status with file-system watcher test description.
  - `t/t7506-status-submodule.sh:3`:
    status for submodule test description.
  - `t/t1700-split-index.sh:3`:
    split index test description.
  - `t/t1092-sparse-checkout-compatibility.sh:3`:
    full workdir versus sparse workdir comparison.
  - `t/t2400-worktree-add.sh:3`:
    worktree add tests.
  - `t/t0610-reftable-basics.sh:6-10`:
    reftable tests.
  - `.github/workflows/main.yml:385-396`:
    fuzz smoke test job.
  - `.github/workflows/main.yml:407-445`:
    Linux container test matrix.
  - `.github/workflows/main.yml:487-516`:
    static-analysis and rust-analysis jobs.
  - `.github/workflows/main.yml:517-546`:
    sparse and documentation jobs.
  - `.github/workflows/check-style.yml:29-34`:
    clang-format check.
  - `.github/workflows/check-whitespace.yml:26-31`:
    whitespace check.
  - `ci/run-build-and-tests.sh:25-49`:
    test variants set split index,
    sha256,
    reftable and initial branch test variables.
  - `ci/run-build-and-tests.sh:53-73`:
    Meson or Make build and test run.
  - `ci/run-rust-checks.sh:7-20`:
    cargo fmt,
    clippy with `-Dwarnings` and cargo msrv.
  - `ci/run-static-analysis.sh:8-35`:
    coccinelle,
    header check,
    pot check and unsafe-assertion check.
  - `ci/run-build-and-minimal-fuzzers.sh:16-31`:
    nine fuzzers run once.
  - `oss-fuzz/meson.build:1-11`:
    the same nine fuzz targets;
    no status or porcelain target.
  - `t/README:1319-1338` and `Makefile:3983-4033`:
    local coverage target with gcov and untested function report.
  - Status-path file sizes measured in the clone:
    `wt-status.c` 2,827 lines,
    `wt-status.h` 197,
    `dir.c` 4,197,
    `read-cache.c` 4,083,
    `preload-index.c` 189,
    `statinfo.c` 134,
    `fsmonitor.c` 822,
    `fsmonitor-ipc.c` 179,
    `submodule.c` 2,773,
    `remote.c` 3,106,
    `builtin/commit.c` 1,994,
    `split-index.c` 493,
    `sparse-index.c` 762,
    `Documentation/git-status.adoc` 537;
    Rust `src/` 1,580 lines across five files.
  - `Documentation/CodingGuidelines:1-30`:
    readable,
    conventional code and log-message guidance.
  Excerpts:
```text
# git t/t7064-wtstatus-pv2.sh:3-5
test_description='git status --porcelain=v2

This test exercises porcelain V2 output for git status.'
```
```text
# git .github/workflows/main.yml:385-396
  fuzz-smoke-test:
    name: fuzz smoke test
    needs: ci-config
    if: needs.ci-config.outputs.enabled == 'yes'
    env:
      CC: clang
      CI_JOB_IMAGE: ubuntu-latest
    runs-on: ubuntu-latest
    steps:
    - uses: actions/checkout@v6
    - run: ci/install-dependencies.sh
    - run: ci/run-build-and-minimal-fuzzers.sh
```
```text
# git ci/run-rust-checks.sh:7-20
if ! group "Check Rust formatting" cargo fmt --all --check
then
	RET=1
fi

if ! group "Check for common Rust mistakes" cargo clippy --all-targets --all-features -- -Dwarnings
then
	RET=1
fi

if ! group "Check for minimum required Rust version" cargo msrv verify
then
	RET=1
fi

exit $RET
```
```text
# git oss-fuzz/meson.build:1-11
fuzz_programs = [
  'fuzz-commit-graph.c',
  'fuzz-config.c',
  'fuzz-credential-from-url-gently.c',
  'fuzz-date.c',
  'fuzz-pack-headers.c',
  'fuzz-pack-idx.c',
  'fuzz-parse-attr-line.c',
  'fuzz-reftable.c',
  'fuzz-url-decode-mem.c',
]
```
- Command and environment:
  `rg -n`,
  `rg --files`,
  `nl -ba`,
  `sed` and `wc -l` source reads in the clone;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no test,
  build or candidate run executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **pass by source without a run**.
  Status behavior has dedicated shell tests for porcelain v2,
  untracked cache,
  fsmonitor,
  submodules,
  split index,
  sparse checkout,
  worktrees and reftable,
  and broad Linux,
  macOS,
  Windows,
  sanitizer,
  static-analysis and Rust CI jobs.
  Fuzzing covers nine parser and library targets but not the status writer or porcelain output.
  No mutation testing harness was found.
  Coverage is a local gcov target,
  with no CI job or published report found.
  The status path spans several large C modules and a small optional Rust library;
  this file records targeted source evidence,
  not a full human-auditability line count of Git.

### E-09 Maintenance sample

- Candidate and exact version:
  Git at tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`.
- Claim and decision relevance:
  whether the project is maintained,
  who integrates changes,
  how releases and reviews appear,
  and what tracker limits exist.
- Gate and status:
  maintenance audit;
  outcome **active project with a mailing-list tracker and high maintainer concentration**.
- Primary URL,
  document section and access date:
  GitHub `git/git` repository metadata,
  pull requests and commit API;
  `.github/CONTRIBUTING.md`;
  `MaintNotes` on branch `todo` from `git.kernel.org`;
  `Documentation/RelNotes/2.56.1.adoc`;
  tag `v2.56.1`;
  accessed 2026-12-20.
- Independent corroboration and counterevidence:
  GitHub metadata says `has_issues` is false,
  pull requests are enabled,
  the repository is not archived,
  and the default branch is `master`.
  GitHub issues are therefore disabled;
  `.github/CONTRIBUTING.md` says the community does not use github.com for contributions
  and uses the `git@vger.kernel.org` mailing list for code,
  reviews and bug reports,
  with GitGitGadget relaying pull requests.
  `MaintNotes` names Junio C Hamano as maintainer.
  The mailing list archive was not enumerated for a 12-month issue sample
  because this task forbids web enumeration.
  The 10 most recently updated pull requests on GitHub were inspected instead.
  All 10 are open,
  none merged or closed,
  and direct issue-comment authors are only `gitgitgadget-git[bot]` and the submitters;
  reviews are mostly `gitgitgadget-git[bot]` with one reviewer login on pull request 2509;
  maintainer review text appears quoted by the GitGitGadget bot,
  for example Junio C Hamano on pull request 2455 and Patrick Steinhardt on 2464.
  The status-adjacent pull request 2509,
  `status: report when submodule URLs are out of sync`,
  is open since 2026-11-26 with 50 comments and 9 reviews.
  Commit history over the 12-month window has 4,008 commits;
  3,678 have committer Junio C Hamano;
  top authors are Junio C Hamano with 1,222 commits,
  Patrick Steinhardt with 673,
  Johannes Schindelin with 184,
  Jeff King with 149 and Kristoffer Haugsbakk with 81.
  Release notes in the tag list maintenance lines through 2.56.1,
  and release notes for 2.56.1 record fixes for six CVEs.
  Remote tags at 2026-12-20 include later release candidates `v2.98.0-rc0`,
  `v2.98.0-rc1` and `v2.98.0-rc2`,
  with `v2.98.0-rc2` commit dated 2026-12-14;
  GitHub's releases endpoint returned no entries,
  so tags and release notes carry release history.
  The installed 2.56.1 is therefore behind current upstream activity.
- Clone path,
  revision,
  source ranges and adjacent excerpts:
  clone path and revision in section `Shared evidence fields`;
  remote records were read through `gh` and `git ls-remote`.
  - `.github/CONTRIBUTING.md:3-11`:
    mailing list is the contribution and bug-report channel,
    GitGitGadget relays pull requests,
    and MaintNotes describes management.
  - `Documentation/RelNotes/2.56.1.adoc:1-8`:
    release notes name CVE-2026-111760,
    CVE-2026-113408,
    CVE-2026-114466,
    CVE-2026-114467,
    CVE-2026-114469 and CVE-2026-105437 fixes.
  - `git for-each-ref` tag record:
    `refs/tags/v2.56.1` is an annotated tag by Junio C Hamano tagged 2026-10-26T10:48:42-07:00.
  - Pull request sample read with `gh api`:
    2523,
    2509,
    2464,
    2455,
    2437,
    2425,
    2412,
    2444,
    1932 and 2532,
    all open,
    with 0 merged and 0 closed.
  - Commit query:
    `gh api --paginate 'repos/git/git/commits?since=2025-12-20T00:00:00Z&until=2026-12-20T23:59:59Z&per_page=100'`.
  Excerpts:
```text
# git .github/CONTRIBUTING.md:3-11
Thanks for taking the time to contribute to Git! Please be advised that the
Git community does not use github.com for their contributions. Instead, we use
a mailing list (git@vger.kernel.org) for code submissions, code
reviews, and bug reports.

Nevertheless, you can use [GitGitGadget](https://gitgitgadget.github.io/) to
conveniently send your Pull Requests commits to our mailing list.

Please read ["A note from the maintainer"](https://git.kernel.org/pub/scm/git/git.git/plain/MaintNotes?h=todo)
```
```text
# git Documentation/RelNotes/2.56.1.adoc:1-8
Git v2.56.1 Release Notes
=========================

This release merges up the fix that appears in v2.50.2, v2.51.3,
v2.52.1, v2.53.1, v2.54.1 and v2.55.1 to address CVE-2026-111760,
CVE-2026-113408, CVE-2026-114466, CVE-2026-114467, CVE-2026-114469
and CVE-2026-105437; see the release notes for these versions for
details.
```
- Command and environment:
  `gh api repos/git/git`,
  `gh api` pull request and comment endpoints,
  `gh api --paginate` commits endpoint,
  `gh api` contents of `MaintNotes` on branch `todo`,
  `git for-each-ref`,
  `git cat-file`,
  `git ls-remote --tags`;
  from `~/Monochromatic` and the clone;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no writes to GitHub or any service;
  no candidate code executed.
- Score criterion,
  weight,
  rating,
  confidence,
  score effect and sensitivity range:
  not applicable;
  not scored.
- Outcome and reason:
  **active project with a mailing-list tracker and high maintainer concentration**.
  Commits continue through 2026-12-20,
  releases and release notes are maintained,
  and the 12-month history is authored and integrated by many contributors
  with Junio C Hamano as dominant committer and author.
  GitHub pull requests are a GitGitGadget relay rather than the review system,
  and the issue tracker is disabled there.
  The sample shows open status work,
  active quoted review on the mailing-list relay,
  and later release candidates upstream of the installed 2.56.1.
  The mailing-list issue sample was not enumerated,
  and GitHub labels and maintainer actions on GitHub are low-signal for this project.

### E-10 Readings from the brief checked

- Candidate and exact version:
  Git at tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`;
  wrapper 0.6.1-alpha.121 on this machine.
- Claim and decision relevance:
  the brief gives three readings to check against source and repository records.
  This record states which hold,
  which need qualification,
  and which fail.
- Gate and status:
  evidence check,
  not a candidate gate;
  no score.
- Primary URL,
  document section and access date:
  [the planning record][planning] section `What was measured`;
  [the older wrapper timeout record][wrapper-timeout] sections `Root cause`,
  `Timing command` and `Clean catalog`;
  [git-prompt.sh][src-git-prompt];
  Git `tempfile.c` and `sigchain.c`;
  wrapper README and source;
  accessed 2026-12-20.
- Checked readings:
  1. The reading says plain `git` on this machine is the Git policy wrapper,
     so each call pays for the wrapper,
     and the older wrapper record records one older call's cost.
     **Accepted with qualification.**
     Plain `git --version` prints the `monochromatic-git-policy-cli 0.6.1-alpha.121` line,
     and the wrapper README says it is installed as `git` ahead of real Git
     and forwards every command.
     The wrapper source says a forwarded command replaces its process,
     and that repository-location lookup is normally done without a Git process
     and is the only extra Git start of most forwarded commands.
     The older wrapper timeout record measured wrapper mean 108.5 ms before fixes,
     65.3 ms after native-header classification,
     and direct `/usr/bin/git` mean 1.5 ms for one `for-each-ref` query.
     That record's installed wrapper was cli-git 0.0.1,
     not the current 0.6.1-alpha.121,
     and it measured `for-each-ref`,
     not `status`;
     the current brief supplies 0.060 to 0.072 s for one wrapped status run.
  2. The reading says Git's own `git-prompt.sh` took 0.68 to 0.83 s per prompt
     through the wrapper and 0.16 s through `/usr/bin/git`,
     because it starts several `git` processes,
     while one `git status --porcelain=v2 --branch` took 0.060 to 0.072 s.
     **Accepted with source qualification.**
     `contrib/completion/git-prompt.sh` does start several Git processes:
     `git rev-parse` for repository facts,
     `git config`,
     two `git diff --quiet` calls for dirty state,
     `git rev-parse refs/stash`,
     `git ls-files --others`,
     `git symbolic-ref` or `git describe`,
     and upstream comparisons.
     It does not call `git status` for those markers.
     The timings are quoted from the planning record and brief;
     this vet run did not rerun them and takes no timing.
  3. The reading says a child process can be ended at any moment,
     and then nothing of its answer need be used.
     **Accepted with source limits.**
     Unix signalling can end the child at any moment,
     and a caller can discard captured bytes.
     Source shows no completion marker in porcelain v2,
     so discarding unless the child exits 0 is necessary,
     not optional,
     because a prefix cut at a line boundary can look complete.
     Source also shows that a SIGKILL can leave the optional `index.lock`,
     and that catchable signal cleanup runs only when a tempfile was activated.
     `GIT_OPTIONAL_LOCKS=0` or `--no-optional-locks` avoids the index lock and write.
     Submodule child statuses and a started fsmonitor daemon are separate processes;
     ending the main child does not by itself stop them.
- Source ranges and adjacent excerpts:
  - `contrib/completion/git-prompt.sh:468-471`:
    repository facts come from `git rev-parse`.
  - `contrib/completion/git-prompt.sh:613-637`:
    dirty state uses two `git diff` calls,
    stash uses `git rev-parse`,
    untracked uses `git ls-files`,
    and upstream runs `__git_ps1_show_upstream`.
  - `contrib/completion/git-prompt.sh:287-289`:
    upstream name uses `git rev-parse --abbrev-ref`.
  - `tempfile.c:93-98` and `sigchain.c:45-52`:
    catchable signals clean tempfiles and re-raise.
  - `git.c:470-530` and `wt-status.c:2658-2693`:
    no completion marker in output and normal return after print.
  - wrapper sources and `git --version` output as named in E-06.
  Excerpts:
```text
# git contrib/completion/git-prompt.sh:613-637
		if [ -n "${GIT_PS1_SHOWDIRTYSTATE-}" ] &&
		   [ "$(git config --bool bash.showDirtyState)" != "false" ]
		then
			git diff --no-ext-diff --quiet || w="*"
			git diff --no-ext-diff --cached --quiet || i="+"
			if [ -z "$short_sha" ] && [ -z "$i" ]; then
				i="#"
			fi
		fi
		if [ -n "${GIT_PS1_SHOWSTASHSTATE-}" ] &&
		   git rev-parse --verify --quiet refs/stash >/dev/null
		then
			s="$"
		fi

		if [ -n "${GIT_PS1_SHOWUNTRACKEDFILES-}" ] &&
		   [ "$(git config --bool bash.showUntrackedFiles)" != "false" ] &&
		   git ls-files --others --exclude-standard --directory --no-empty-directory --error-unmatch -- ':/*' >/dev/null 2>/dev/null
		then
			u="%${ZSH_VERSION+%}"
		fi

		if [ -n "${GIT_PS1_COMPRESSSPARSESTATE-}" ] &&
		   [ "$(git config --bool core.sparseCheckout)" = "true" ]; then
			h="?"
		fi

		if [ -n "${GIT_PS1_SHOWUPSTREAM-}" ]; then
			__git_ps1_show_upstream
		fi
```
```text
# git contrib/completion/git-prompt.sh:468-471
	repo_info="$(git rev-parse --git-dir --is-inside-git-dir \
		--is-bare-repository --is-inside-work-tree --show-ref-format \
		--short HEAD 2>/dev/null)"
	rev_parse_exit_code="$?"
```
- Command and environment:
  `rg -n`,
  `nl -ba`,
  `sed` source reads;
  `git --version`;
  repository records read directly;
  Linux x86-64 host without a container or VM;
  exit status 0;
  no timing run;
  no candidate status or test executed.
- Score fields:
  not applicable;
  not scored.
- Outcome and reason:
  all three readings hold in direction,
  with the named qualifications:
  wrapper cost is for the current wrapper and one older wrapper measurement is historical;
  `git-prompt.sh` uses several separate Git commands and its timing was not rerun;
  stopping a child is possible and output can be discarded,
  but completion must be judged from exit status,
  optional index locks and child processes need care.

## Execution manifest (not run)

This manifest is written where the skill's external execution gate would come next.
No command in this section was run.

- Candidate,
  pinned revision,
  artifact checksums and clone origin:
  Git tag `v2.56.1`,
  commit `03b41523c576f26ad34085378717a0c1b287470f`,
  tag object `766ce5124ba61f18476de30c3b3cc8ee846eeb34`,
  clone origin `https://github.com/git/git`.
  No artifact checksum exists for a source tree;
  if a source build is made,
  record the built `git` binary SHA-256 and build command output in the run's keep folder.
- Exact top-level command:
  a future execution would build or use a pinned `git`,
  then run in a disposable fixture repository:
  `git status --porcelain=v2 --branch --show-stash --untracked-files=normal`,
  `git --version`,
  and,
  only if separately authorized,
  `make` or `meson setup` plus selected status tests.
  In this task none of those runs.
- Statically discovered lifecycle,
  generated,
  subprocess,
  plugin,
  native,
  Wasm and shell commands reachable:
  status itself is a builtin executed by the one Git process;
  reachable children are one `git status --porcelain=2` per submodule entry through `start_command` in `submodule.c`,
  a `git fsmonitor--daemon start` child or configured fsmonitor hook
  when `core.fsmonitor` is enabled,
  and a pager only when stdout is a terminal.
  On this machine plain `git` enters the policy wrapper,
  which forwards to real Git and may run its own repository-location query.
  A source build can run a C compiler,
  `ar`,
  `make`,
  `meson`,
  `ninja`,
  Perl scripts,
  optional `cargo build`,
  and optional Meson wrap downloads unless disabled.
  Status tests run shell scripts,
  test helpers and Git child processes.
  There are no lifecycle package scripts,
  no Wasm artifacts and no downloaded prebuilt binary in the source tree.
- Files inspected to establish the tree:
  `Makefile`,
  `meson.build`,
  `Cargo.toml`,
  `build.rs`,
  `INSTALL`,
  `subprojects/`,
  `.gitmodules`,
  `Documentation/git-status.adoc`,
  `Documentation/git-config.adoc`,
  `Documentation/git.adoc`,
  `wt-status.c`,
  `builtin/commit.c`,
  `read-cache.c`,
  `preload-index.c`,
  `statinfo.c`,
  `dir.c`,
  `fsmonitor.c`,
  `fsmonitor-ipc.c`,
  `fsmonitor-settings.c`,
  `submodule.c`,
  `diff-lib.c`,
  `remote.c`,
  `setup.c`,
  `worktree.c`,
  `repository.c`,
  `config.c`,
  `refs.c`,
  `split-index.c`,
  `sparse-index.c`,
  `tempfile.c`,
  `sigchain.c`,
  `git.c`,
  `common-init.c`,
  `pager.c`,
  `contrib/completion/git-prompt.sh`,
  `t/t7064-wtstatus-pv2.sh`,
  `t/t7508-status.sh`,
  `t/t7063-status-untracked-cache.sh`,
  `t/t7519-status-fsmonitor.sh`,
  `t/t7506-status-submodule.sh`,
  `t/t1700-split-index.sh`,
  `t/t1092-sparse-checkout-compatibility.sh`,
  `t/t2400-worktree-add.sh`,
  `t/t0610-reftable-basics.sh`,
  `.github/workflows/`,
  `.gitlab-ci.yml`,
  `ci/`,
  `oss-fuzz/`.
- Expected reads,
  writes,
  subprocesses,
  network endpoints and outputs:
  a status run reads the worktree,
  index and index extensions,
  HEAD and commit objects,
  refs and reflog for `refs/stash`,
  state files under the Git directory,
  `.gitmodules`,
  Git configuration files and includes,
  `.gitignore`,
  `$GIT_COMMON_DIR/info/exclude` and the configured or default XDG ignore file;
  it writes the refreshed index unless optional locks are disabled,
  and may create `.git/index.lock` as a tempfile;
  it outputs porcelain v2 headers and entry lines on stdout
  and fatal or warning text on stderr.
  Subprocesses and configured hooks are listed in the previous item.
  No network endpoint is reached by the status path itself.
  A source build writes object files and build outputs;
  tests write fixture repositories and failed-test artifacts.
- Container or VM image and digest:
  not pulled or run in this task.
  A future execution should use the project's newest CachyOS `latest` image
  for this x86-64 host per the container base distro decision,
  with the image digest recorded before the run,
  or an Alpine image only on non-x86-64.
  Record the actual image and digest in that run's evidence.
- Resource ceilings:
  default isolation planned:
  2 GiB memory,
  2 CPUs,
  256 processes,
  256 file descriptors,
  1 GiB scratch volume,
  and a 60-second wall-clock ceiling per status invocation and per short build test step.
  The source build,
  if run,
  needs a larger code build ceiling and the linker thread allowance from the project brief.
  These are planned ceilings only;
  no candidate run reached them.
- Credential,
  environment,
  home-directory,
  network and repository-mount policy:
  no ambient credentials;
  disposable `HOME` and `XDG_RUNTIME_DIR` inside the run scratch;
  `DBUS_SESSION_BUS_ADDRESS` unset;
  `GIT_CONFIG_NOSYSTEM=1` or a disposable system config for the fixture;
  no real home directory mounted;
  repository mounted read-only for source inspection,
  with a private scratch fixture repository for status writes;
  network disabled after any separately inspected source fetch;
  plain `git` only,
  never an absolute `/usr/bin/git`;
  no writes to the main checkout's Git configuration.
- Success,
  failure,
  cleanup and stop conditions:
  success means the declared status invocation exits 0
  and its fixture state matches the expected captured output,
  with every subprocess and temp file accounted for;
  failure means nonzero exit,
  unexpected output,
  an undeclared subprocess,
  an undeclared write or network endpoint,
  or any isolation ceiling hit;
  on failure stop,
  keep the full output in the scratch keep folder under a new name,
  update this manifest before another run;
  cleanup removes the disposable fixture and stops every process or container started by the run,
  and stops at the first undeclared behavior.

## Open questions

- Whether the prompt program should pass `--no-optional-locks`
  or set `GIT_OPTIONAL_LOCKS=0` for every status read is a design choice not settled by this evidence file.
- Whether the prompt needs operation-in-progress state,
  which porcelain v2 does not print,
  is an owner requirement not settled here.
- Whether the prompt must guard against an fsmonitor hook or daemon
  and submodule child processes left behind when a read is killed is a design choice not settled here.
- The local installed Git binary's package build flags and checksum were not inspected.
- The `sha1collisiondetection` submodule source was not fetched;
  the in-tree `sha1dc/` fallback was read in the Makefile instead.
- The PGP signature on tag `v2.56.1` was not verified.
- GitHub issues are disabled and the mailing list archive was not enumerated;
  the maintenance sample uses GitHub pull requests and commit history.
- Finalist validation,
  scoring and recommendation are for other runs and the vet report.

[planning]: ../planning/bash-prompt-to-replace-starship.md
[incident]: ../troubleshooting/starship-git-status-drops-status-without-warning-past-command-timeout.md
[wrapper-timeout]: ../troubleshooting/starship-cli-git-command-timeout.md
[brief-rules]: ../../package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md
[skill]: ../../.agents/skills/choosing-technology/SKILL.md
[doc-status]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/Documentation/git-status.adoc
[doc-git]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/Documentation/git.adoc
[doc-config]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/Documentation/git-config.adoc
[src-wt-status]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/wt-status.c
[src-commit]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/builtin/commit.c
[src-remote]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/remote.c
[src-submodule]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/submodule.c
[src-submodule-config]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/submodule-config.c
[src-read-cache]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/read-cache.c
[src-preload-index]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/preload-index.c
[src-statinfo]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/statinfo.c
[src-dir]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/dir.c
[src-fsmonitor]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/fsmonitor.c
[src-fsmonitor-ipc]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/fsmonitor-ipc.c
[src-fsmonitor-settings]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/fsmonitor-settings.c
[src-diff-lib]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/diff-lib.c
[src-pager]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/pager.c
[src-git]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/git.c
[src-setup]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/setup.c
[src-worktree]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/worktree.c
[src-repository]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/repository.c
[src-split-index]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/split-index.c
[src-sparse-index]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/sparse-index.c
[src-refs]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/refs.c
[src-config]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/config.c
[src-environment]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/environment.c
[src-common-main]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/common-main.c
[src-usage]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/usage.c
[src-tempfile]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/tempfile.c
[src-sigchain]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/sigchain.c
[src-common-init]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/common-init.c
[src-git-prompt]: https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/contrib/completion/git-prompt.sh
