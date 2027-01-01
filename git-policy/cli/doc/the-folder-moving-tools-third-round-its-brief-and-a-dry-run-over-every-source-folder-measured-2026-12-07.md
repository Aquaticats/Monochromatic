# The brief for the folder mover's third round, and what got none

## What the coordinating session did with this report

Unapproved and non-final.
A read-only round wrote this report late on the night of 2026-12-07;
the coordinating session copied it here at the clock reading 2026-12-08T00:05:15-05:00,
without its section on the state of the machine,
with home paths shortened.

- Its one brief,
  for the third round of the tool that moves folders,
  is written and waits for the tool's second round and for the file that names each folder's group.
  The session added a note to it:
  the ZFS kernel gate's folder has since been moved by hand and merged,
  and the split of a folder into several target folders is another round's.
- Its dry run of the tool over every source folder is the measurement two tasks were opened from:
  the tool refuses the index of a folder whose files go to several target folders,
  in 28 folders,
  and about 320 files have no placement,
  chiefly files of the tests.
  Its log and the script that made it stand beside this page in one text file.
- The 1,396 files this report counts as having no row are counted by its own script,
  which does not follow a sidecar to its subject;
  the tool's dry run,
  which does,
  refuses 475.
  The session takes the tool's count.

Unapproved and non-final;
the owner declares completion.
Written 2026-12-08 by the read-only round `survey-briefs-for-build-the-tool-that-moves-the-wrapper-s-source-files-from-the-placement-data-of-2026-12-07-late-night` on `main`'s tip `78765d701d` inside the worktree `.claude/worktrees/pi-survey-briefs-for-build-the-tool-that-moves-the-wrapper-s-source-files-from-the-placement-data-of-2026-12-07-late-night`.
It changed no file of the repository and committed nothing.
Every count this report gives comes from a command it names;
every quotation was checked against its file by `check-quotations.py` in the round's kept folder (nine quoted blocks,
nine found).

## The one brief

`git-policy-cli-the-folder-mover-places-each-file-under-its-group-its-library-and-the-crate-root`

Its one thing:
the tool `package/git-policy/cli/bin/native-move-source-folder.ts` places every file at the whole path the project's data gives it,
group level,
library crate name and the crate's root level included,
writes the group's index,
and moves a folder that already stands at an older reading of its place in one move,
leaving one that stands right untouched.
Sized `fix with a control`:
a real run met the group level's absence (the `policy/` move put eight program folders into four shelves by hand,
and the tool's one real move put a folder flat),
the crate-name refusal (12 of 80 folders stop on it,
the log `dry-run-every-folder-on-main-2026-12-08.log`),
the already-placed file (9 files in two folders,
the log `dry-run-the_built_in_policies-second-reading-2026-12-07.log`) and the index with no `folder_placement` key;
a sweep with the tool as it stands loses work,
because every path of the crate would be rewritten twice.
It waits for `git-policy-cli-the-folder-mover-moves-every-folder-one-whole-move-at-a-time-and-formats-what-it-rewrote` (running,
order 598,
and it changes the same three files and two unit test files) and for `git-policy-cli-every-target-folder-of-the-placement-data-has-the-group-it-stands-under` (held at its merge lane and running again,
and it writes the file the brief reads).

## What got no brief, and why

- The group file's missing target folders.
  The file's own check reads `placements`,
  `folder_placement` and `new_target_folders` and never the decided rows,
  so five target folders the decided rows name (147 files) had no entry when the coordinating session read it.
  The resumed round of that branch adds them,
  so this is `main` meeting it later,
  not a brief:
  the tool is required instead to refuse a file whose target folder the group file does not hold,
  by name,
  before any file moves.
- The 1,396 files with no row.
  Counted over the 80 source folders,
  of 4,562 `.rs` files that stand inside one,
  by `measure-folders-at-their-whole-path.py`,
  which reads the planning rows by module name,
  the decided rows by their key and by the path they send a file to:
  2,809 go to `cli`,
  357 to a library crate,
  and 1,396 have no row.
  Those rows are the coordinating session's to write (`doc/planning/cli-git-source-layout-target-tree.md`,
  section "How round 7 runs:
  one placement table and one mover",
  the bullet that gives the 357 others a row in `layout-placement/decided/`);
  no round places them.
