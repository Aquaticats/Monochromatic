# The rented gate's checks on a fresh machine, and the prefix its machines are named by, 2026-12-01

Unapproved and non-final:
 the owner declares completion.
What stands here is what a round measured on a rented machine,
 and the two mends issue 6852 asked for.

## What a round met

`native:rented:gate` is the wrapper's whole gate on a machine a round rents
 (`package/git-policy/cli/bin/native-rented-gate.ts`;
 `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
 section "The whole gate runs on a rented machine,
 one command per run").
Two of its calls were wrong on 2026-12-01,
 both reported by rounds that used it:

- `checks <machine>` worked only on a machine a `gate` call had already unpacked the tree on.
  `gateScriptOf` laid the pushed archive down,
  and `checksScriptOf` began at a `cd` into a folder nothing had made,
  so a `checks` call as a round's first call ended with
  `sh: line 8: cd: /home/ubuntu/git-policy-cli-rented/repository: No such file or directory`
  (`package/git-policy/cli/doc/the-two-perf-service-controls-and-the-length-of-a-home-folder-2026-12-01.md`,
  section "A defect of the checks step,
  for its owner").
- The prefix every machine's name began with was the source constant `RENTED_GATE_NAME_PREFIX`,
  which a round was meant to edit to its own prefix.
  Round 6839 edited it and merged the edit,
  and `main` then named gate machines with that round's prefix,
  which the session's listing read as a finished round's leftovers.

## What the branch does

- `checksScriptOf` lays the pushed tree down itself:
  it removes the repository folder,
  makes it,
  extracts the archive the call pushed,
  and only then moves into it,
  runs `pnpm install --frozen-lockfile`,
  and starts the three checks.
  The tree is replaced whole,
  so a file the round deleted cannot still be checked,
  and the crate's compile output lives beside the tree (`RENTED_TARGET_DIR`),
  so the replacement costs an unpack and an install and never a rebuild.
  A `checks` call is therefore a round's first call on a fresh machine,
  as well as a call on a machine a gate has run on.
- Every gate call gives `--prefix <word>`,
  and `RENTED_GATE_NAME_PREFIX` is gone.
  A call that gives no prefix,
  gives empty text,
  or gives two is refused in `rentedGateOptionsOf`,
  which the entry point calls before it reads a backend,
  makes a log folder,
  or asks a provider.
  The sentence names the word to give.
  A name outside the prefix the call gave is refused against that prefix.
  The word is `mvm`'s own for a listing,
  so a round reads one word for one thing on both command lines:
  `mise exec -- mvm --backend ovh list --prefix <word>`.

## What was measured, on a rented machine

One `c3-16-flex` machine at a time,
 each named by the call that made it through `--prefix vq-`
 (three machines in all),
 each destroyed afterwards.
`vq-` and the machine names beside it are the samples of that day's measurements,
 not names a later round may type:
 a two-letter word can be a round's prefix,
 and a destroy ends every machine of the prefix it reads from the machine's own name.
`c3-16-flex` was out of stock in the region a create tries first,
 so the calls named `MVM_OVH_REGIONS=GRA11`,
 where the same size was in stock.

- A `checks` call as the first call on a fresh machine,
  `mise run //package/git-policy/cli:native:rented:gate -- --prefix vq- --flavor c3-16-flex checks vq-r1`,
  ended 0 after 576 s,
  and the machine's own timeline read back:

  ```text
  1796160489 unpack-start
  1796160495 unpack-end
  1796160500 checks-start
  1796160628 checks-end
  ```

  Its three checks each ended with their own status line,
  `CHECKS-END: lint:types 0`,
  `CHECKS-END: lint:oxlint 0`
  and `CHECKS-END: test:unit 0`,
  and the call printed `check lint:types: exit 0`,
  `check lint:oxlint: exit 0`,
  `check test:unit: exit 0`.
- A `gate` call given `--prefix vq-` named its machine `vq-r2` from that word alone,
  with no source file edited,
  and the provider's listing then held one machine of this prefix.
  The call was stopped after that measurement,
  and the machine destroyed:
  a whole container gate is no round's to run.
- The crate's own `native:rented:check` and `native:rented:clippy` ended 0 on `vq-r3`,
  and `native:rented:test` with the `source_guard` filter ended 257 tests run,
  257 passed.

## Where the controls are

- `package/git-policy/cli/bin/native-rented-gate.unit.test.ts`:
  the checks call's pushed step file is read back from the fixture's own log folder,
  and the gate call's one listing is read from the package's stand-in `mvm`;
  the five prefix cases cover the word read from the call,
  a name outside it,
  a call that gives none,
  and the refusal before any provider is asked.
- `package/git-policy/cli/bin/native-rented-gate-options.unit.test.ts`:
  the empty prefix and the doubled prefix.
- `package/git-policy/cli/bin/native-rented-gate-script.unit.test.ts`:
  `checksScriptOf` lays its own tree down before it moves into it.

## What else a reader of this record should know

Two defects on `main` at `3247ad8457` stopped the crate compiling and its `source_guard` module passing,
 neither of them this round's,
 and both mended here so that a rented machine can report a green crate at all:

- round C3's merge (`4453edce4b`) left `removal_command_path_tests.rs` setting a `blind` field that `bdd8f498d2` had
  already removed from `TheHoldersAForceAsksAbout`
  (`error[E0560]`,
  `could not compile ... (lib test)`);
- `5dd869a073` split the copy control into `a_real_process_in_a_copied_mount_namespace_is_not_outside`
  and left `source_guard/test_waits_not_yet_bounded.txt` naming the function the split left behind
  (`a_real_process_in_another_mount_namespace_is_outside`),
  so `every_test_wait_is_bounded` failed on a ledger line whose site is gone.

Both mends keep the claims they touch:
 no control's sentence or wait changed.

The ledger is a folder of files since 2026-12-08,
`source_guard/test_waits_not_yet_bounded/`,
one `.txt` file for each source folder,
so the file named above stood where the folder stands
(see `doc/the-ledger-of-unbounded-test-waits-is-one-file-for-each-source-folder-2026-12-08.md`).
