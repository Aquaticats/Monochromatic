/**
 Runs cargo-about and cargo tree and checks every target's linked crates are covered.
 
 @module
 */

import {
  mkdir,
  readFile,
  rm,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  aboutTargets,
  acceptedLicenses,
} from './about-config.ts';
import { runCommand, } from './commands.ts';
import { newline, } from './format.ts';
import type { CargoAboutOutput, } from './types.ts';

/**
 Length of the ` (*)` marker cargo tree appends to a crate named twice.
 */
const DUPLICATE_MARKER_LENGTH = ' (*)'.length;

/**
 Cargo-about configuration, its accepted licenses and its declared targets.
 */
export type LoadedCargoAbout = {
  /**
   Raw `about.toml` text, whose accepted list the notice intro names.
   */
  readonly aboutConfig: string;
  /**
   Accepted SPDX identifiers in preference order.
   */
  readonly accepted: readonly string[];
  /**
   Target triples cargo-about and cargo tree must cover.
   */
  readonly targets: readonly string[];
  /**
   Cargo-about's parsed JSON output.
   */
  readonly about: CargoAboutOutput;
};

/**
 Checks that cargo-about's JSON has the two arrays the notice generator reads.
 
 @param value - parsed JSON value
 
 @returns whether the value carries license texts and crate entries
 */
function isCargoAboutOutput(value: unknown,): value is CargoAboutOutput {
  if (((typeof value) !== 'object') || (value === null)) return false;
  /**
   Loosely typed view of the two arrays the generator reads.
   */
  const candidate = value as {
    readonly licenses?: unknown;
    readonly crates?: unknown;
  };
  return Array.isArray(candidate.licenses,)
    && (candidate.licenses
      .length
      > 0)
    && Array.isArray(candidate.crates,);
}

/**
 Reads the cargo-about version line, explaining how to install the tool when it is missing.
 
 @param crateDirectory - folder holding the crate's about.toml
 
 @returns trimmed `cargo-about --version` output
 
 @throws when cargo-about is not on PATH or fails its version check
 */
async function cargoAboutVersion({ crateDirectory, }: { readonly crateDirectory: string; }): Promise<string> {
  try {
    /**
     Captured output of `cargo-about --version`.
     */
    const versionResult = await runCommand({
      command: 'cargo-about',
      args: ['--version',],
      cwd: crateDirectory,
    },);
    return versionResult.stdout
      .trim();
  }
  catch (error) {
    /**
     Failure text of the missing or broken cargo-about.
     */
    const detail = String(error,);
    throw new Error(
      `cargo-about is not on PATH (${detail.split(newline,)[0]}). Install the repository tools with \`pants --no-pantsd run //:chromapm.install\` and run this through the package's \`notices\` task.`,
      { cause: error, },
    );
  }
}

/**
 Reads `about.toml`, runs cargo-about and returns its output.
 
 @param crateDirectory - folder holding Cargo.toml, about.toml and Cargo.lock
 
 @param outputPath - notice file path, whose folder receives the temporary JSON
 
 @param features - space-separated Cargo features to enable
 
 @param skipFetch - whether to skip `cargo fetch --locked`
 
 @returns about configuration, accepted list, targets and cargo-about output
 
 @throws when cargo-about is missing or fails, or writes no license text
 
 @example
 ```ts
 const loaded = await loadCargoAbout({ crateDirectory: '.', outputPath: 'target/notices.txt' });
 ```
 */
export async function loadCargoAbout({
  crateDirectory,
  outputPath,
  features,
  skipFetch,
}: {
  readonly crateDirectory: string;
  readonly outputPath: string;
  readonly features?: string;
  readonly skipFetch?: boolean;
}): Promise<LoadedCargoAbout> {
  /**
   Raw text of the crate's `about.toml`.
   */
  const aboutConfig = await readFile(
    join(
      crateDirectory,
      'about.toml',
    ),
    'utf8',
  );
  /**
   Accepted licenses parsed from that text.
   */
  const accepted = acceptedLicenses(aboutConfig,);
  /**
   Targets parsed from that text.
   */
  const targets = aboutTargets(aboutConfig,);
  /**
   Feature arguments passed to cargo-about and cargo tree.
   */
  const featureArgs = features === undefined ? [] : [
    '--features',
    features,
  ];
  /**
   Cargo-about version line printed before work starts.
   */
  const aboutVersion = await cargoAboutVersion({ crateDirectory, },);
  console.log(`Using ${aboutVersion}`,);
  if (skipFetch !== true) {
    /**
     Output of `cargo fetch --locked`.
     */
    const fetchResult = await runCommand({
      command: 'cargo',
      args: [
        'fetch',
        '--locked',
      ],
      cwd: crateDirectory,
    },);
    process.stdout
      .write(fetchResult.stdout,);
    process.stderr
      .write(fetchResult.stderr,);
  }
  /**
   Temporary cargo-about JSON file beside the output.
   */
  const aboutJson = `${outputPath}.about.json`;
  await mkdir(
    dirname(outputPath,),
    { recursive: true, },
  );
  await rm(
    aboutJson,
    { force: true, },
  );
  /**
   Output of `cargo-about generate`.
   */
  const generateResult = await runCommand({
    command: 'cargo-about',
    args: [
      '--color',
      'never',
      'generate',
      '--format',
      'json',
      '--frozen',
      '--fail',
      '--config',
      'about.toml',
      ...featureArgs,
      '--output-file',
      aboutJson,
    ],
    cwd: crateDirectory,
  },);
  process.stdout
    .write(generateResult.stdout,);
  process.stderr
    .write(generateResult.stderr,);
  /**
   Parsed JSON cargo-about wrote.
   */
  const parsed: unknown = JSON.parse(await readFile(
    aboutJson,
    'utf8',
  ),);
  await rm(
    aboutJson,
    { force: true, },
  );
  if (!isCargoAboutOutput(parsed,)) throw new Error('cargo-about wrote no license text',);
  return {
    aboutConfig,
    accepted,
    targets,
    about: parsed,
  };
}

