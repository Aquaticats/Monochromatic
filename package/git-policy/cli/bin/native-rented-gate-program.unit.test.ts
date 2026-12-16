/**
 The scratch folder a rented gate's own program works in, held to the rule its machine measured on 2026-12-10.

 The program runs as root on the machine while the package's three TypeScript checks run as the machine's account beside
 it, so every folder it makes is a folder the account's own programs must never be given: a scratch root inside the tree
 stood `root:root` and the checks' logger sink answered `EACCES: permission denied` for a whole gate (issue 6898,
 `doc/troubleshooting/a-root-run-gate-program-creates-a-folder-the-accounts-checks-cannot-write.md`).

 Two readings here, because either alone would pass on a shape that is not the fix: the exported root is read as a path,
 and the module's own source is read whole, so a later edit that spells the old path again fails here rather than on a
 rented machine an hour into a gate.

 Unapproved and non-final: the owner declares completion.
 */
import {
  mkdtempDisposable,
  readFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GATE_SCRATCH_ROOT,
  scratchFolderOf,
} from './native-rented-gate-program.ts';
import { RENTED_MACHINE_ROOT, } from './native-rented-machine-prepare.ts';

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const SCRATCH_PARENT = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The folder name the account's TypeScript checks write their own logs in, which no folder of this program may sit in.
 */
const ACCOUNT_LOG_FOLDER = 'node_modules';

/**
 Every quote a path in this module's code could be spelled behind, which is what the reading below searches for.

 A doc comment may name the folder it explains; what no later edit may do is spell it as a path the code then makes.
 */
const PATH_QUOTES: readonly string[] = [
  '\'',
  '"',
  '`',
];

await describe({
  name: 'the gate program a rented machine runs',
  children: [
    it({
      name: 'makes its scratch folders under the machine root and never inside the account\'s node_modules',
      fn: async () => {
        expect(GATE_SCRATCH_ROOT.startsWith(`${RENTED_MACHINE_ROOT}/`,),).toBe(true,);
        expect(GATE_SCRATCH_ROOT,).not.toContain(ACCOUNT_LOG_FOLDER,);
      },
    },),

    it({
      name: 'spells no node_modules path anywhere in its own code',
      fn: async () => {
        /**
         The module's own text, which a scratch root inside the tree would spell.
         */
        const source = await readFile(
          join(
            import.meta.dirname,
            'native-rented-gate-program.ts',
          ),
          'utf8',
        );
        for (const quote of PATH_QUOTES)
          expect(source.includes(`${quote}${ACCOUNT_LOG_FOLDER}`,),).toBe(false,);
      },
    },),

    it({
      name: 'makes one folder of its own per call under the base it is given',
      fn: async () => {
        await using folder = await mkdtempDisposable(join(
          SCRATCH_PARENT,
          'native-rented-gate-program-',
        ),);
        /**
         The base this control names in place of the machine root.
         */
        const base = join(
          folder.path,
          'gate-scratch',
        );
        /**
         The first call's own folder, and the second's, which must not be the same one.
         */
        const first = await scratchFolderOf({ base, },);
        const second = await scratchFolderOf({ base, },);
        expect(dirname(first,),).toBe(base,);
        expect(dirname(second,),).toBe(base,);
        expect(first,).not.toBe(second,);
        expect(first,).not.toContain(ACCOUNT_LOG_FOLDER,);
      },
    },),
  ],
},);
