/**
 What one `layout-` block of the repository linter's configuration says about a lifted package, and everything it says
 that the two layout rules refuse.

 A library the plan lifts leaves the program crate for `package/<job>/core-rust`, and the plan decides that each lifted
 package carries the two layout rules with allow lists of its own, written by the round that lifts it
 (`doc/planning/cli-git-source-layout-target-tree.md`, "What the split's command reads once a library has left the
 crate": "Each lifted package gets the two layout rules, with allow lists of its own, written by the round that lifts
 it.").

 A block and its two lists are one change, because of how the linter reads them. It resolves an allow list at the path the
 block writes, taken from the folder the configuration file sits in and never from the folder a run started in
 (`package/linter/monochromatic-lint/src/layout_step_packages.rs`, `select_packages`: `plan.config.base.join(path)`), and
 it refuses a list it cannot read instead of passing the files the block covers: the rule is then reported as not checked,
 and the repository's lint ends red (`package/linter/monochromatic-lint/src/layout_step_diagnostics.rs`, `list_for`, whose
 message says the rule "names an allow list that cannot be read, so the rule was not checked"). So a package's block that
 landed without its lists makes every run of the repository's lint red, wherever it was started.

 What this module reads of a block, it reads from the text and trusts none of it: a block that writes no name, no glob, no
 rule, no severity or no list is a block whose faults say so.
 */
import { stat, } from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { isRecord, } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/fs-guards.ts';

//region The names a block of this shape is read by

/**
 What every block of this shape is called, which is the prefix its `"name"` begins with.
 */
export const LAYOUT_BLOCK_PREFIX: string = 'layout-';

/**
 The folder a lifted library's crate stands in, below its package folder.
 */
export const CORE_RUST_FOLDER: string = 'core-rust';

/**
 The ending every Rust source's name carries, which the glob a block writes ends with.
 */
export const RUST_SOURCE_ENDING: string = '.rs';

/**
 The folder rule's diagnostic code, which is the name a block gives the rule it turns on.
 */
export const FOLDER_RULE: string = 'rust/folder-uses-links';

/**
 The file rule's diagnostic code.
 */
export const FILE_RULE: string = 'rust/file-order-in-folder';

/**
 The severity a rule of a block of this shape is turned on at.
 */
export const ERROR_SEVERITY: string = 'error';

/**
 The folder beside a lifted package's crate that holds its two layout allow lists, at the name the program's own folder
 carries.
 */
export const ALLOW_LIST_FOLDER: string = 'layout-allow-list';

/**
 The file the folder rule's allow list is written in, at the name the program's own list carries.
 */
export const FOLDER_RULE_LIST_FILE: string = 'folder-rule.txt';

/**
 The file the file rule's allow list is written in.
 */
export const FILE_RULE_LIST_FILE: string = 'file-rule.txt';

/**
 The answer that stands for a text a block does not write, since no name, severity or list of this shape is empty.
 */
const NOTHING_WRITTEN = '';

/**
 The separator of a glob's parts, and of a path's.
 */
const PATH_SEPARATOR = '/';

/**
 The first part of every glob and path this module reads, which is the repository's own `package` folder.
 */
const PACKAGES_FOLDER = 'package';

/**
 The ending of the glob one block writes for one package's crate, after its `package/<job>/core-rust` beginning.
 */
const CRATE_GLOB_ENDING = `/**/*${RUST_SOURCE_ENDING}`;

//endregion The names a block of this shape is read by

//region What one block and one rule are, as the configuration writes them

/**
 One thing a block says that the two rules refuse.

 The block is what a reader acts on, and the message names the package the fault is about, so a log says which package the
 two rules are not enforced for.
 */
export type LayoutBlockFault = {
  /**
   The `"name"` of the block the fault is about, or the configuration file's name when the file is what failed.
   */
  readonly block: string;
  /**
   What stands where the shape asks for something else, and what a round writes instead.
   */
  readonly message: string;
};

/**
 One block of the configuration, as much of it as this module asks about.

 Every field answers a text a block that writes nothing leaves empty, which is `NOTHING_WRITTEN` and never a missing
 value: this package models absence without a nullish union.
 */
