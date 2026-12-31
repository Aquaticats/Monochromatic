/**
 Help text of `terminal-recorder`.
 */

/**
 Lines `--help` prints, including the phrase the sample scenario waits for.
 */
export const HELP_LINES: readonly string[] = [
  'terminal-recorder',
  '',
  'Usage:',
  '  terminal-recorder record <scenario.ts> --cli <built-cli> --name <command> [--alias <command>...] --out <asset/readme/name.cast> [--image <image>] [--staging-root <folder>]',
  '  terminal-recorder remake <package-folder...> [--shell <name>] [--concurrency <count>]',
  '  terminal-recorder replay [package-folder...] [--concurrency <count>] [--report <file>] [--update-issue]',
  '  terminal-recorder compare <left.cast> <right.cast>',
  '  terminal-recorder scan <cast...>',
  '',
  'Record a terminal scenario into an asciinema .cast file inside a throwaway',
  'Podman container, scan it for private data, and compare replays with masks',
  'over clocks, durations, versions and process numbers.',
  '',
  'Record options:',
  '  --cli <built-cli>      built CLI entry staged as the recorded command',
  '  --name <command>       command name the scenario types in the shell',
  '  --alias <command>      another name staged for the same built CLI; repeatable',
  '  --out <path>           output path in a package asset/readme/ folder',
  '  --image <image>        recording image, default built from this checkout\'s inputs',
  '  --staging-root <dir>   parent folder for the temporary staging folder',
  '  --install-in-home      stage the built entry as an installed home package',
  '  --stage-package-source also stage the package src and declared workspace dependencies (needs --install-in-home)',
  '',
  '  --shell <name>         shell to record in, for a scenario recorded in every shell',
  '',
  'Remake rebuilds each package program and records its scenarios again, each in',
  'every shell it is recorded in, or only in the one --shell names.',
  '',
  'Replay rebuilds each package program, replays every scenario and reports',
  'changed or unreplayable recordings; no package folder means all packages.',
  '--concurrency <count> limits how many recordings replay at once; its default',
  'is the number of processors Node reports.',
  'With --update-issue it opens, updates or closes the weekly GitHub issue.',
  '',
  'Compare prints a match or the first differing line; exit 1 means changed.',
  'Scan prints findings without the matched value; exit 1 means private data.',
  '',
  'The final scenario step must be waitForExit, so writing stops before the',
  'program exits.',
];
