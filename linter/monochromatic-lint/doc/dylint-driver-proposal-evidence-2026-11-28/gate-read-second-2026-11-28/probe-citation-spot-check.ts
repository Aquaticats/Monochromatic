// Read-only: print the first line of each repository location the proposal cites, at commit 8638a53928.
// Run: node probe-citation-spot-check.ts [<repository root>]
// The root defaults to the current directory and must be a clone that holds that commit.
// This is the TypeScript the round of 2026-11-28 rewrote from `probe-citation-spot-check-script.sh`;
// both print the same bytes for the same repository, which is what `probe-citation-spot-check-output.txt`
// keeps.

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

/**
 Repository root the `git show` calls run in, taken from the first argument or the current directory.
 */
const root: string = process.argv[2] ?? process.cwd();

/**
 Commit whose lines the proposal cited.
 */
const commit: string = '8638a53928';

/**
 Package folder prefix every package-local citation starts with.
 */
const pkg: string = 'package/linter/monochromatic-lint';

/**
 Maximum characters printed from the cited line, as a terminal would have cut it.
 */
const PRINTED_LINE_CHARACTERS = 150;

/**
 The citations in the order the proposal names them, each as a repository path and a line number separated by a colon.
 */
const CITATIONS: readonly string[] = [
  `${pkg}/src/closure_packages.rs:90`,
  `${pkg}/src/closure_packages.rs:108`,
  `${pkg}/src/closure_step.rs:102`,
  `${pkg}/src/closure_findings.rs:178`,
  `${pkg}/src/run_command.rs:204`,
  `${pkg}/src/run_command.rs:180`,
  `${pkg}/src/run_modes_rule_table.rs:116`,
  `${pkg}/src/run_modes_rule_table.rs:122`,
  `${pkg}/src/closure_cargo.rs:385`,
  `${pkg}/src/closure_cargo.rs:400`,
  `${pkg}/src/closure_cargo.rs:320`,
  `${pkg}/src/closure_probe.rs:247`,
  `${pkg}/src/closure_driver_probe.rs:69`,
  `${pkg}/src/closure_driver_probe.rs:110`,
  `${pkg}/src/closure_driver_probe.rs:162`,
  `${pkg}/src/closure_driver_probe.rs:205`,
  `${pkg}/src/closure_driver_probe.rs:249`,
  `${pkg}/src/closure_driver_probe.rs:302`,
  `${pkg}/src/closure_binary_tests.rs:728`,
  `${pkg}/src/closure_binary_tests.rs:760`,
  `${pkg}/README.md:384`,
  `${pkg}/README.md:513`,
  `${pkg}/README.md:475`,
  `${pkg}/README.md:487`,
  `${pkg}/README.md:529`,
  `${pkg}/mise.toml:77`,
  'package/linter/monochromatic-lint-closure/mise.toml:53',
  'package/linter/monochromatic-lint-closure/.cargo/config.toml:1',
  'monochromatic-lint.config.jsonc:33',
  'package/mpm-shadow/cli/src/toolchain/scope.rs:42',
  'package/mpm-shadow/cli/README.md:797',
  'package/monorepo-task/core-exec/src/repo-tools-setup-archives.ts:45',
  'package/monorepo-task/core-exec/src/repo-tools-setup.ts:138',
  'doc/troubleshooting/ci-steps-do-not-see-the-toolchain-environment.md:25',
  'doc/planning/linter-selective-anonymous-functions.md:150',
  'doc/planning/linter-selective-anonymous-functions.md:277',
  'doc/planning/linter-selective-anonymous-functions.md:304',
];

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const runGitShow: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const gitShow: typeof execFile.__promisify__ = runGitShow(execFile,);

/**
 Reads one file's text at the cited commit, or an empty string when `git show` fails.

 @param path - repository path to read

 @returns the file's text, or an empty string when the commit does not hold it
 */
async function fileAtCommit({ path, }: { readonly path: string; },): Promise<string> {
  try {
    /**
     Completed `git show` run, holding the file text on standard output.
     */
    const shown = await gitShow(
      'git',
      [
        'show',
        `${commit}:${path}`,
      ],
      {
        cwd: root,
        encoding: 'utf8',
      },
    );
    return shown.stdout;
  }
  catch (error) {
    return '';
  }
}

for (const citation of CITATIONS) {
  /**
   Colon separating the cited path from its line number.
   */
  const separator: number = citation.lastIndexOf(':');
  /**
   Repository path the citation names.
   */
  const path: string = citation.slice(
    0,
    separator,
  );
  /**
   Text after the colon, holding the cited line number.
   */
  const lineText: string = citation.slice(separator + 1,);
  /**
   Line number the citation names, one-based.
   */
  const line: number = Math.trunc(Number(lineText,),);
  /**
   Full text of the cited file at the commit, empty when the file is absent there.
   */
  // oxlint-disable-next-line eslint/no-await-in-loop -- output lines follow the citation list's order
  const content: string = await fileAtCommit({ path, },);
  /**
   Lines of the cited file.
   */
  const lines: string[] = content.split('\n',);
  /**
   The cited line, cut where a terminal would have cut it.
   */
  const text: string = (lines[line - 1] ?? '').slice(
    0,
    PRINTED_LINE_CHARACTERS,
  );
  console.log(`${path}:${line} => ${text}`,);
}
