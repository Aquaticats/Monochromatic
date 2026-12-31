/**
 Turns one red quick check's output into canonical findings, or says its findings cannot be told apart safely.

 @module
 */

import { QUICK_CHECKS, } from './quick-checks-table.data.ts';

//region The shapes

/**
 The sign that a red check's findings cannot be compared safely between two worktrees.
 */
export const NOT_COMPARABLE: unique symbol = Symbol('the findings of this check cannot be told apart safely',);

/**
 One linter record as far as this comparison reads it.
 */
type LintFinding = {
  readonly code: string;
  readonly severity: string;
  readonly filename: string;
  readonly message: string;
};

//endregion The shapes

//region The check rows whose red output is comparable

/**
 The name of the table row at an index.

 @param index - the row's place in the table

 @returns the row's name

 @throws Error when the table no longer has a row there

 @example
 ```ts
 checkNameAt(0);
 ```
 */
function checkNameAt(index: number,): string {
  /**
   The row at that place.
   */
  const check = QUICK_CHECKS[index];
  if (check === undefined) throw new Error(`the quick-checks table has no row at ${String(index,)}`,);
  return check.name;
}

/**
 The table row index of the repository linter check.
 */
const LINT_CHECK_INDEX = 0;

/**
 The table row index of the package-test-kinds check.
 */
const PACKAGE_TEST_KINDS_CHECK_INDEX = 1;

/**
 The table row index of the plugin-bundle check.
 */
const PLUGIN_BUNDLES_CHECK_INDEX = 2;

/**
 The table row index of the sandbox manifest check.
 */
const SANDBOX_DEPS_CHECK_INDEX = 8;

/**
 The repository linter check, whose findings are its JSONL records.
 */
const LINT_CHECK_NAME = checkNameAt(LINT_CHECK_INDEX,);

/**
 The package-test-kinds check, whose findings are blocks naming a package.
 */
const PACKAGE_TEST_KINDS_CHECK_NAME = checkNameAt(PACKAGE_TEST_KINDS_CHECK_INDEX,);

/**
 The plugin-bundle check, whose findings are its `::error::` lines.
 */
const PLUGIN_BUNDLES_CHECK_NAME = checkNameAt(PLUGIN_BUNDLES_CHECK_INDEX,);

/**
 The sandbox manifest check, whose findings are the missing or differing manifest lines.
 */
const SANDBOX_DEPS_CHECK_NAME = checkNameAt(SANDBOX_DEPS_CHECK_INDEX,);

//endregion The check rows whose red output is comparable

//region Normalising and extracting one check's findings

/**
 Replaces the worktree's absolute path with nothing, so two checkouts' output compares equal.

 @param value - a line or field of a finding

 @param root - the worktree the finding was printed in

 @returns the text with the worktree prefix removed
 */
function relativeToWorktree({
  value,
  root,
}: {
  readonly value: string;
  readonly root: string;
},): string {
  /**
   The worktree root without a trailing separator.
   */
  const bare = root.endsWith('/',)
    ? root.slice(
      0,
      -1,
    )
    : root;
  if (bare === '') return value;
  /**
   The root with a trailing separator, which the replacement also removes.
   */
  const prefix = `${bare}/`;
  return value
    .split(prefix,)
    .join('',)
    .split(bare,)
    .join('<worktree>',);
}

/**
 Tells whether a parsed linter record carries the four fields every finding has.

 @param parsed - what one JSON line parsed as

 @returns whether it is a linter finding
 */
function isLintFinding(parsed: unknown,): parsed is LintFinding {
  if (((typeof parsed) !== 'object') || (parsed === null)) return false;
  /**
   The four keys every linter finding carries as strings.
   */
  const keys = [
    'code',
    'severity',
    'filename',
    'message',
  ];
  for (const key of keys) {
    /**
     What the parsed object holds under this key.
     */
    const field: unknown = Reflect.get(
      parsed,
      key,
    );
    if ((typeof field) !== 'string') return false;
  }
  return true;
}