export type LayoutBlock = {
  /**
   The block's `"name"`.
   */
  readonly name: string;
  /**
   The globs its `"files"` names, in the order the file writes them.
   */
  readonly files: readonly string[];
  /**
   The rules it turns on, each by the name the linter gives it.
   */
  readonly rules: Readonly<Record<string, unknown>>;
};

/**
 What one list answers: whether it stands as a regular file, and why no answer came when none did.

 The two are exclusive, and the reason is empty when the list stood.
 */
export type ListStanding = {
  /**
   Whether a regular file answers at the list's path.
   */
  readonly stands: boolean;
  /**
   Why the question could not be answered, which is empty when it was.
   */
  readonly failure: string;
};

/**
 One rule of a block, as the block writes it.
 */
export type LayoutRule = {
  /**
   The severity the rule is turned on at.
   */
  readonly severity: string;
  /**
   The allow list the rule names.
   */
  readonly allow: string;
};

//endregion What one block and one rule are, as the configuration writes them

//region Reading a block and a rule from the text

/**
 One text of a block's field, or the answer that the block writes none.

 @param value - the field's value as the strict reader answered it

 @returns the text, or `NOTHING_WRITTEN` when the field holds something else

 @example
 ```ts
 textOf({ value: 'package/a/core-rust/**\/*.rs' }); // the same text
 ```
 */
function textOf({ value, }: {
  readonly value: unknown;
},): string {
  return (typeof value) === 'string' ? value : NOTHING_WRITTEN;
}

/**
 One value read as a block of the configuration, with whatever it left out answered as nothing written.

 @param value - one entry of the configuration's array, as the text writes it

 @returns the block's name, files and rules as far as it writes them

 @example
 ```ts
 const block = blockOf({ value: { name: 'layout-a', files: ['package/a/core-rust/**\/*.rs'] } });
 ```
 */
export function blockOf({ value, }: {
  readonly value: unknown;
},): LayoutBlock {
  if (!isRecord(value,)) return {
    name: NOTHING_WRITTEN,
    files: [],
    rules: {},
  };
  /**
   The block's `"files"`, of which a block that writes none, or writes something else, holds no glob.
   */
  const files: readonly string[] = Array.isArray(value.files)
    ? value.files
      .filter(function isText(one: unknown) {
        return (typeof one) === 'string';
      },)
    : [];
  return {
    name: textOf({ value: value.name, },),
    files,
    rules: isRecord(value.rules,) ? value.rules : {},
  };
}

/**
 One rule of a block, as the block writes it.

 @param rules - the block's `"rules"` object

 @param code - the rule's diagnostic code, which is the name the block gives the rule

 @returns the severity and the allow list the block writes for that rule

 @example
 ```ts
 const rule = ruleOf({ rules: block.rules, code: FOLDER_RULE });
 ```
 */
export function ruleOf({
  rules,
  code,
}: {
  readonly rules: Readonly<Record<string, unknown>>;
  readonly code: string;
},): LayoutRule {
  /**
   The rule's own settings, which a block that turns it on writes as an object.
   */
  const settings = rules[code];
  if (!isRecord(settings,)) return {
    severity: NOTHING_WRITTEN,
    allow: NOTHING_WRITTEN,
  };
  return {
    severity: textOf({ value: settings.severity, },),
    allow: textOf({ value: settings.allow, },),
  };
}

//endregion Reading a block and a rule from the text

//region The paths of a lifted package's crate and its two lists

/**
 The package folders one block's `"files"` names under `package/<job>/core-rust`.

 A glob and a plain path are read the same way, because what the two rules ask is which package's crate a block covers and
 never how its glob is spelled.

 @param files - the globs a block writes

 @returns the job names of the packages whose crate a glob names, once each, in the order the block writes them

 @example
 ```ts
 packagesOf({ files: ['package/a/core-rust/**\/*.rs'] }); // ['a']
 ```
 */
