// scripted audit for inspect-language-confinement.
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
import { join } from 'node:path';
import {
  mkdir,
  readFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { randomBytes } from 'node:crypto';
import {
  base,
  VALUE_8,
  scripted
} from './inspect-language-confinement.fixtures.ts';
import { write } from './inspect-language-confinement.fixture-files.ts';
import {
  scratchOf,
  stateOf,
  tomlTable
} from './inspect-language-confinement.observation-helpers.ts';
import { outside } from './inspect-language-confinement.environment.ts';
import type { Plan } from './inspect-language-confinement.plan-and-run.ts';

/**
 Assert a parsed event is ScriptedLine.

 @param value - The parsed JSON value.

 @returns Whether the value matches the shape.

 @internal
 */
function assertScriptedLine(value: unknown): value is ScriptedLine {
  return isJsonObject(value);
}
/**
 region the scripted server: sandbox audit through the real start path, then the fail-closed cases.
 */
export const scriptedProject: string = join(
  base,
  'scripted-project'
);
(await mkdir(scriptedProject));
(await write({
  path: join(
    scriptedProject,
    'file.scripted'
  ),
  text: 'alpha beta\n'
}));
(await write({
  path: join(
    scriptedProject,
    'victim.txt'
  ),
  text: 'original\n'
}));
/**
 The scripted marker value.
 */
export const scriptedMarker: string = randomBytes(VALUE_8)
  .toString('hex');
/**
 The scripted state value.
 */
export const scriptedState: string = stateOf({
  project: scriptedProject,
  server: 'scripted-ls'
});
/**
 Write attempts from inside: the project, private /tmp, private state, and an unrelated directory.
 */
export const auditTargets: [
  string,
  string,
  string,
  string
] = [
  join(
    scriptedProject,
    'victim.txt'
  ),
  '/tmp/audit-write',
  join(
    scriptedState,
    'cache',
    'audit-write'
  ),
  join(
    outside,
    'scripted-audit'
  )
];
/**
 The scriptedLanguagesWith function.

 @param targets - The targets argument.

 @returns The scriptedLanguagesWith result.
 */
function scriptedLanguagesWith(targets: readonly string[]): string {
  return [
    '[language-server.scripted-ls]',
    `command = ${  JSON.stringify(scripted)}`,
    'timeout = 5',
    `environment = ${  tomlTable({
    IDE_SCRIPTED_REPORT: '/tmp/scripted-report.jsonl',
    IDE_SCRIPTED_AUDIT: targets.join(':'),
    IDE_LANGUAGE_SESSION: scriptedMarker
  })}`,
    '',
    '[[language]]',
    'name = "scripted"',
    'scope = "source.scripted"',
    'file-types = ["scripted"]',
    'roots = []',
    'language-servers = ["scripted-ls"]',
    '',
  ].join('\n');
}
/**
 What the scripted server reports about itself, one JSON object per line of its report file.
 */
type ScriptedAudit = {
  readonly namespaces: Readonly<Record<string, string>>;
  readonly writes?: readonly {
    readonly path: string;
    readonly errno?: number;
    readonly ok?: boolean
  }[];
  readonly writableMounts?: readonly string[];
  readonly environment: readonly string[];
  readonly cwd?: string;
};
/**
 The ScriptedLine type.
 */
export type ScriptedLine = {
  readonly audit?: ScriptedAudit;
  readonly received?: string;
  readonly params?: {
    readonly rootPath?: string;
    readonly rootUri?: string
  }
};
/**
 The scriptedPlanFor function.

 @returns The scriptedPlanFor result.

 @internal
 */
export function scriptedPlanFor({
  project,
  targets = auditTargets
}: {
  readonly project: string;
  readonly targets?: readonly string[]
}): Plan { return {
  project,
  extra_languages: scriptedLanguagesWith(targets),
  steps: [
    {
      label: 'open',
      do: 'open',
      file: 'file.scripted'
    },
    {
      label: 'ready',
      do: 'ready',
      seconds: 20
    },
    {
      label: 'hover',
      do: 'request',
      kind: 'hover',
      at: 1,
      until: 'hover',
      seconds: 10
    },
    {
      label: 'close',
      do: 'close'
    },
  ]
}; }

/**
 Read the scripted report lines and scratch directory for one run.
 
 @param state - The scripted state root.
 
 @returns The scratch directory and parsed report lines.

 @internal
 */
export async function scriptedReport(state: string): Promise<{
  readonly scratch: string;
  readonly lines: ScriptedLine[];
}> {
  /**
   The scripted run's scratch directory.
   */
  const scratch = (await scratchOf(state));
  /**
   The parsed scripted report lines.
   */
  const lines: ScriptedLine[] = (await pathExists(join(
    scratch,
    'scripted-report.jsonl'
  )))
    ? (await readFile(
      join(
        scratch,
        'scripted-report.jsonl'
      ),
      'utf8'
    ))
      .split('\n')
      .filter(Boolean)
      .map(function mapLine(line): ScriptedLine { return parseJsonAs({
        text: line,
        guard: assertScriptedLine
      }); }) : [];
  return {
    scratch,
    lines
  };
}