/**
 Parses one JSON line, answering the not-comparable sign when it is not JSON.

 @param line - the line without the report's indentation

 @returns the parsed value, or {@link NOT_COMPARABLE} for a line that is not JSON
 */
function parsedJsonOf(line: string,): unknown {
  try {
    return JSON.parse(line,);
  }
  catch (error) {
    // A line that is not JSON is not a finding; unreadable linter output answers no findings below.
    void String(error,);
    return NOT_COMPARABLE;
  }
}

/**
 Extracts the linter's JSONL findings.

 @param text - the check's output

 @param root - the worktree it ran in

 @returns one canonical line per finding, or {@link NOT_COMPARABLE} when none could be read
 */
function lintFindingsOf({
  text,
  root,
}: {
  readonly text: string;
  readonly root: string;
},): readonly string[] | typeof NOT_COMPARABLE {
  /**
   The canonical findings read so far.
   */
  const findings: string[] = [];
  for (const raw of text.split('\n',)) {
    /**
     The line without the report's indentation.
     */
    const line = raw.trim();
    if ((!line.startsWith('{',)) || (!line.endsWith('}',))) continue;
    /**
     What the line parsed as.
     */
    const parsed = parsedJsonOf(line,);
    if ((parsed === NOT_COMPARABLE) || (!isLintFinding(parsed,))) continue;
    /**
     The optional fields a finding carries beside its four required ones.
     */
    const labels: unknown = Reflect.get(
      parsed,
      'labels',
    );
    /**
     The optional help text, when present.
     */
    const help: unknown = Reflect.get(
      parsed,
      'help',
    );
    /**
     The optional documentation URL, when present.
     */
    const url: unknown = Reflect.get(
      parsed,
      'url',
    );
    findings.push(JSON.stringify({
      code: parsed.code,
      severity: parsed.severity,
      filename: relativeToWorktree({
        value: parsed.filename,
        root,
      },),
      message: relativeToWorktree({
        value: parsed.message,
        root,
      },),
      labels: labels ?? [],
      ...((typeof help) === 'string'
        ? {
          help: relativeToWorktree({
            value: help,
            root,
          },),
        }
        : {}),
      ...((typeof url) === 'string'
        ? {
          url: relativeToWorktree({
            value: url,
            root,
          },),
        }
        : {}),
    },),);
  }
  return findings.length === 0 ? NOT_COMPARABLE : findings;
}

/**
 Tells whether a line is a count or success line package-test-kinds prints around its findings.

 @param line - one unindented output line

 @returns whether it is not a finding
 */
function isPackageTestKindsSummary(line: string,): boolean {
  if (line.startsWith('package test kinds: ',)) {
    return line.includes('finding(s) in ',)
      || line.includes('foreign file read(s)',)
      || line.startsWith('package test kinds: all ',)
      || line.startsWith('package test kinds: every file outside ',);
  }
  if (line.startsWith('test tasks: ',)) {
    return line.includes('finding(s) over ',) || line.startsWith('test tasks: of ',);
  }
  return line.startsWith('BUILD files: ',) || line.startsWith('quick check passed: ',);
}

/**
 Extracts the finding blocks package-test-kinds prints.

 @param text - the check's output

 @param root - the worktree it ran in

 @returns one canonical block per finding, or {@link NOT_COMPARABLE} when none could be read safely
 */