/**
 Turns one `cargo tree` line into a `name version` crate key.
 
 @param line - line printed by `cargo tree --format '{p}'`
 
 @returns crate key without a trailing registry annotation
 
 @example
 ```ts
 const key = crateKeyFromTreeLine('serde v1.0.0 (registry+https://github.com/rust-lang/crates.io-index)');
 ```
 */
function crateKeyFromTreeLine(line: string,): string {
  /**
   Line without a trailing ` (*)` duplicate marker.
   */
  const withoutDuplicateMarker = line.endsWith(' (*)')
    ? line.slice(
      0,
      -DUPLICATE_MARKER_LENGTH,
    )
    : line;
  /**
   Index of the space and parenthesis around the registry annotation.
   */
  const annotation = withoutDuplicateMarker.indexOf(' (',);
  /**
   Line before the registry annotation.
   */
  const withoutAnnotation = annotation === (-1)
    ? withoutDuplicateMarker
    : withoutDuplicateMarker.slice(
      0,
      annotation,
    );
  return withoutAnnotation.replace(
    ' v',
    ' ',
  );
}

/**
 Runs `cargo tree` for every target and checks its linked crates are covered.
 
 @param crateDirectory - folder holding Cargo.toml, about.toml and Cargo.lock
 
 @param targets - target triples from about.toml
 
 @param features - space-separated Cargo features to enable
 
 @param covered - crate keys cargo-about and the Slint section cover
 
 @returns union of linked crate keys across all targets
 
 @throws when a target links a crate outside the covered set
 
 @example
 ```ts
 const linked = await checkLinkedCrates({ crateDirectory: '.', targets, covered });
 ```
 */
export async function checkLinkedCrates({
  crateDirectory,
  targets,
  features,
  covered,
}: {
  readonly crateDirectory: string;
  readonly targets: readonly string[];
  readonly features?: string;
  readonly covered: ReadonlySet<string>;
}): Promise<Set<string>> {
  /**
   Feature arguments passed to cargo tree.
   */
  const featureArgs = features === undefined ? [] : [
    '--features',
    features,
  ];
  /**
   Linked crate keys found for each target.
   */
  const perTarget = await Promise.all(targets.map(async function linkedOfTarget(target: string,): Promise<{
    readonly target: string;
    readonly linked: readonly string[];
  }> {
    /**
     Output of `cargo tree` for this target.
     */
    const tree = await runCommand({
      command: 'cargo',
      args: [
        'tree',
        '--frozen',
        '--edges',
        'normal,no-proc-macro',
        '--target',
        target,
        ...featureArgs,
        '--prefix',
        'none',
        '--format',
        '{p}',
      ],
      cwd: crateDirectory,
    },);
    process.stderr
      .write(tree.stderr,);
    /**
     Distinct third-party crate keys linked into this target.
     */
    const linked = [...new Set(tree.stdout
      .split(newline,)
      .filter(function isRegistryCrate(line: string,): boolean {
        return (line.length > 0) && (!line.includes(' (/',));
      },)
      .map(crateKeyFromTreeLine,),),].toSorted(function byName(
        left: string,
        right: string,
      ): number {
        return left.localeCompare(right,);
      },);
    return {
      target,
      linked,
    };
  },));
  /**
   Union of crates linked into any target.
   */
  const linkedUnion = new Set<string>();
  for (const {
    target,
    linked,
  } of perTarget) {
    /**
     Linked crates not covered by cargo-about or the Slint section.
     */
    const missing = linked.filter(function notCovered(key: string,): boolean {
      return !covered.has(key,);
    },);
    if (missing.length > 0) {
      throw new Error(`${target} links crates the notice does not cover: ${missing.join(', ',)}`,);
    }
    for (const key of linked) linkedUnion.add(key,);
    console.log(`${target}: ${String(linked.length,)} third-party crates linked, all covered`,);
  }
  return linkedUnion;
}