export function packagesOf({ files, }: {
  readonly files: readonly string[];
},): readonly string[] {
  /**
   Every package the block names, once each.
   */
  const found = new Set<string>();
  for (const file of files) {
    /**
     The parts of one glob, which name a package's crate when its first three are `package`, a job, and the crate folder.
     */
    const parts = file.split(PATH_SEPARATOR,);
    if ((parts[0] !== PACKAGES_FOLDER) || (parts[2] !== CORE_RUST_FOLDER)) continue;
    /**
     The job name of the package this glob names.
     */
    const job = parts[1] ?? NOTHING_WRITTEN;
    if (job !== NOTHING_WRITTEN) found.add(job,);
  }
  return [...found,];
}

/**
 The one glob a block of this shape writes for one package's crate.

 @param job - the package's job name, which is the folder under `package/` its crate stands in

 @returns the glob, relative to the repository's root

 @example
 ```ts
 crateGlobOf({ job: 'a' }); // package/a/core-rust/**\/*.rs
 ```
 */
export function crateGlobOf({ job, }: {
  readonly job: string;
},): string {
  return `${PACKAGES_FOLDER}${PATH_SEPARATOR}${job}${PATH_SEPARATOR}${CORE_RUST_FOLDER}${CRATE_GLOB_ENDING}`;
}

/**
 The allow list of one rule of one package, beside that package's crate.

 @param job - the package's job name

 @param file - the name the list is written in, which is what tells the two rules' lists apart

 @returns the path, relative to the repository's root and to the configuration file's own folder

 @example
 ```ts
 allowListOf({ job: 'a', file: FOLDER_RULE_LIST_FILE }); // package/a/core-rust/layout-allow-list/folder-rule.txt
 ```
 */
export function allowListOf({
  job,
  file,
}: {
  readonly job: string;
  readonly file: string;
},): string {
  return [
    PACKAGES_FOLDER,
    job,
    CORE_RUST_FOLDER,
    ALLOW_LIST_FOLDER,
    file,
  ].join(PATH_SEPARATOR,);
}

/**
 Whether one list stands as the regular file the linter reads.

 @param path - the file's path, under the repository's root

 @returns whether a regular file answers there, since the linter reads no folder, with the reason no answer came

 @example
 ```ts
 await listStands({ path: '/repo/package/a/core-rust/layout-allow-list/file-rule.txt' });
 ```
 */
export async function listStands({ path, }: {
  readonly path: string;
},): Promise<ListStanding> {
  try {
    return {
      stands: (await stat(path,)).isFile(),
      failure: '',
    };
  }
  catch (error) {
    return {
      stands: false,
      failure: caughtValueText(error,),
    };
  }
}

//endregion The paths of a lifted package's crate and its two lists

//region Everything one block says that the shape refuses

/**
 The one fault a rule of one package draws, when the block turns it on at no error severity.

 @param job - the package's job name

 @param block - the block's `"name"`

 @param code - the rule's diagnostic code

 @param rule - the rule as the block writes it

 @returns the fault, or nothing when the block turns the rule on at `"error"`

 @example
 ```ts
 const fault = severityFaultOf({ job: 'a', block: 'layout-a', code: FOLDER_RULE, rule });
 ```
 */
function severityFaultOf({
  job,
  block,
  code,
  rule,
}: {
  readonly job: string;
  readonly block: string;
  readonly code: string;
  readonly rule: LayoutRule;
},): readonly LayoutBlockFault[] {
  if (rule.severity === ERROR_SEVERITY) return [];
  /**
   The severity the block writes, as a reader of the fault sees it.
   */
  const written = rule.severity === NOTHING_WRITTEN ? 'no severity' : `"${rule.severity}"`;
  return [{
    block,
    message: `The block "${block}" turns ${code} on at ${written} for ${job}, and a layout block of a lifted package `
      + `turns it on at "${ERROR_SEVERITY}", so the rule is not enforced for that package's files.`,
  },];
}

/**
 Everything one rule of one package draws that the shape refuses.

 @param job - the package's job name

 @param block - the block's `"name"`

 @param code - the rule's diagnostic code

 @param file - the name the rule's list of this package is written in

 @param root - repository root the list is read from

 @param rule - the rule as the block writes it

 @returns one fault per thing the block says about the rule that the shape refuses

 @example
 ```ts
 const faults = await ruleFaultsOf({ job: 'a', block: 'layout-a', code: FILE_RULE, file: FILE_RULE_LIST_FILE, root, rule });
 ```
 */