function packageTestKindsFindingsOf({
  text,
  root,
}: {
  readonly text: string;
  readonly root: string;
},): readonly string[] | typeof NOT_COMPARABLE {
  /**
   The output with worktree paths made relative.
   */
  const normalised = relativeToWorktree({
    value: text,
    root,
  },);
  if (normalised.includes('quick check failed: ',) || normalised.includes('::error::Pants cannot read',)) {
    return NOT_COMPARABLE;
  }
  /**
   Each finding's lines, a new group at every blank, summary or unindented line.
   */
  const groups: string[][] = [];
  for (const raw of normalised.split('\n',)) {
    /**
     The line without trailing spaces.
     */
    const line = raw.trimEnd();
    /**
     The finding group the previous line started, when there is one.
     */
    const group = groups.at(-1,);
    if (line === '') {
      groups.push([],);
      continue;
    }
    if ((!line.startsWith(' ',)) && isPackageTestKindsSummary(line,)) {
      groups.push([],);
      continue;
    }
    if ((!line.startsWith(' ',)) || (group === undefined)) {
      groups.push([line,],);
      continue;
    }
    group.push(line,);
  }
  /**
   The non-empty finding blocks.
   */
  const findings = groups
    .map(function joined(group: readonly string[],): string {
      return group.join('\n',)
        .trim();
    },)
    .filter(function hasText(block: string,): boolean {
      return block !== '';
    },);
  return findings.length === 0 ? NOT_COMPARABLE : findings;
}

/**
 Extracts the plugin-bundle check's `::error::` lines.

 @param text - the check's output

 @param root - the worktree it ran in

 @returns one canonical line per finding, or {@link NOT_COMPARABLE} when none could be read
 */
function pluginBundleFindingsOf({
  text,
  root,
}: {
  readonly text: string;
  readonly root: string;
},): readonly string[] | typeof NOT_COMPARABLE {
  /**
   The findings read so far.
   */
  const findings = text
    .split('\n',)
    .map(function withoutIndent(line: string,): string {
      return line.trim();
    },)
    .filter(function isErrorLine(line: string,): boolean {
      return line.startsWith('::error::',);
    },)
    .map(function normalised(line: string,): string {
      return relativeToWorktree({
        value: line,
        root,
      },);
    },);
  return findings.length === 0 ? NOT_COMPARABLE : findings;
}

/**
 Extracts the sandbox manifest check's missing and differing lines.

 @param text - the check's output

 @param root - the worktree it ran in

 @returns one canonical line per finding, or {@link NOT_COMPARABLE} when none could be read
 */
function sandboxDepsFindingsOf({
  text,
  root,
}: {
  readonly text: string;
  readonly root: string;
},): readonly string[] | typeof NOT_COMPARABLE {
  /**
   The findings read so far.
   */
  const findings = text
    .split('\n',)
    .map(function withoutIndent(line: string,): string {
      return line.trim();
    },)
    .filter(function isDifference(line: string,): boolean {
      return line.startsWith('missing: ',) || line.startsWith('differs: ',);
    },)
    .map(function normalised(line: string,): string {
      return relativeToWorktree({
        value: line,
        root,
      },);
    },);
  return findings.length === 0 ? NOT_COMPARABLE : findings;
}

/**
 Extracts one red check's findings in its check's own form.

 @param name - the check's name in the quick-checks table

 @param text - the check's output

 @param root - the worktree it ran in

 @returns one canonical finding per complaint, or {@link NOT_COMPARABLE} when this check cannot be compared safely

 @example
 ```ts
 findingsOfCheck({ name: lintName, text, root: '/r' });
 ```
 */
export function findingsOfCheck({
  name,
  text,
  root,
}: {
  readonly name: string;
  readonly text: string;
  readonly root: string;
},): readonly string[] | typeof NOT_COMPARABLE {
  if (name === LINT_CHECK_NAME) {
    return lintFindingsOf({
      text,
      root,
    },);
  }
  if (name === PACKAGE_TEST_KINDS_CHECK_NAME) {
    return packageTestKindsFindingsOf({
      text,
      root,
    },);
  }
  if (name === PLUGIN_BUNDLES_CHECK_NAME) {
    return pluginBundleFindingsOf({
      text,
      root,
    },);
  }
  if (name === SANDBOX_DEPS_CHECK_NAME) {
    return sandboxDepsFindingsOf({
      text,
      root,
    },);
  }
  return NOT_COMPARABLE;
}

//endregion Normalising and extracting one check's findings