- The command that says whether the split is finished does not read the group file.
  `split:left` reads a program folder's group from `after_adopted_crates.program_groups` in the placement data and tells a library's folder by the crate's hyphenated name.
  The coordinating session is writing that round's brief (`doc/planning/cli-git-source-layout-target-tree.md`,
  section "Round 9's real size:
  the folder loop,
  and the group level the move must create",
  `:7598` to `:7608` decides the data and the mover,
  and says nothing of the command).
  The tool's round does not change the command,
  and the brief says so among what it must not touch.
- The sweep over every folder (task 978,
  the round named `git-policy-cli-split-group-into-folders`).
  Not briefed here on the coordinating session's own instruction,
  and it is not ready:
  beside the 1,396 no-row files,
  no folder's every own file stands at its whole target path on `main` (measured:
  `measure-folders-at-their-whole-path.py` answers an empty list),
  so a sweep today would refuse every folder at one file or another.
  What its brief must then hold,
  from what this round measured:
  it moves folder by folder,
  bottom first,
  after this round's tool;
  it takes the folders this round's proof already moved out of its list,
  by name;
  it runs `split:left` before and after,
  and it expects that command to still read the older map until the session's own brief for it merges;
  it expects the 1,396 no-row files to have rows by then,
  or it names them again;
  and it must not move `zfs_compatibility_gate`,
  which a round running now takes.
- The subfolder a source folder holds,
  in the reading the tool reports.
  One stated sentence,
  and it belongs in the tool's page,
  `package/git-policy/cli/doc/the-mover-that-moves-a-source-folder-by-the-placement-data.md`:
  "The tool walks a source folder's subfolders too,
  and the path it reports for a file inside one drops the subfolder,
  which changes nothing today because every such file's target comes from its own row and no decided row is keyed under a subfolder (measured:
  0 rows)."
  Measured on `native/invocation`:
  the dry run places the 12 files of `native/invocation/typed_network_command_relay/` at the parent's target folder `relaying_what_git_writes_while_a_typed_command_runs`,
  which is what their own rows give.
  No brief,
  because nobody has met a loss and the target is right.

## The decisions quoted, with path and lines

- `doc/planning/cli-git-source-layout-target-tree.md` `:7598` to `:7602`:
  the owner's "One level of groups" governs the move,
  and a flat sweep followed by a move into groups would rewrite every path of the crate twice.
- The same file `:7603` to `:7608`:
  the sweep waits for a group for each program folder,
  written as data,
  and for a mover that places a folder under its group.
- The same file `:7008` to `:7012`:
  step 7's shapes,
  including the one-folder entry that keeps `src/<folder>/<file>.rs` and the eight libraries at `src/<crate>/<folder>/<file>.rs`.
- The same file `:7385` to `:7386`:
  round 7 moves the files of the four folded names to the folders the data names.
- The same file `:7394` to `:7396`:
  until its lift a library's folders stand together under one folder named for it.
- The same file `:1936`:
  "Its `src/` holds 74 folders and `main.rs` and `lib.rs`".
- The same file `:7544` to `:7547`:
  the split rule's reach,
  and that the mover's next round checks it.
- `package/linter/monochromatic-lint/README.md` `:1132` to `:1140`:
  what a group's `mod.rs` may hold.
- `package/linter/monochromatic-lint/README.md` `:1280` to `:1281`:
  a group's `uses` folder holds one link per entry a child uses,
  and no other.
- `package/git-policy/cli/README.md` `:11323` to `:11325`:
  `lib.rs` is the map;
  each folder's `mod.rs` declares the modules inside it.
- `package/git-policy/cli/layout-placement/README.md` `:37` and `:48`:
  a decided row is keyed by the file's old path and gives its new file name.
- `package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json` and the group file's `libraries`.
- The two rows of `package/git-policy/cli/layout-placement/decided/native.json`,
  which put `native/lib.rs` and `native/main.rs` at the crate's root.

