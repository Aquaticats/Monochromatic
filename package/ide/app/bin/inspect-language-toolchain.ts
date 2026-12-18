#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
// Real toolchain worktrees against the production setup: servers found through the tree's own `bin --json` lookup and
// started confined, a lookup that fails and falls back to PATH with the notice, a folder without the toolchain that keeps
// the PATH lookup and its message, a worktree whose toolchain is not installed, a hung lookup program that is stopped, and
// project trees compared before and after every run. Everything runs on disposable worktrees below the private agent
// scratch root. The tools are the ones this worktree's install task provisioned (read with the same lookup the IDE uses:
// `chromapm bin --json`); nothing is installed, trusted, or written into a project, and no server touches this repository.
import { assertLookupEvent } from './inspect-language-toolchain.lookup-event-guard.ts';
import { parseJsonAs } from './json-boundary.ts';
import { write } from './inspect-language-toolchain.fixture-writers.ts';
import { spawnProcess } from './async-child-process.ts';
import { createHash } from 'node:crypto';
import {
  chmod,
  cp,
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  readlink,
  realpath,
  symlink,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import {
  join,
  resolve
} from 'node:path';
import {
  results,
  binary,
  VALUE_64,
  BYTES_PER_KIBIBYTE,
  MILLISECONDS_PER_SECOND,
  names,
  VALUE_40,
  VALUE_300,
  base,
  withToolchain,
  broken,
  hung,
  uninstalled,
  outside
} from './inspect-language-toolchain.fixtures-and-toolchains.ts';
import { cases } from './inspect-language-toolchain.plans-and-cases.ts';
import {
  finishInspection,
  reportChecks
} from './inspect-language-toolchain.final-report.ts';
import {
  snapshot,
  environment,
  difference,
  type LookupEvent,
  noticeText,
  unchanged,
  leftovers,
  summary
} from './inspect-language-toolchain.snapshots-and-results.ts';

/**
 The result function.

 @param label - The label argument.

 @param steps - The step events.

 @param item - The current inspection case.

 @returns The result result.

 @internal
 */
function result({
  label,
  steps,
  item
}: {
  readonly label: string;
  readonly steps: readonly LookupEvent[];
  readonly item: (typeof cases)[number]
}): {
  readonly ready?: boolean;
  readonly matched?: boolean
} {
  return steps[item.plan
    .steps
    .findIndex(function findIndexStep(step) { return step.label === label; })]
    ?.result
    ?? {};
}






for (const item of cases) {
  /**
   The plan path value.
   */
  const planPath = join(
    results,
    `${item.name  }.plan.json`
  );
  (await writeFile(
    planPath,
    JSON.stringify(
      item.plan,
      null,
      2
    )
  ));
  /**
   The before value.
   */
  const before = await snapshot(item.root);
  /**
   The started value.
   */
  const started = Date.now();
  /**
   The run value.
   */
  const run = (await spawnProcess({
    program: binary,
    args: [planPath],
    options: {
      encoding: 'utf8',
      env: environment(item.path),
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  }));
  /**
   The seconds value.
   */
  const seconds = (Date.now() - started) / MILLISECONDS_PER_SECOND;
  /**
   The tree value.
   */
  const tree = difference({
    before,
    after: await snapshot(item.root)
  });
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
    .map(function mapLine(line): LookupEvent { return parseJsonAs({
      text: line,
      guard: assertLookupEvent
    }); });
  /**
   The steps value.
   */
  const steps = events.filter(function filterEvent(event) {
    return event.step !== undefined; 
  });
  /**
   The replies value.
   */
  const replies = events.flatMap(function flatMapEvent(event) {
    return (event.reply ? [event.reply] : []); 
  });
  /**
   The hover value.
   */
  const hover = replies.map(function mapReply(reply) {
    return reply.outcome
      .text
      ?? '';
  })
    .join('\n');
  /**
   The notice value.
   */
  const notice = noticeText(events);
  /**
   The stderr value.
   */
  const stderr = (run.stderr ?? '').replaceAll(
    // oxlint-disable-next-line eslint/no-control-regex -- ANSI colour escape sequences need the ESC control code.
    /\u001B\[[0-9;]*m/ug,
    ''
  );
  /**
   The elapsed value.
   */
  const elapsed = [...stderr.matchAll(/elapsed_ms=(?<elapsed>\d+)/ug)].map(function mapFound(found) {
    return Number(found.groups
      ?.elapsed
      ?? Number.NaN); 
  });
  /**
   The checks value.
   */
  const checks: [
    string,
    boolean
  ][] = [
    [
      'process exited cleanly',
      run.status === 0
    ],
    [
      'every step was recorded',
      steps.length
        === item.plan
          .steps
          .length
    ]
  ];
  if (item.name === 'toolchain-project-node-server') {
    checks.push(
      [
        'the toolchain provides tool directories for the project',
        stderr.includes('the toolchain provides tool directories for the project')
      ],
      [
        'the Node server became ready through the toolchain',
        result({
          label: 'ready',
          steps,
          item
        })
          .ready
          === true
      ],
      [
        'hover names the function',
        (result({
          label: 'hover',
          steps,
          item
        })
          .matched
          === true) && hover.includes('greet')
      ],
      [
        'the notice does not mention the toolchain',
        !/toolchain/ui.test(notice)
      ]
    );
  }
  if (item.name === 'toolchain-project-markdown-server') {
    checks.push(
      [
        'the Markdown server became ready through the toolchain',
        result({
          label: 'ready',
          steps,
          item
        })
          .ready
          === true
      ],
      [
        'hover on a wiki link shows the linked note',
        (result({
          label: 'hover',
          steps,
          item
        })
          .matched
          === true) && hover.includes('Other note')
      ]
    );
  }
  if (item.name === 'toolchain-project-binary-server') {
    checks.push(
      [
        'the binary server became ready through the toolchain',
        result({
          label: 'ready',
          steps,
          item
        })
          .ready
          === true
      ],
      [
        'taplo is not reported missing and the lookup has nothing to say',
        (!notice.includes('taplo is not available')) && (!notice.includes('toolchain lookup said'))
          && (!notice.includes('toolchain lookup reported'))
      ]
    );
  }
  if (item.name === 'broken-project') {
    checks.push(
      [
        'the notice quotes the lookup',
        notice.includes('the toolchain lookup said:')
      ],
      [
        'the notice names the lookup the user runs',
        notice.includes(names.command)
      ],
      [
        'the server falls back to PATH and its shim is not started',
        notice.includes('bash-language-server is not available: the program \'bash-language-server\' for bash-language-server was not found on PATH')
      ]
    );
  }
  if (item.name === 'uninstalled-project') {
    checks.push(
      [
        'the notice says the toolchain is not installed and names the install task',
        notice.includes(`mise run ${  names.install}`)
      ],
      [
        'the server falls back to PATH',
        notice.includes('bash-language-server is not available')
      ]
    );
  }
  if (item.name === 'folder-without-toolchain') {
    checks.push(
      [
        'the notice keeps the PATH message',
        notice.includes('lua-language-server is not available: the program \'lua-language-server\' for lua-language-server was not found on PATH.')
      ],
      [
        'the toolchain is not mentioned',
        !/toolchain/ui.test(notice)
      ],
      [
        'the lookup was not asked to provide anything',
        !stderr.includes('the toolchain provides tool directories')
      ]
    );
  }
  if (item.name === 'hung-lookup-program') {
    checks.push(
      [
        'the hung lookup program was stopped at the time limit',
        notice.includes('did not finish within 10 s and was stopped')
      ],
      [
        'the whole run stayed near the limit',
        seconds < VALUE_40
      ]
    );
  }
  checks.push([
    'the project tree is unchanged',
    unchanged(tree)
  ]);
  /**
   The left value.
   */
  const left = (await leftovers());
  checks.push([
    'no process is left in the fixtures',
    left.length === 0
  ]);
  summary.cases
    .push({
      name: item.name,
      seconds,
      lookupMilliseconds: elapsed,
      tree,
      leftovers: left,
      notice,
      hover: hover.slice(
        0,
        VALUE_300
      ),
      checks: checks.map(function mapName([name, passed]) { return ({
        name,
        passed
      }); })
    });
  reportChecks({
    name: item.name,
    checks
  });
}

await finishInspection();

/* oxlint-enable eslint/no-await-in-loop */
/* oxlint-enable no-restricted-syntax/no-regex */
