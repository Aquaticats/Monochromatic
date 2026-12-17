#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- Each case changes one shared fixture or records into one results list in order, so the cases run one after another. */
// Observe the bundle checks failing on damaged copies of a single application executable.
// Each case damages its own copy below the private agent scratch root; the checked executable is only read.
// These cases damage the file itself. Checks of run-time behavior (the cache comparison, ignoring a user Helix
// runtime, the digest check of embedded parts) need an executable built without that behavior; the package
// README, under "Bundle checks", records those controls, run with inspect:bundle on a deliberately altered build.
import { spawnProcess } from './async-child-process.ts';
import {
  chmod,
  copyFile,
  mkdtemp,
  readFile,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  join,
  resolve
} from 'node:path';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The DATA_FILE_MODE value used by this script.
 */
const DATA_FILE_MODE = 0o644;
/**
 The VALUE_64 value used by this script.
 */
const VALUE_64 = 64;
/**
 The BYTES_PER_KIBIBYTE value used by this script.
 */
const BYTES_PER_KIBIBYTE = 1_024;
/**
 The EXECUTABLE_FILE_MODE value used by this script.
 */
const EXECUTABLE_FILE_MODE = 0o755;
/**
 The VALUE_300 value used by this script.
 */
const VALUE_300 = 300;

/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Guard scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The executable value.
 */
const executable = (await realpath(resolve(process.env
  .usage_file
  || 'dist/monochromatic-ide')));
/**
 The runtime value.
 */
const runtime = (await realpath(resolve(process.env
  .usage_runtime
  || 'target/release/runtime')));
/**
 The artifact value.
 */
const artifact = (await realpath(
  (await mkdtemp(join(
    privateRoot,
    'ide-bundle-guard-'
  ))),
));
console.log(`BUNDLE_GUARD_ARTIFACT=${  artifact}`);

/**
 Change one byte in the middle of an embedded file's only occurrence in the copy.
 
@param sourceFile - The sourceFile argument.
 
 @returns The flipInside result.
 */
function flipInside(sourceFile: string) {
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
type GuardCase = {
  readonly name: string;
  readonly damage: (copy: string) => void | Promise<void>;
  readonly checks: readonly string[];
  readonly fails: Record<string, string>;
};
/**
 The cases value.
 */
const cases: GuardCase[] = [
  {
    name: 'executable-bit-cleared',
    damage: async function damageCopy(copy) {  (await chmod(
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
/**
 The only value.
 */
const only = process.env
  .usage_only ? new Set(process.env
    .usage_only
    .split(',')) : undefined;
/**
 The selected value.
 */
const selected = only ? cases.filter(function filterItem(item) {
  return only.has(item.name); 
}) : cases;
if (only && (selected.length !== only.size)) throw new Error(`Unknown guard name in: ${
   process.env
     .usage_only}`);

/**
 The CheckRecord type.
 */
type CheckRecord = {
  readonly name: string;
  readonly passed: boolean;
  readonly detail?: unknown
};
/**
 The results value.
 */
const results: unknown[] = [];
/**
 The inspect function.

 @returns The inspect result.
 */
async function inspect({
  name,
  file,
  checks
}: {
  readonly name: string;
  readonly file: string;
  readonly checks: readonly string[]
}): Promise< {
  readonly status: number | null;
  readonly records: readonly CheckRecord[]
} > {
  /**
   The run value.
   */
  const run = (await spawnProcess(
    process.execPath,
    ['bin/inspect-bundle.ts'],
    {
      encoding: 'utf8',
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE,
      env: {
        ...process.env,
        usage_file: file,
        usage_runtime: runtime,
        usage_only: checks.join(',')
      }
    }
  ));
  /**
   The output value.
   */
  const output = (run.stdout ?? '') + (run.stderr ?? '');
  (await writeFile(
    join(
      artifact,
      `${name  }.log`
    ),
    output
  ));
  if (run.error) throw run.error;
  /**
   The records value.
   */
  const records = output.split('\n')
    .filter(function filterLine(line) { return line.startsWith('{"name":'); })
    .map(function mapLine(line) { return JSON.parse(line); });
  if (records.length !== checks.length) throw new Error(`Expected ${  checks.length
     } check records for ${
     name
     }, saw ${
     records.length
     }; inspect ${
     artifact}`);
  return {
    status: run.status,
    records
  };
}
/**
 The note function.

 @param entry - The entry argument.
 */
async function note(entry: unknown): Promise< void > {
  results.push(entry);
  (await writeFile(
    join(
      artifact,
      'results.json'
    ),
    JSON.stringify(
      results,
      null,
      2
    )
  )); console.log(JSON.stringify(entry));
}

/**
 The undamaged executable passes every check any case runs; this is the baseline for all of them.
 */
const used = [...new Set(selected.flatMap(function flatMapItem(item) {
  return item.checks; 
}))];
/**
 The baseline value.
 */
const baseline = (await inspect({
  name: 'baseline',
  file: executable,
  checks: used
}));
/**
 The baseline passed value.
 */
const baselinePassed = (baseline.status === 0)
  && baseline.records
    .every(function everyRecord(record) { return record.passed; });
(await note({
  name: 'baseline',
  phase: 'intact',
  checks: used,
  accepted: baselinePassed
}));
if (!baselinePassed) throw new Error(`The intact executable does not pass its checks; inspect ${  artifact}`);

for (const item of selected) {
  /**
   The copy value.
   */
  const copy = join(
    artifact,
    `${item.name  }-monochromatic-ide`
  );
  (await copyFile(
    executable,
    copy
  ));
  (await chmod(
    copy,
    EXECUTABLE_FILE_MODE
  ));
  await item.damage(copy);
  /**
   The anonymous value.
   */
  const {
    status,
    records
  } = (await inspect({
    name: item.name,
    file: copy,
    checks: item.checks
  }));
  /**
   The verdicts value.
   */
  const verdicts = records.map(function mapRecord(record) {
    /**
     The phrase value.
     */
    const phrase = item.fails[record.name];
    /**
     The as expected value.
     */
    const asExpected = phrase === undefined ? record.passed : (!record.passed)
      && String(record.detail)
        .includes(phrase);
    return {
      check: record.name,
      expected: phrase === undefined ? 'pass' : `fail: ${  phrase}`,
      passed: record.passed,
      asExpected,
      detail: record.passed ? undefined : String(record.detail)
        .slice(
        0,
        VALUE_300
        )
    };
  });
  /**
   The accepted value.
   */
  const accepted = (status !== 0) && verdicts.every(function everyVerdict(verdict) {
    return verdict.asExpected; 
  });
  (await note({
    name: item.name,
    phase: 'damaged',
    status,
    accepted,
    verdicts
  }));
  if (!accepted) throw new Error(`Unexpected result for ${  item.name
     }; inspect ${
     artifact}`);
}
console.log(`Bundle guard controls passed: ${  artifact
   } (${
   selected.length
   } of ${
   cases.length
   } cases)`);
/* oxlint-enable eslint/no-await-in-loop */
