// Read-only: print the first line of each repository location the proposal cites, at commit 8638a53928.
// Run: node probe-citation-spot-check.ts [<repository root>]
// The root defaults to the current directory and must be a clone that holds that commit.
// This is the TypeScript the round of 2026-11-28 rewrote from `probe-citation-spot-check-script.sh`;
// both print the same bytes for the same repository, which is what `probe-citation-spot-check-output.txt`
// keeps.

import { spawnSync } from 'node:child_process';

const root: string = process.argv[2] ?? process.cwd();
const commit: string = '8638a53928';
const pkg: string = 'package/linter/monochromatic-lint';

/** What one citation names: a repository path and the line of it the proposal points at. */
type Citation = {
  path: string;
  line: number;
};

// The order the proposal names them in.
const CITATIONS: readonly Citation[] = [
  { path: pkg + '/src/closure_packages.rs', line: 90 },
  { path: pkg + '/src/closure_packages.rs', line: 108 },
  { path: pkg + '/src/closure_step.rs', line: 102 },
  { path: pkg + '/src/closure_findings.rs', line: 178 },
  { path: pkg + '/src/run_command.rs', line: 204 },
  { path: pkg + '/src/run_command.rs', line: 180 },
  { path: pkg + '/src/run_modes_rule_table.rs', line: 116 },
  { path: pkg + '/src/run_modes_rule_table.rs', line: 122 },
  { path: pkg + '/src/closure_cargo.rs', line: 385 },
  { path: pkg + '/src/closure_cargo.rs', line: 400 },
  { path: pkg + '/src/closure_cargo.rs', line: 320 },
  { path: pkg + '/src/closure_probe.rs', line: 247 },
  { path: pkg + '/src/closure_driver_probe.rs', line: 69 },
  { path: pkg + '/src/closure_driver_probe.rs', line: 110 },
  { path: pkg + '/src/closure_driver_probe.rs', line: 162 },
  { path: pkg + '/src/closure_driver_probe.rs', line: 205 },
  { path: pkg + '/src/closure_driver_probe.rs', line: 249 },
  { path: pkg + '/src/closure_driver_probe.rs', line: 302 },
  { path: pkg + '/src/closure_binary_tests.rs', line: 728 },
  { path: pkg + '/src/closure_binary_tests.rs', line: 760 },
  { path: pkg + '/README.md', line: 384 },
  { path: pkg + '/README.md', line: 513 },
  { path: pkg + '/README.md', line: 475 },
  { path: pkg + '/README.md', line: 487 },
  { path: pkg + '/README.md', line: 529 },
  { path: pkg + '/mise.toml', line: 77 },
  { path: 'package/linter/monochromatic-lint-closure/mise.toml', line: 53 },
  { path: 'package/linter/monochromatic-lint-closure/.cargo/config.toml', line: 1 },
  { path: 'monochromatic-lint.config.jsonc', line: 33 },
  { path: 'package/mpm-shadow/cli/src/toolchain/scope.rs', line: 42 },
  { path: 'package/mpm-shadow/cli/README.md', line: 797 },
  { path: 'package/monorepo-task/core-exec/src/repo-tools-setup-archives.ts', line: 45 },
  { path: 'package/monorepo-task/core-exec/src/repo-tools-setup.ts', line: 138 },
  { path: 'doc/troubleshooting/ci-steps-do-not-see-the-toolchain-environment.md', line: 25 },
  { path: 'doc/planning/linter-selective-anonymous-functions.md', line: 150 },
  { path: 'doc/planning/linter-selective-anonymous-functions.md', line: 277 },
  { path: 'doc/planning/linter-selective-anonymous-functions.md', line: 304 },
];

/** The file's text at the commit, or nothing when `git show` fails. */
function fileAtCommit(path: string): string {
  const shown = spawnSync('git', ['show', commit + ':' + path], {
    cwd: root,
    encoding: 'utf8',
    stdio: ['ignore', 'pipe', 'pipe'],
  });
  if (shown.error !== undefined) {
    throw shown.error;
  }
  return shown.status === 0 ? shown.stdout : '';
}

for (const citation of CITATIONS) {
  const lines: string[] = fileAtCommit(citation.path).split('\n');
  // What: the cited line, cut where a terminal would have cut it.
  // Why: the kept output shows one line of each location, and the same 150 characters of it.
  const text: string = (lines[citation.line - 1] ?? '').slice(0, 150);
  console.log(citation.path + ':' + citation.line + ' => ' + text);
}
