# The mover places a file at its whole path: the shelf, the crate's name and the crate root's level

Unapproved and non-final:
the owner declares completion.
What this page reports was done and checked by one round of 2026-12-08;
what is open is named in its last sections.

The tool that moves a source folder of `package/git-policy/cli` placed every file one level under the crate's source root,
and refused a file whose row named any crate but the program's.
The project's data does not place files there:

- a folder of the program's one level of groups stands under a shelf,
  `src/<shelf>/<folder>/`;
- an entry of one folder stands directly in `src/`,
  `src/<folder>/`;
- a lifted library's folders stand together under one folder spelled from the library's name,
  `src/<spelled_as>/<folder>/`;
- a folded library's folders stand under the shelf the group file's own row gives them,
  `src/<shelf>/<folder>/`;
- the crate's root files stand at `src/lib.rs` and `src/main.rs`.

This round taught the mover those five paths,
taught the crate root's declaration to follow a folder into its shelf,
taught a move to take the source root's own level once,
and taught two readings the level makes necessary:
a file that already stands where its row sends it moves nothing,
and an index takes the one target its own rows name when the data gives its folder no entry.

The pages it stands beside are
`the-mover-that-moves-a-source-folder-by-the-placement-data.md`,
which holds the tool,
  its first real move and its refusals,
and `the-mover-moves-every-folder-one-whole-move-at-a-time-2026-12-08.md`,
which holds the walk over every folder.

## The data it reads, and what it reads each part for

`package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json` gives three things this round reads.
`target_folders` holds one row for each target folder,
keyed `crate/folder`,
and its `stands_under` is the shelf a folder stands under.
`shelves` says whether a shelf is a `group` of folders or an `entry` of one,
and gives the sentence and the child order a group's index is written from.
`libraries` gives each crate's `spelled_as` folder and whether it is `lifted` or `folded into the program`.

`package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json` names the two lists of crate names.
The tool reads a crate name from it and nothing else:
the program crate is the one data name that neither list names.

No count of shelves,
  target folders or libraries stands on this page as fixed.
The file is the coordinating session's reading with the owner's veto open,
and two shelf names changed between the brief of this round and its first commit.

## What the placement answers, and what it refuses

The path a placed file takes is the source root's path under `src/`,
and then:

- for a folder of a group,
  the shelf's folder and the target folder,
  `native/<shelf>/<folder>/<file>.rs`;
- for an entry of one folder,
  the folder alone,
  `native/<folder>/<file>.rs`,
  because the folder's name is the shelf's;
- for a lifted library's folder,
  `native/<spelled_as>/<folder>/<file>.rs`;
- for a folded library's folder,
  `native/<the row's shelf>/<folder>/<file>.rs`;
- for a row whose `folder` is empty and whose crate is the program's,
  `src/<file>.rs`,
  the crate's own root.

A file whose target folder the group file holds no row for is refused by name,
naming the folder and the file that sends a file there.
A file whose crate name neither the lifts file nor the group file names is refused too.
Both refusals are answers of the placement,
so a dry run prints them beside the files it places,
and a real move refuses before its first write.

The module path a placed file is named by follows the same shapes:
`crate::<shelf>::<folder>::<module>` for a folder of a group,
`crate::<folder>::<module>` for an entry,
and `crate::<spelled_as>::<folder>::<module>` for a lifted library's folder.
The source root is no segment of any module path,
so the level take changes none of them.

## Two readings the whole path needed

A decided row is keyed by the path the file came from,
and a file a move already placed stands nowhere its own key names.
So the mover reads the decided rows of the whole `layout-placement/decided/` folder,
and matches a file against a row's key first and against the whole path its `file` gives second.
Measured on `main` before the change,
nine files of `src/native/running_every_check_in_order/the_built_in_policies/`
stood at the path their decided rows send them and were refused as unplaced,
because a move of their own folder read only that folder's rows.

A folder's index goes to the folder's one target:
the `folder_placement` entry when the data gives one,
and otherwise the one target folder the folder's own rows name.
A folder whose own rows name several target folders is still refused by name,
and the round that splits such an index is another round's.

## The level take, and why it is one commit

`Cargo.toml` named `src/native/lib.rs` and `src/native/main.rs`,
and `lib.rs` declared each folder that stood beside it.
A move that puts a folder under a shelf leaves no folder there for the crate root's files to stand beside,
so the first move that places a file under a shelf takes the source root's own level,
once,
in the same commit:

- every entry of `src/native/` moves up one level,
  `uses/` links and the two allow-list files with it;
- `Cargo.toml`'s `[lib]`,
  `[[bin]]` and `[[test]]` paths lose the folder,
  because the crate builds in neither half alone;
- `mise.toml`'s `--scope-prefix` and every line of the crate that names `src/native/` follow.

A line that names the folder one level above a file needs care:
a relative `include_str!`,
  `include_bytes!`,
  `include!` or `#[path]` that leaves `src/` loses one `../`,
and one that names a sibling inside `src/` stays as it is.
`dropOneParent` in `bin/native-source-folder-move.ts` reads the count of `../` against the file's own depth and rewrites
only the paths that leave.

