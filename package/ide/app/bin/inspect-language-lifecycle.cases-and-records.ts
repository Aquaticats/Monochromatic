// cases and records for inspect-language-lifecycle.
import { join } from 'node:path';
import { writeFile } from 'node:fs/promises';
import {
  base,
  ts,
  offsetOf,
  tsMain,
  rust,
  rustMain,
  results
} from './inspect-language-lifecycle.disposable-projects.ts';
import { tomlTable } from './inspect-language-lifecycle.observation-helpers.ts';
/**
 The application's private state, which holds each server's cargo and cache redirects, goes below the fixture.
 RUST_LOG adds every helix-lsp record, protocol messages included, to the worker's debug records.
 */
export const environment: NodeJS.ProcessEnv = {
  ...process.env,
  XDG_CACHE_HOME: join(
    base,
    'app-cache'
  ),
  RUST_LOG: 'ide_app=debug,helix_lsp=debug'
};
delete environment.CARGO_TARGET_DIR;
delete environment.CARGO_BUILD_BUILD_DIR;
/**
 The LifecycleCase type.
 */
type LifecycleCase = {
  readonly name: string;
  readonly server: string;
  readonly project: string;
  readonly file: string;
  readonly at: number;
  readonly warm: number;
  readonly hover: string;
  readonly definition: (marker: string) => string;
};
/**
 The cases value.
 */
export const cases: LifecycleCase[] = [
  {
    name: 'typescript',
    server: 'typescript-native',
    project: ts,
    file: 'src/main.ts',
    at: offsetOf({
      text: tsMain,
      needle: 'greet("world")',
      within: 1
    }),
    warm: 60,
    hover: 'greet',
    definition: function definitionMarker(marker: string): string { return `[language-server.typescript-native]\ncommand = "node_modules/typescript/bin/tsc"\nenvironment = ${  tomlTable({ IDE_LANGUAGE_SESSION: marker })
       }\n`; }
  },
  {
    name: 'rust',
    server: 'rust-analyzer',
    project: rust,
    file: 'src/main.rs',
    at: offsetOf({
      text: rustMain,
      needle: 'area(2, 3)',
      within: 1
    }),
    warm: 120,
    hover: 'area',
    definition: function definitionMarker(marker: string): string { return `[language-server.rust-analyzer]\nenvironment = ${  tomlTable({ IDE_LANGUAGE_SESSION: marker })
       }\n`; }
  },
];
/**
 The summary value.
 */
export const summary: {
  readonly base: string;
  readonly cases: unknown[]
} = {
  base,
  cases: []
};
/**
 The failed value.
 */
export const failed = { happened: false };
/**
 The record function.

 @internal
 */
export async function record({
  name,
  checks,
  extra = {}
}: {
  readonly name: string;
  readonly checks: readonly (readonly [
    string,
    boolean
  ])[];
  readonly extra?: Record<string, unknown>
}): Promise< void > {
  summary.cases
    .push({
      name,
      checks: checks.map(function mapCheck([check, passed]) { return ({
        check,
        passed
      }); }),
      ...extra
    });
  for (const [check, passed] of checks) {
    if (!passed) failed.happened = true;
    console.log(`${(passed ? 'PASS ' : 'FAIL ') + name
       }: ${
       check}`);
  }
  (await writeFile(
    join(
      results,
      'results.json'
    ),
    JSON.stringify(
      summary,
      null,
      2
    )
  ));
}
