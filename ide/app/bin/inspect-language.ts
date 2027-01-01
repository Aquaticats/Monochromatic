#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Real-server checks of the headless Language module: all five feature paths, an external reload,
// and the stale-reply case, against disposable TypeScript and Rust projects on the host.
// Servers run with the production launch policy, confined by bubblewrap, so the project trees
// are compared before and after: only the file the plan itself rewrites may change.
// No server is ever pointed at this repository; it is read only to copy the TypeScript 7 packages.
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
import { caseChecks } from './inspect-language.case-checks.ts';
import {
  spawnProcess,
  execFileProcess
} from './async-child-process.ts';
import { createHash } from 'node:crypto';
import {
  cp,
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  readlink,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  join,
  resolve
} from 'node:path';
import { isProcessNumberName } from './process-number-name.ts';
import { typescriptInStore } from './typescript-in-store.ts';
import {
  results,
  binary,
  VALUE_64,
  BYTES_PER_KIBIBYTE
} from './inspect-language.disposable-fixtures.ts';
import { cases } from './inspect-language.plans-and-cases.ts';
import {
  leftovers,
  summary
} from './inspect-language.leftovers-and-summary.ts';
import {
  snapshot,
  env,
  type LanguageEvent,
  type StepResult,
  type LanguageReply,
  type LanguageTarget,
  type DiagnosticItem
} from './inspect-language.snapshots-and-events.ts';
import { eventQueries } from './inspect-language.event-queries.ts';
import {
  writePlan,
  writeReport
} from './inspect-language.results.ts';

/**
 Assert a parsed event is LanguageEvent.

 @param value - The parsed JSON value.

 @returns Whether the value matches the shape.

 @internal
 */
function assertLanguageEvent(value: unknown): value is LanguageEvent {
  return isJsonObject(value);
}



/**
 Whether any plan check failed.
 */
const failure = { happened: false };
for (const item of cases) {
  /**
   The path of the written plan.
   */
  const planPath = await writePlan({
    results,
    name: item.name,
    plan: item.plan
  });
/**
   node_modules is a read-only copy for the TypeScript server; its tree is compared too.
   */
  const before = await snapshot(item.plan
    .project);
  /**
   The run value.
   */
  const run = (await spawnProcess({
    program: binary,
    args: [planPath],
    options: {
      encoding: 'utf8',
      env,
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  }));
  /**
   The after value.
   */
  const after = await snapshot(item.plan
    .project);
  /**
   The tree value.
   */
  const tree = {
    added: Object.keys(after)
      .filter(function filterKey(key) { return !(key in before); }),
    removed: Object.keys(before)
      .filter(function filterKey(key) { return !(key in after); }),
    changed: Object.keys(after)
      .filter(function filterKey(key) { return (key in before) && (JSON.stringify(before[key]) !== JSON.stringify(after[key])); }),
  };
  (await writeFile(
    join(
      results,
      `${item.name  }.events.jsonl`
    ),
    run.stdout ?? ''
  ));
  (await writeFile(
    join(
      results,
      `${item.name  }.stderr.txt`
    ),
    run.stderr ?? ''
  ));
  if (run.error) throw run.error;
  /**
   The events value.
   */
  const events = (run.stdout ?? '').split('\n')
    .filter(Boolean)
    .map(function mapLine(line): LanguageEvent { return parseJsonAs({
      text: line,
      guard: assertLanguageEvent
    }); });
  /**
   The steps value.
   */
  const steps = events.filter(function filterEvent(event) {
    return event.step !== undefined; 
  });
  /**
   The event stream queries for this case.
   */
  const {
    result,
    lastOf,
    targets,
    hoverText
  } = eventQueries({
    plan: item.plan,
    events,
    steps
  });
  /**
   The checks value.
   */
  const checks: (
    readonly [
      string,
      boolean
    ]
  )[] = caseChecks({
    item,
    run,
    steps,
    queries: {
      result,
      lastOf,
      targets,
      hoverText
    }
  });
  /**
   The left value.
   */
  const left = (await leftovers());
  // The plan's reload steps rewrite the displayed file from the application side; nothing else may change.
  checks.push(
    [
      'no process is left in the fixture',
      left.length === 0
    ],
    [
      'the servers added and removed nothing in the project',
      (tree.added
        .length
        === 0) && (tree.removed
          .length
          === 0)
    ],
    [
      'only the reloaded file changed',
      tree.changed
        .every(function everyPath(path) { return path
          === item.plan
            .steps[0]
            ?.file; })
    ]
  );
/**
   Diagnostic items published with the compiler as their source (Rust: `cargo check` through rust-analyzer).
   Each record is a full snapshot, so the largest one counts, not the sum over records.
   */
  const compilerItems = events.flatMap(function flatMapEvent(event) {
    return (event.diagnostics ? [event.diagnostics] : []); 
  })
    .map(function mapDiagnostics(diagnostics) {
      return (diagnostics.items ?? []).filter(function filterDiagnostic(diagnostic) {
        return diagnostic.source === item.compilerSource; 
      }); 
    })
    .reduce<DiagnosticItem[]>(
    function largestCallback(
      largest,
      found
    ) { return (found.length > largest.length ? found : largest); },
    []
    );
  if ((item.compilerSource !== undefined) && (item.compilerSource !== '')) checks.push([
    `compiler diagnostics arrived from ${  item.compilerSource}`,
    compilerItems.length > 0
  ]);
  /**
   The record value.
   */
  const record = {
    compilerDiagnosticItems: compilerItems.length,
    compilerCodes: [...new Set(compilerItems.map(function mapDiagnostic(diagnostic) { return diagnostic.code; }))],
    name: item.name,
    exit: run.status,
    tree,
    staleCase: result('stale'),
    fence: events.find(function findEvent(event) { return Boolean(event.done); })
      ?.fence,
    leftovers: left,
    projectEntries: (await readdir(item.plan
      .project))
      .toSorted(),
    checks: checks.map(function mapName([name, passed]) { return ({
      name,
      passed
    }); }),
  };
  summary.cases
    .push(record);
  for (const [name, passed] of checks) {
    if (!passed) failure.happened = true;
    console.log(`${(passed ? 'PASS ' : 'FAIL ') + item.name
       }: ${
       name}`);
  }
}
(await writeReport({
  results,
  summary,
  failed: failure.happened
}));
/* oxlint-enable eslint/no-await-in-loop */
