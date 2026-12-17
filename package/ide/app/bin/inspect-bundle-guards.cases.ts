// cases for inspect-bundle-guards.
import {
  chmod,
  readFile,
  realpath,
  writeFile
} from 'node:fs/promises';
import {
  join,
  resolve
} from 'node:path';
/**
 The DATA_FILE_MODE value used by this script.
 */
export const DATA_FILE_MODE = 0o644;
/**
 The runtime value.
 */
export const runtime: string = (await realpath(resolve(((process.env
  .usage_runtime
  === undefined) || (process.env
    .usage_runtime
    === '')) ? 'target/release/runtime' : process.env
      .usage_runtime)));
/**
 Change one byte in the middle of an embedded file's only occurrence in the copy.
 
@param sourceFile - The sourceFile argument.
 
 @returns The flipInside result.

 @internal
 */
export function flipInside(sourceFile: string) {
  return async function copyCallback(copy: string): Promise< void > {
  /**
   The bytes value.
   */
    const bytes = (await readFile(copy));
  /**
   The needle value.
   */
    const needle = (await readFile(sourceFile));
  /**
   The at value.
   */
    const at = bytes.indexOf(needle);
    if (at === (-1)) throw new Error(`${sourceFile  } is not embedded in ${
     copy}`);
    if (bytes.indexOf(
      needle,
      at + 1
    ) >= 0) throw new Error(`${sourceFile  } occurs twice in ${
     copy
     }; damaging one occurrence would be ambiguous`);
  /**
   The middle value.
   */
    const middle = at + Math.floor(needle.length / 2);
    bytes[middle] = (bytes[middle] ?? 0) ^ 0x01;
    (await writeFile(
      copy,
      bytes
    ));
  };
}
/**
 `checks` are the checks run on the damaged copy; `fails` maps each check expected to fail to a phrase of its message.
 Checks named in `checks` but not in `fails` must still pass, which shows a failure is specific to its damage.
 */
export type GuardCase = {
  readonly name: string;
  readonly damage: (copy: string) => void | Promise<void>;
  readonly checks: readonly string[];
  readonly fails: Record<string, string>;
};
/**
 The cases value.
 */
export const cases: GuardCase[] = [
  {
    name: 'executable-bit-cleared',
    damage: async function damageCopy(copy: string): Promise<void> {  (await chmod(
      copy,
      DATA_FILE_MODE
    )); },
    checks: [
      'inventory',
      'license-texts'
    ],
    fails: {
      inventory: 'is not executable',
      'license-texts': 'could not run'
    }
  },
  {
    name: 'embedded-query-damaged',
    damage: flipInside(join(
      runtime,
      'queries/sql/highlights.scm'
    )),
    checks: [
      'inventory',
      'license-texts',
      'lone-copy-highlights'
    ],
    fails: {
      inventory: 'runtime/queries/sql/highlights.scm',
      'lone-copy-highlights': 'runtime/queries/sql/highlights.scm embedded in'
    }
  },
  {
    name: 'embedded-grammar-damaged',
    damage: flipInside(join(
      runtime,
      'grammars/sql.so'
    )),
    checks: [
      'inventory',
      'license-texts',
      'lone-copy-highlights'
    ],
    fails: {
      inventory: 'runtime/grammars/sql.so',
      'lone-copy-highlights': 'runtime/grammars/sql.so embedded in'
    }
  },
  {
    name: 'embedded-grammar-notice-damaged',
    damage: flipInside(join(
      runtime,
      'licenses/rust/LICENSE'
    )),
    checks: [
      'inventory',
      'license-texts'
    ],
    fails: {
      inventory: 'runtime/licenses/rust/LICENSE',
      'license-texts': 'runtime/licenses/rust/LICENSE'
    }
  },
  {
    name: 'embedded-font-notice-damaged',
    damage: flipInside(resolve('asset/font/Inter-LICENSE.txt')),
    checks: [
      'inventory',
      'license-texts'
    ],
    fails: {
      inventory: 'LICENSES/font/Inter-LICENSE.txt',
      'license-texts': 'LICENSES/font/Inter-LICENSE.txt'
    }
  },
  {
    name: 'embedded-application-license-damaged',
    damage: flipInside(resolve('LICENSES/LGPL-3.0-or-later.txt')),
    checks: [
      'inventory',
      'license-texts'
    ],
    fails: {
      inventory: 'LICENSES/LGPL-3.0-or-later.txt',
      'license-texts': 'LICENSES/LGPL-3.0-or-later.txt'
    }
  },
  {
    name: 'embedded-helix-license-damaged',
    damage: flipInside(join(
      runtime,
      'Helix-LICENSE'
    )),
    checks: [
      'inventory',
      'license-texts'
    ],
    fails: {
      inventory: 'runtime/Helix-LICENSE',
      'license-texts': 'runtime/Helix-LICENSE'
    }
  },
  {
    name: 'embedded-crate-licenses-damaged',
    damage: flipInside(resolve(
      runtime,
      '..',
      '..',
      'crate-licenses.json'
    )),
    checks: [
      'inventory',
      'license-texts',
      'crate-licenses'
    ],
    fails: {
      inventory: 'LICENSES/crates.json',
      'license-texts': 'LICENSES/crates.json',
      'crate-licenses': 'LICENSES/crates.json'
    }
  },
];