The commit that takes the level also rewrote,
  by hand because the move does not read them,
`monochromatic-lint.config.jsonc`'s scope for this package and the root `mise.toml`'s
`lint:forced-removal-record-amendments` path.
What neither the move nor that commit followed is named in this page's last section.

Once the level stands at `src/`,
  a move places only its own files and rewrites no root path:
the source root `Cargo.toml` gives is `src/` itself,
which `sourceFolder` reads as the empty text,
and `bin/source-root-paths.ts` is the one place that difference is spelled.

## The crate root's declaration and the shelf's index

A folder that leaves the source root for a shelf gives its `pub mod` line in `src/lib.rs` to that shelf.
The line is deleted there,
and `pub mod <shelf>;` stands in its place with the shelf's sentence above it.
The folder's own line is written into the shelf's `mod.rs`,
whose top doc is the shelf's `purpose` from the group file,
and whose child lines follow the shelf's `children` order.
A shelf whose file already stands keeps its top doc and gets its child lines in that order.
A group's `uses/` summary is not this tool's:
the round 9 tool that writes links writes it after the move.

## The two unit files

`bin/native-source-folder-placement.unit.test.ts` gained five cases,
and `bin/native-source-folder-move.unit.test.ts` gained three,
each shown able to fail by taking the guarded code out for one run:

- a folder of a group,
  an entry,
  a lifted library's folder and a folded library's folder take their whole paths;
- an entry takes no shelf segment;
- a target folder the group file leaves out is refused by name,
  and so is a crate name neither file names;
- an index takes the one target its own rows name;
- a move of a folder that goes into a group takes the level,
  places the crate root's files,
  rewrites the manifest's paths and writes the shelf's index;
- a folder standing at an older reading of its place moves whole in one move,
  its link with it;
- a folder whose files all stand where their rows send them moves nothing and makes no commit.

Each of the eight has its own log in the round's kept folder,
named `red-<the case>.log`,
holding the failing assertion of the run that took the guarded code out.

## How the tool reads a row keyed by the old path

A placement row and a decided row are keyed by the path the file came from,
`native/<folder>/<file>.rs`,
and the project keeps those keys as the record of the move,
so no row is re-keyed after the level goes.
The tool reads a key and a file's path as two names of one place:

- `readSourceFiles` walks the folder the caller names and reports each file by its path under `src/` as the tree holds it
  now,
  which is `<folder>/<file>.rs` after the level take;
- a decided row is matched by `decidedRowOf` in `bin/native-source-folder-placement.ts`,
  which compares the file's path with the row's key first and with the whole path the row's `file` and `folder` give
  second;
- a row of the planning data is matched by the module's own name alone,
  because a row is keyed by a module and not by a path.

So a row keyed `native/<folder>/<file>.rs` places the file that stands at `<folder>/<file>.rs`,
which is the same rule the command that says whether the split is finished is being mended to read.

## What was measured on `main` before the change

- `bin/native-source-folder-placement.ts` answered `native/${folder}/${file}.rs` for every file,
  refused a row whose crate was not the program's,
  and read a decided row by its key alone.
- `bin/native-source-folder-move.ts` rewrote two segments of a module path,
  and no path took a shelf.
- `Cargo.toml` named `src/native/lib.rs` and `src/native/main.rs`,
  and `monochromatic-lint.config.jsonc` scoped its Rust gate to `package/git-policy/cli/src/native/**/*.rs`.
- A dry run over each of the three folders step 10 proves on:
  `native/worktree_clone_move_refusal` placed three files at
  `native/making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/`;
  `native/safe_file_saving/saving_files_so_a_crash_leaves_no_half_file` placed nothing and refused its index and its one
  module;
  `native/running_every_check_in_order/the_built_in_policies` placed its files at the paths they already held.

## What was not followed, and why

The level take rewrites every file the mover reads:
the crate's own sources and ledgers,
`mise.toml`,
`bin/` and `e2e/`,
`README.md` and `SPEC.md`,
`Cargo.toml`,
`clippy.toml`,
`DESIGN.md`,
the test image's recipe,
and the two allow lists.
Five kinds of place that name `src/native/` are left as they stand:

- another package's sources and tests that quote this crate's paths,
  such as `package/pi-shared/subagent-driver/src/`,
  `package/mutation-test/cli-cargo-mutants/src/`,
  `package/cargo-shadow/cli/src/` and `package/mvm/cli/src/`:
  another round owns each of them,
  and a path quoted in a comment is a record of what stood there;
- the fuzz sidecar's planted table,
  `package/git-policy/cli.fuzz/bin/planted-table.ts`,
  which names files of this crate for mutation campaigns:
  the round that next plants a control owns the table;
- the merge fixture's own bytes under `src/merge/word_merge_corpus/`,
  which are the text a three-way merge is tested on and not a path of this tree;
- every `doc/` record outside this package,
  and this package's own `doc/` pages other than the mover's,
  which say what stood where at the time they were written;
- `doc/planning/`,
  `doc/decision/` and `doc/handover/`,
  which this round may not touch.

The cost is that a search for `src/native` after this round still finds those places,
and a command that reads one of them names a path that no longer exists.
