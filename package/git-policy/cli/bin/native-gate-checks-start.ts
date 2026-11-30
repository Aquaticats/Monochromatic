/**
 Starts the TypeScript checks beside one gate, on the worktree the gate was just moved to, as their own capped unit.

 This is the second thing `native:gate:main-tip` does, and it is the owner's answer of 2026-11-30: "the command that
 starts each batch gate (`native:gate:main-tip`) also starts the three checks on the worktree it just moved to `main`'s
 newest commit, in capped scopes of their own beside the gate"
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "Where the
 wrapper package's TypeScript checks start"). Nothing waits for them: the unit is queued the way the gate's is, and
 `native:gate:verdict` reads what they left (`bin/native-gate-check-lines.ts`).

 The unit holds the checks' runner and the clients it starts, and the checks themselves run in a capped scope each inside
 `native:ts-checks` (`bin/native-capped-scope-command.ts`), so the caps here bound the clients and never the work. The
 figures beside each value are that unit's own control group, measured on this host on 2026-11-30.
 */
import { mkdir, } from 'node:fs/promises';
import {
  dirname,
  resolve,
} from 'node:path';

import {
  systemdRunProgram,
  taskRunnerProgram,
} from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/constants.ts';

import {
  type ScopeCaps,
  checkedScopeCaps,
} from './native-capped-scope-command.ts';
import {
  answersDirectoryOf,
  checksLogPathOf,
  checksUnitNameOf,
  namedChecks,
  recordedCheckTasks,
  writeAnswersStarted,
} from './native-check-answers.ts';
import { runGateCommandOrThrow, } from './native-gate-run.ts';

/**
 The task whose run is a gate's checks, which `native:ts-checks` runs each check of in a capped scope of its own.
 */
export const checksTask = '//package/git-policy/cli:native:ts-checks';

/**
 Milliseconds a start of the checks may take before it is stopped.

 `systemd-run` queues the unit and answers, which took well under a second on every recorded start of a gate; the bound is
 the gate's own, so a `systemd-run` that never answers ends as a refusal instead of holding the launcher.
 */
export const checksStartDeadlineMilliseconds = 120_000;

/**
 The caps the checks' own unit carries, which bound the clients and never the checks.

 Measured on 2026-11-30 on this host, one scope per run of `native:ts-checks` over the package's three checks with a
 memory bound of 16G and a task bound of 8192 that neither arm met, reading that scope's `memory.peak`, `pids.peak` and
 `cpu.stat` while it ran, in the two arms the checks' own CPU cap was measured in: the 800% arm peaked at 330.9 MiB and
 46 tasks and used 10.64 s of CPU in 126.9 s, and the 200% arm at 293.0 MiB and 42 tasks and 10.92 s of CPU in 130.5 s,
 while the checks themselves ran in scopes of their own in `app.slice`, outside this unit.

 `MemoryMax` 1G is 1,024 MiB, 3.1 times the highest peak read (330.9 MiB) and 693 MiB above it, and it holds the runner's
 own node process and three `systemd-run` clients; a future change that moved the checks into this unit would need the
 three scopes' peak (about 4G) here instead.

 `TasksMax` 256 is 5.6 times the highest task peak read (46) and 210 above it.

 `CPUQuota` 200% is 24 times the CPU the run used of its wall time (8.4% in both arms): the work is in the scopes, and
 what this unit runs is the clients that start them.

 `IOWeight` 1 is the lowest disk weight every other capped unit of the repository uses (`AGENTS.md`, rule `RXS`).
 */
export const defaultChecksUnitCaps: ScopeCaps = {
  unitCpuQuota: '200%',
  unitMemoryMax: '1G',
  unitTasksMax: 256,
  unitIoWeight: 1,
};

/**
 What starting one gate's checks answers with.
 */
export type StartedChecks = {
  /**
   The unit the checks run as, without its `.service` suffix.
   */
  readonly unit: string;
  /**
   Absolute path of the checks' log file.
   */
  readonly log: string;
  /**
   Absolute path of the folder the checks leave their answers in.
   */
  readonly answersDirectory: string;
};

/**
 The arguments after the `systemd-run` program name, which start one gate's checks as their own transient unit.

 `--expand-environment=no` keeps the manager from reading a `${NAME}`, a whole `$NAME` or a `$$` in the worktree path,
 the answers' folder or the body it runs
 (`doc/troubleshooting/systemd-run-expands-dollar-brace-in-the-command-it-is-given.md`). The log is truncated at the start
 so a name reused in the same second never appends to an older run, and the unit's standard error stays with the caller,
 which is where `systemd-run` itself reports a refused start.

 @param unit - the unit's name

 @param worktree - absolute path of the worktree the checks run in

 @param log - absolute path of the checks' log file

 @param answersDirectory - absolute path of the folder the checks leave their answers in

 @param caps - the unit's caps

 @returns the complete argument array

 @example
 ```ts
 checksUnitArguments({ unit, worktree, log, answersDirectory, caps: defaultChecksUnitCaps });
 ```
 */