## A decision older than the code it speaks of

- `doc/planning/cli-git-source-layout-target-tree.md` `:7087` says "`src/native/` holds 67 source folders and no target folder of the plan's table",
  and `:7774` says "The crate still holds 62 source folders under `src/native/`".
  Measured today:
  `ls package/git-policy/cli/src/native | wc --lines` answers 72,
  and seven folders of the plan's own table stand under `src/native/` already.
  The brief asks for no count to be made true;
  its round reads the data.
- The same file's section "Where each step stands today (2026-11-26)" reads step 7 as "not started";
  the tool's one real move and the `policy/` move have started it since,
  so the brief takes the moves as landed and nothing undoes them.
- The same file `:7385` to `:7386` says the four folded names' files move to the folders the data names,
  which the coordinating session is amending:
  a folder of a folded name now has no interim place and moves once to its row's shelf.
  The brief states the newer decision and says the `until_the_fold` key leaves the group file.

## What this round could not judge by reading

- Whether the resumed group round adds exactly the five target folders the note names,
  and which two shelf names it changes.
  The brief therefore quotes no count from the group file and has the tool refuse a file whose target folder the file does not hold.
- How the tool should recognise "the first move that leaves the crate root's folder",
  so that the root files,
  the manifest's two paths and every scope naming `src/native/` land in one commit.
  The brief states what must be true in that commit and leaves the mechanism to the round,
  because no record of the project shapes it yet.
- Whether a real folder that refuses nothing and stands at its whole target path can exist before the root move.
  On `main` at 2026-12-08 none does,
  and the brief says so and asks the round to measure again rather than trust it.
- What `split:left` will read once the session's own brief for it merges.

## The measurements, and where their logs are

In the round's kept folder:

- `dry-run-every-folder-on-main-2026-12-08.log`:
  one dry run over each of the 80 source folders,
  one line each with its exit status,
  its placed and refused counts,
  its first refusal and its fatal sentence.
  34 place every file;
  12 stop on the crate-name guard;
  the rest refuse the files with no row.
- `dry-run-native-lock-on-main-2026-12-07.log`,
  `dry-run-native-invocation-on-main-2026-12-07.log`,
  `dry-run-native-health-on-main-2026-12-07.log`,
  `dry-run-native-running_every_check_in_order-the_built_in_policies-on-main-2026-12-07.log`,
  `dry-run-the_built_in_policies-second-reading-2026-12-07.log`:
  the folders the brief cites,
  whole.
- The measurements' scripts beside them:
  `measure-where-folders-stand.py`,
  `measure-refused-files-against-rows.py`,
  `measure-whole-path-against-main.py`,
  `measure-decided-rows-against-main.py`,
  `measure-crates-per-folder.py`,
  `measure-folders-at-their-whole-path.py`,
  `dry-run-every-folder.sh`,
  `check-quotations.py`,
  `build-briefs.py`.
- `group-data-branch.json`:
  the group file as the branch held it when this round read it,
  kept only so the measurement scripts can be re-run;
  the brief reads the file's shape from `main`,
  never this copy.

## The machine

No process,
unit,
container or guest of this round is left.
The two Markdown files this round wrote were re-flowed so every line ends after a prose break-point the repository's linter reads,
and the repository's linter prints no finding on either of them (`monochromatic-lint --config monochromatic-lint.config.jsonc`,
run from the worktree's root on `keep/brief-body.md` and `keep/report.md`);
both were rendered with `pandoc --from=gfm --to=html5` and read,
and neither holds a backtick outside a `<code>` or `<pre>` element.
One `systemd-run --user --scope --slice=agent-work.slice` ran the eighty dry runs (`--expand-environment=no`,
`MemoryMax=4G`,
`CPUQuota=400%`,
`TasksMax=512`,
`IOWeight=1`,
`RuntimeMaxSec=1800`) and `systemctl --user --no-ask-password list-units --type=scope --all` names none of it now;
every other node run was a plain foreground command under `timeout`.
No guest was started,
no container was run,
no call went to a provider,
and no `sudo` was used.
