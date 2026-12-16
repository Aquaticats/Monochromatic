/**
 Guard: the companion's deadline cites a timing taken in a guest, and the page it cites carries that timing as a ratio
 to the same probe on an idle guest.

 `COMPANION_DEADLINE` is 100 ms, and the project's rule asks for a workload measurement or an owner decision beside every
 shipped limit (`AGENTS.md`, rule `LQM`). The value cited five interleaved rounds measured on this workstation on
 2026-11-24 (`doc/planning/cli-git-zfs-account-companion-cost.md`), and that page said its guest arm reported no second
 timing. Issue 6661 saw the companion answer past that deadline in a guest that shared a building host, so the round of
 2026-12-03 took the same probe in a guest, once while this crate built beside it and once with that build idle, and
 reported the two as a ratio with its range.

 This check is the guard on that record. It reads the page and the constant's own doc, because the crate's own Rust
 controls cannot: a rented machine receives the crate's sources with its `README.md` and `SPEC.md` and no `doc/` folder
 (`bin/native-rented-machine-worktree-snapshot.ts`), so a Rust control of a page would find nothing there.
 */
import { readFileSync, } from 'node:fs';
import { resolve, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Repository root, four levels above this script's directory.
 */
const repositoryRoot = resolve(
  import.meta.dirname,
  '../../../..',
);

/**
 The page the companion's deadline cites, which is where a reader meets what its measurement did and did not cover.
 */
const costPagePath = 'doc/planning/cli-git-zfs-account-companion-cost.md';

/**
 The constant's own doc, which is where the value sits and where its citation stands.
 */
const deadlineSourcePath =
  'package/git-policy/cli/src/making_and_mounting_a_worktree_clone/the_account_companion_of_the_zfs_add/companion_deadline.rs';

/**
 The heading the page gained for the guest arm's figures.
 */
const guestArmHeading = '### The companion in a guest that builds beside it';

/**
 The words the arm's own output lines begin with, and the ratio range its last line states.
 */
const guestRatioLine = 'COMPANION GUEST COST ratio-range=';

/**
 The sentence that makes every ratio on the page carry a denominator measured in the same round.
 */
const denominatorSentence = 'of the same probe on an idle guest';

/**
 The words of the constant's doc that cite the guest timing beside the host's.
 */
const guestCitation = 'in a guest that builds beside it';

/**
 The text of a file below the repository root.

 @param path - the file's `/`-separated path below the repository root

 @returns the file's whole text
 */
function textOf(path: string,): string {
  return readFileSync(
    resolve(
      repositoryRoot,
      path,
    ),
    'utf8',
  );
}

await describe({
  name: 'the companion deadline cites a guest timing',
  children: [
    it({
      name: 'the page states the guest arm\'s figures under its own heading',
      fn: async () => {
        expect(textOf(costPagePath,),).toContain(guestArmHeading,);
      },
    }),
    it({
      name: 'the page carries the guest ratio range the arm printed and its idle denominator',
      fn: async () => {
        const page = textOf(costPagePath,);
        expect(page,).toContain(guestRatioLine,);
        expect(page,).toContain(denominatorSentence,);
      },
    }),
    it({
      name: 'the constant\'s own doc cites the guest timing beside the host\'s',
      fn: async () => {
        expect(textOf(deadlineSourcePath,),).toContain(guestCitation,);
      },
    }),
  ],
});