export function checksUnitArguments({
  unit,
  worktree,
  log,
  answersDirectory,
  caps,
}: {
  readonly unit: string;
  readonly worktree: string;
  readonly log: string;
  readonly answersDirectory: string;
  readonly caps: ScopeCaps;
}): readonly string[] {
  return [
    '--user',
    `--unit=${unit}`,
    '--collect',
    '--expand-environment=no',
    `--working-directory=${worktree}`,
    `--property=CPUQuota=${caps.unitCpuQuota}`,
    `--property=MemoryMax=${caps.unitMemoryMax}`,
    `--property=TasksMax=${String(caps.unitTasksMax)}`,
    `--property=IOWeight=${String(caps.unitIoWeight)}`,
    `--property=StandardOutput=truncate:${log}`,
    '--property=StandardError=inherit',
    '--',
    taskRunnerProgram,
    'run',
    checksTask,
    '--',
    '--worktree',
    worktree,
    '--results-directory',
    answersDirectory,
  ];
}

/**
 Starts one gate's checks beside it and answers where the unit, its log and its answers' folder are.

 The start record is written before the unit starts, so an answer never lies in a folder no record ties to a gate, and a
 refused start leaves a record that says the checks were started and an end record that never comes: the gate's verdict
 then says the run ended without answering for each check, which is what happened.

 @param gateUnit - the gate unit's name, without its `.service` suffix

 @param gateLog - absolute path of the gate's log file, which the answers' folder and the checks' log are named after

 @param commit - the commit the gate worktree was moved to

 @param worktreePath - absolute path of the worktree the gate runs in

 @param caps - the caps of the checks' unit, which default to {@link defaultChecksUnitCaps}

 @param print - prints one line of the start's own output

 @returns the unit's name, its log path and the folder its answers lie in

 @throws NativeGateError when the records cannot be written, or the unit cannot be started

 @example
 ```ts
 await startChecksBesideGate({ gateUnit: 'gpc-gate-a-20261130T101500-0500', gateLog: '/l/gpc-gate-a-20261130T101500-0500.log', commit: '47eb745abb', worktreePath: '/w', print: console.log });
 ```
 */
export async function startChecksBesideGate({
  gateUnit,
  gateLog,
  commit,
  worktreePath,
  caps = defaultChecksUnitCaps,
  print,
}: {
  readonly gateUnit: string;
  readonly gateLog: string;
  readonly commit: string;
  readonly worktreePath: string;
  readonly caps?: ScopeCaps;
  readonly print: (line: string) => void;
}): Promise<StartedChecks> {
  /**
   The caps, checked against what systemd reads before anything is written or started.
   */
  const checked = checkedScopeCaps({ caps, });
  /**
   The unit the checks run as, which is the gate's own name and the suffix its answers' folder carries.
   */
  const unit = checksUnitNameOf({ gateUnit, });
  /**
   The checks' log, beside the gate's own.
   */
  const log = checksLogPathOf({ logPath: gateLog, });
  /**
   The folder the checks leave their answers in, derived from the gate's log so the folder names this gate.
   */
  const answersDirectory = answersDirectoryOf({ logPath: gateLog, });
  await writeAnswersStarted({
    directory: answersDirectory,
    gate: gateUnit,
    unit,
    commit,
    worktree: resolve(worktreePath),
    checks: namedChecks({ tasks: recordedCheckTasks, }),
  });
  // The log folder is made here, because systemd creates the log file at the path it is given but never the folder.
  await mkdir(
    dirname(resolve(log)),
    { recursive: true, },
  );
  /**
   What `systemd-run` printed while it queued the unit.
   */
  const started = await runGateCommandOrThrow({
    program: systemdRunProgram,
    args: checksUnitArguments({
      unit,
      worktree: resolve(worktreePath),
      log: resolve(log),
      answersDirectory: resolve(answersDirectory),
      caps: checked,
    }),
    deadlineMilliseconds: checksStartDeadlineMilliseconds,
  });
  for (const line of started.stdout
    .split('\n'))
    if (line.trim() !== '')
      print(line);
  for (const line of started.stderr
    .split('\n'))
    if (line.trim() !== '')
      print(line);
  print(`${unit}.service=${log}`);
  return {
    unit,
    log,
    answersDirectory,
  };
}
