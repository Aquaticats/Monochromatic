// Entry point of the pacman hook and of a manual rebuild.
//
// The hook runs `/usr/bin/node /usr/lib/opensnitch-ebpf-module-rebuild/rebuild.mjs` with the matched target
// paths on standard input. A person runs the same file with `--release <kernel release>`.

import {
  readFile,
} from 'node:fs/promises';

import {
  rebuild,
} from '../rebuild.ts';

/**
 The flag that names the kernel release for a manual run.
 */
const RELEASE_FLAG = '--release';

/**
 The arguments after this file's path.
 */
const words = process.argv
  .slice(2,);
/**
 Where the release flag stands, when it was given.
 */
const flagIndex = words.indexOf(RELEASE_FLAG,);
/**
 The explicitly named release, when one was given on the command line.
 */
const namedRelease = flagIndex === (-1) ? '' : words[flagIndex + 1] ?? '';
/**
 Whether this run was started by hand, which changes a failure's exit status.
 */
const manual = namedRelease !== '';
/**
 The hook's target paths, read only when no release was named on the command line.
 */
const targets = manual ? '' : await readFile(
  '/dev/stdin',
  'utf8',
);
try {
  /**
   What this run did, whose exit status becomes the process's.
   */
  const outcome = await rebuild(manual
    ? {
      release: namedRelease,
      manual,
    }
    : {
      targets,
      manual,
    },);
  process.exitCode = outcome.exitCode;
}
catch (error) {
  process.stderr
    .write(`OpenSnitch kernel program was not rebuilt: ${String(error,)}\n`,);
  process.exitCode = manual ? 1 : 0;
}