async function ruleFaultsOf({
  job,
  block,
  code,
  file,
  root,
  rule,
}: {
  readonly job: string;
  readonly block: string;
  readonly code: string;
  readonly file: string;
  readonly root: string;
  readonly rule: LayoutRule;
},): Promise<readonly LayoutBlockFault[]> {
  /**
   Every fault this rule draws.
   */
  const faults: LayoutBlockFault[] = [...severityFaultOf({
    job,
    block,
    code,
    rule,
  },),];
  /**
   The allow list this rule of this package owes, relative to the repository's root.
   */
  const owed = allowListOf({
    job,
    file,
  },);
  if (rule.allow !== owed) {
    /**
     The list the block names, as a reader of the fault sees it.
     */
    const written = rule.allow === NOTHING_WRITTEN ? 'no allow list' : `"${rule.allow}"`;
    faults.push({
      block,
      message: `The block "${block}" names ${written} for ${code}, and the list beside ${job}'s crate stands at `
        + `${owed}.`,
    },);
  }
  /**
   What stands at the list this rule of this package owes.
   */
  const standing = await listStands({ path: join(
    root,
    owed,
  ), },);
  if (!standing.stands) {
    faults.push({
      block,
      message: `The block "${block}" names ${code}'s allow list of ${job} at ${owed}, and no file stands there, so the `
        + `linter refuses the list and names no file the block covers.${standing.failure === '' ? '' : ` ${standing.failure}`}`,
    },);
  }
  return faults;
}

/**
 The two rules a block of this shape turns on, each with the name the list of its own is written in.
 */
const RULES_OF_A_BLOCK: readonly (readonly [
  string,
  string
])[] = [
  [
    FOLDER_RULE,
    FOLDER_RULE_LIST_FILE,
  ],
  [
    FILE_RULE,
    FILE_RULE_LIST_FILE,
  ],
];

/**
 Everything one block says that the shape refuses, for the one package it covers.

 @param job - the package's job name

 @param block - the block's `"name"`

 @param files - the globs the block writes

 @param rules - the rules the block turns on

 @param root - repository root the two lists are read from

 @returns one fault per thing the block says that the shape refuses, the files first and then the folder rule's and the
 file rule's own

 @example
 ```ts
 const faults = await faultsOfBlock({ job: 'a', block: 'layout-a', files, rules, root: '/repo' });
 ```
 */
export async function faultsOfBlock({
  job,
  block,
  files,
  rules,
  root,
}: {
  readonly job: string;
  readonly block: string;
  readonly files: readonly string[];
  readonly rules: Readonly<Record<string, unknown>>;
  readonly root: string;
},): Promise<readonly LayoutBlockFault[]> {
  /**
   The one glob this block writes for the package's crate.
   */
  const crateGlob = crateGlobOf({ job, },);
  /**
   The fault the block's `"files"` draws, when it does not name that one glob.
   */
  const filesFault: readonly LayoutBlockFault[] = (files.length === 1) && (files[0] === crateGlob)
    ? []
    : [{
      block,
      message: `The block "${block}" does not name the one glob ${crateGlob} that covers ${job}'s crate: its "files" `
        + `names ${String(files.length,)} ${files.length === 1 ? 'glob' : 'globs'} `
        + `(${files.length === 0 ? 'none' : files.join(', ',)}), and a layout block of a lifted package writes that one.`,
    },];
  /**
   The two rules' own faults, the folder rule's first.
   */
  const ruleFaults = await Promise.all(RULES_OF_A_BLOCK.map(async function faultsOf([code, file,]) {
    return await ruleFaultsOf({
      job,
      block,
      code,
      file,
      root,
      rule: ruleOf({
        rules,
        code,
      },),
    },);
  },),);
  return [
    ...filesFault,
    ...ruleFaults.flat(),
  ];
}

//endregion Everything one block says that the shape refuses
