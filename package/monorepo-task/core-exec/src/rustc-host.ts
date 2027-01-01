/**
 Reads the `host:` field from `rustc -Vv` output.

 Imports only `shell-word-splitting.ts`, whose sources import no `node:` or workspace modules, so a step program can
 import it on the runner's own Node before any workspace dependency is installed.

 @module
 */

import { splitWhitespace, } from './shell-word-splitting.ts';

/**
 Reads the `host:` field from `rustc -Vv` output the way
 `awk '/^host: / { print $2 }'` does: one value per matching line, joined by newlines.

 @param verbose - Whole standard output of `rustc -Vv`

 @returns The host field, empty when no line starts with `host: `

 @example
 ```ts
 const host = rustcHost('rustc 1.0\nhost: x86_64-unknown-linux-gnu\n',); // 'x86_64-unknown-linux-gnu'
 ```
 */
export function rustcHost(verbose: string,): string {
  return verbose.split('\n',)
    .filter(function isHostLine(line: string,): boolean {
      return line.startsWith('host: ',);
    },)
    .map(function secondField(line: string,): string {
      return splitWhitespace(line,)[1] ?? '';
    },)
    .join('\n',);
}
