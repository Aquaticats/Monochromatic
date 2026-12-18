// crate license check for inspect-bundle.
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
import { readFile } from 'node:fs/promises';
import { spawnProcess } from './async-child-process.ts';
import { crateLicenseSections } from './crate-license-sections.ts';
import {
  whitespaceSeparatedTokens,
  withoutUsedByPrefix
} from './crate-license-listing.ts';
import { registryCratesNamedIn } from './registry-crate-paths.ts';
import {
  demand,
  isFile,
  crateLicensesFile,
  linkedCratesFile,
  executable,
  artifact,
  VALUE_64,
  BYTES_PER_KIBIBYTE,
  VALUE_600,
  VALUE_78,
  VALUE_12,
  binary
} from './inspect-bundle.setup.ts';
import { checks } from './inspect-bundle.checks.ts';

/**
 Assert the crate-licenses list read by the license check.

 @param value - The parsed licenses JSON.

 @returns Whether the value matches the shape.

 @internal
 */
function assertCrateLicenses(value: unknown): value is {
  readonly licenses: readonly {
    readonly name: string;
    readonly id: string;
    readonly text: string;
    readonly crates: readonly {
      readonly name: string;
      readonly version: string
    }[]
  }[]
} {
  return isJsonObject(value) && Array.isArray(value.licenses);
}

// The Rust crate license list: `--licenses` prints one section per text of target/crate-licenses.json, with its
// heading, its crates, and the text in full; every crate `cargo tree --edges normal,no-proc-macro` lists as linked
// (the linked-crates task writes target/linked-crates.txt) and every registry crate whose source path the
// executable itself names is among the crates printed.
checks['crate-licenses'] = async function valueCallback(): Promise<Record<string, unknown>> {
  demand({
    condition: (await isFile(crateLicensesFile)),
    message: `${crateLicensesFile  } is missing; run the notices task`
  });
  demand({
    condition: (await isFile(linkedCratesFile)),
    message: `${linkedCratesFile  } is missing; run the linked-crates task`
  });
  /**
   The crate licenses text.
   */
  const crateLicensesText = (await readFile(
    crateLicensesFile,
    'utf8'
  ));
  /**
   The list value.
   */
  const list = parseJsonAs({
    text: crateLicensesText,
    guard: assertCrateLicenses
  });
  demand({
    condition: Array.isArray(list.licenses) && (list.licenses
      .length
      > 0),
    message: `${crateLicensesFile  } lists no license text`
  });
  /**
   The listing value.
   */
  const listing = (await spawnProcess({
    program: executable,
    args: ['--licenses'],
    options: {
      env: {},
      cwd: artifact,
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE,
      timeout: 60_000
    }
  }));
  demand({
    condition: !listing.error,
    message: `could not run ${
       executable
       } --licenses: ${
       listing.error
         ?.message}`
  });
  demand({
    condition: listing.status === 0,
    message: `${executable
       } --licenses exited with status ${
       listing.status
       }: ${
       listing.stderr
         .toString('utf8')
         .slice(
        0,
        VALUE_600
        )}`
  });
  /**
   The printed value.
   */
  const printed = listing.stdout
    .toString('utf8');
  /**
   The rule value.
   */
  const rule = '='.repeat(VALUE_78);
  /**
   The sections value.
   */
  const sections = crateLicenseSections(printed);
  demand({
    condition: sections.length
      === list.licenses
        .length,
    message: `--licenses printed ${
       sections.length
       } crate license sections, the list holds ${
       list.licenses
         .length}`
  });
  /**
   The covered value.
   */
  const covered = new Set<string>();
  for (const [index, license] of list.licenses
    .entries()) {
    /**
     The found value.
     */
    const found = sections[index];
    if (found === undefined) throw new Error(`crate license section ${  index
       } was not printed`);
    /**
     The anonymous value.
     */
    const {
      whole,
      name,
      id,
      count,
      usedBy
    } = found;
    demand({
      condition: (name === license.name) && (id === license.id),
      message: `crate license section ${  index
         } names ${
         name
         } (${
         id
         }), the list ${
         license.name
         } (${
         license.id
         })`
    });
    /**
     The tokens value.
     */
    const tokens = whitespaceSeparatedTokens(withoutUsedByPrefix(usedBy)
      .replaceAll(
      ',',
      ' '
      ));
    /**
     The crates value.
     */
    const crates: string[] = [];
    for (let at = 0; (at + 1)
      < tokens.length; at += 2) crates.push(`${tokens[at]  } ${
         tokens[at + 1]}`);
    /**
     The expected value.
     */
    const expected = license.crates
      .map(function mapItem(item) { return `${item.name  } ${  item.version}`; });
    demand({
      condition: (Number(count) === expected.length) && (crates.join(',') === expected.join(',')),
      message: `crate license section ${  index
         } (${
         id
         }) lists ${
         crates.join(', ')
         } instead of ${
         expected.join(', ')}`
    });
    demand({
      condition: printed.includes(whole + license.text),
      message: `the ${  id
         } text for ${
         expected[0]
         } is not printed in full under its heading`
    });
    for (const item of crates) covered.add(item);
  }
  /**
   The linked value.
   */
  const linked = (await readFile(
    linkedCratesFile,
    'utf8'
  ))
    .split('\n')
    .filter(Boolean)
    .filter(function filterLine(line) { return !line.startsWith('ide '); });
  /**
   The uncovered value.
   */
  const uncovered = linked.filter(function filterItem(item) {
    return !covered.has(item); 
  });
  demand({
    condition: uncovered.length === 0,
    message: `${uncovered.length
       } of ${
       linked.length
       } linked crates have no license text: ${
       uncovered.slice(
        0,
        VALUE_12
      )
         .join(', ')}`
  });
  /**
   The named value.
   */
  const named = new Set<string>(registryCratesNamedIn((await binary()).toString('latin1'))
    .map(function mapCrate(crate) { return `${crate.name  } ${  crate.version}`; }));
  /**
   The unnamed value.
   */
  const unnamed = [...named].filter(function filterItem(item) {
    return !covered.has(item); 
  });
  demand({
    condition: unnamed.length === 0,
    message: `crates whose sources the executable names have no license text: ${  unnamed.join(', ')}`
  });
  return {
    texts: list.licenses
      .length,
    cratesCovered: covered.size,
    linkedCrates: linked.length,
    cratesNamedInTheExecutable: named.size
  };
};
