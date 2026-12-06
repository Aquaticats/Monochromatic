# A named-path commit writes its tree in Git's order, and no name twice

Recorded `2026-12-06T16:10:00-05:00` by the round that fixed issue 6931,
against `monochromatic-git-policy-cli` 0.6.1-alpha.62 on `main` at `370ccad44a` over real Git 2.56.1.
This page holds what that round measured:
where the order was lost,
which program writes the tree and on which route,
the change,
and the two controls that hold it.
The defect itself was first recorded in
`doc/troubleshooting/git-policy-cli-a-pathspec-commit-after-an-add-writes-a-broken-tree.md`,
which names this page for the trace below.
Unapproved and non-final:
the owner declares completion.

## The two shapes the wrapper wrote

A named-path commit of additions staged out of Git's byte order wrote a tree GitHub refuses on push,
and one that named a path twice wrote a tree holding that name twice.
Both were measured through the installed wrapper 0.6.1-alpha.62 in a throwaway repository:

```text
$ git add -- a-b a/x.txt z/z.txt
$ git commit -- z/z.txt a/x.txt a-b
$ git cat-file -p 'HEAD^{tree}'
100644 blob a2544f7e...	a-b
100644 blob df967b96...	base.txt
040000 tree b8b311d1...	z
040000 tree 04790034...	a
100644 blob a2544f7e...	a-b
040000 tree b8b311d1...	z
$ git fsck --strict --no-dangling
error in tree 2131ab51e3d224125c8f7f11b4859da056283f05: treeNotSorted: not properly sorted

$ git add -- x.txt
$ git commit -- x.txt x.txt
$ git fsck --strict --no-dangling
error in tree fda90bcd4f0e3ee1656f51a44fa71311b8ab38f9: duplicateEntries: contains duplicate file entries
```

The same fixture and the same wrapper,
with the commit naming its paths in Git's order,
landed `a-b`,
`a/x.txt`,
`base.txt` and `z/z.txt` in that order and `git fsck` said nothing,
so the pathspecs' order alone decides which tree a commit lands.

## Where the order was lost

The carried additions took the order the command line spelled them in.
`src/native/commit/commit_index_entries_at_named_paths.rs` walks the spelled paths in the caller's order
and pushes one `CarriedAddition` per path in that order.
`src/native/commit/commit_carried_additions.rs` merges that list into the private index's own entries head to head,
and its doc says what it assumes ("the two sorted lists are merged once");
neither list was sorted there.
`src/native/index/index_full_write.rs` then writes the entries in the order the vector holds them.

A second carriage was never affected:
`src/native/commit/commit_staged_additions.rs` asks Git for the additions with
`git diff-index --cached --raw --diff-filter=A`,
whose listing is in index order,
and writes them with `git update-index --add --cacheinfo`,
whose index Git keeps sorted and holds one entry per path.

## Who writes the tree, and the two routes a commit takes

The wrapper writes no tree of its own.
`src/native/commit/commit_preparation.rs` adds the `commit` subcommand to the child's words,
gives that child the private index as `GIT_INDEX_FILE`,
and `src/native/landing/service_native.rs` runs it.
That child writes the tree from the private index in the order its entries stand in,
which is how an unsorted index landed an unsorted tree and a repeated entry twice.

Only some commits take that route:

- the route where Git builds the commit is taken when
  `src/native/landing/service_prepare_changes_config_and_pathspec_steps.rs`'s `config_needs_native` answers true,
  which it does for `commit.gpgsign`,
  `user.signingkey`,
  `commit.template`,
  `commit.cleanup`,
  `commit.verbose`,
  `commit.signoff`,
  `i18n.commitencoding`,
  `core.commentchar`,
  `core.commentstring`,
  any `gpg.*` key and any `trailer.*` key (`src/native/commit/native_commit_configuration.rs`),
  and when the branch is unborn,
  `HEAD` is detached,
  a merge or a cherry-pick is in progress,
  or the change list could not be read (`src/native/landing/service_prepare.rs`).
  Every commit of a workstation whose configuration sets `commit.gpgsign` takes it,
  and so did the commit issue 6931 was filed about.
- the route where the service builds the commit carries the change in the request,
  and `src/native/landing/service_land_objects_of_batch.rs` writes the commits with `git fast-import`,
  which sorts every tree it writes whatever the private index held,
  so a commit of that route never met the defect.

Both are measured,
not inferred.
On this workstation the installed wrapper's own timing record
(`<common git dir>/monochromatic-git-policy-cli-commit-timing.jsonl`)
holds a `git commit` step and no `git fast-import`,
and this workstation's Git configuration sets `commit.gpgsign=true`.
In a rented machine's fixture,
whose repository has no global configuration,
the service logged `steps="git config@2+1;git fast-import@3+6;git rev-parse@3+1;git update-ref@12+2"`
and no `git commit` step,
and every shape of that fixture landed the sorted tree.

## The change

`src/native/commit/commit_index_entries_at_named_paths.rs` sorts the spelled paths once and drops a repeated one,
before anything is read from the index:

```text
spelled.sort_unstable();
spelled.dedup();
```

The byte order of the path is the order Git's own index keeps,
so the sort needs nothing from the index itself.
The answer of `additions_at_named_paths` is now in that order and holds each path once,
and `CarriedAdditions.entries`' doc says so.
Nothing retries the commit,
nothing refuses a command line for the order its pathspecs stand in,
and a caller has nothing to reorder.

## The controls

Two controls in the executable's target,
`src/native/binary/binary_commit_shape_tree_tests.rs`:

- `a_named_path_commit_of_staged_additions_out_of_byte_order_lands_a_sorted_tree_of_one_name_each`:
  `a-b`,
  `a/x.txt` and `z/z.txt` are staged,
  the commit names them `z/z.txt`,
  `a/x.txt`,
  `a-b`,
  and the tree must hold `a-b`,
  `a/x.txt`,
  `base.txt` and `z/z.txt`,
  each once,
  with `git fsck --strict` silent.
  The pair `a-b` and the folder `a` is the one a reader orders wrongly by the bare names:
  a tree compares a folder as if its name ended with `/`,
  and `/` sorts after `-`.
- `a_named_path_commit_naming_one_path_twice_lands_that_path_once`:
  `twice.txt` is staged,
  the commit names it twice,
  and the tree must hold it once.

Each control writes `commit.verbose=true` into its own repository,
because a fixture holds no signing key and the embedded-message route never reaches the code they guard;
the key is one of the list above and changes no byte of a commit whose message came on the command line.
Without it both controls pass on the code that has the defect,
which is how the round first ran them.

## What the round did not verify

- The round ran the crate's jobs on one rented machine:
  check,
  clippy,
  the `commit` modules,
  the two controls and the whole `source_guard` module.
  It ran no whole-library run,
  no container gate,
  no guest arm and no mutation campaign.
- A control that reaches the route by signing a commit was not written:
  no fixture key exists on a rented machine,
  so `commit.verbose` stands in for it and the route is proved by the change's red run,
  not by a signature.
- The route distinction rests on two measured runs (one timing record and one service log),
  not on a reading of every branch of `needs_native`.
