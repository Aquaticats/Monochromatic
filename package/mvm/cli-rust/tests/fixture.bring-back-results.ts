/**
 Stand-in driver for today's TypeScript result file bringing back.

 Reads one JSON input file named first and works inside the folder
 named second, then prints one JSON line: targets or the refusal, the
 failures, the lines the exit status spoke, and the exit status.

 This file is a stand-in: it drives today's real functions with a
 made-up file reader so the Rust tests compare both programs on the
 same input. `guestFiles` maps each resolved guest path (built exactly
 as today's code builds it) to the file's text, or to `{ error }`,
 whose text the reader throws as an `Error`.
 */
import { readFileSync, } from 'node:fs';

import {
  exitStatusWithWhatCameBack,
} from '../../cli/src/backend/run-commit/read-what-the-command-left.ts';
import {
  bringBackRunCommitResults,
  resultTargetsForOs,
} from '../../cli/src/backend/run-commit/run-commit-results.ts';

const [
  inputPath,
  workFolder,
] = process.argv.slice(2,);
const input = JSON.parse(
  readFileSync(inputPath ?? '', 'utf8',),
) as {
  commandExitCode: number;
  guestFiles: Record<string, string | { error: string }>;
  loop?: number;
  machineName: string;
  style: 'posix' | 'windows';
  targetsFromGuestPaths: string[];
};
process.chdir(workFolder ?? '.');
let targets: unknown;
let refusal: string | null = null;
try {
  targets = resultTargetsForOs({
    guestPaths: input.targetsFromGuestPaths,
    style: input.style,
  },);
}
catch (error: unknown) {
  refusal = (error as Error).message;
}
let failures: unknown = [];
if (targets !== undefined) {
  const pullFile = async ({ guestPath, }: { guestPath: string }) => {
    const entry = input.guestFiles[guestPath];
    if (entry === undefined)
      throw new Error(`stand-in has no guest file ${guestPath}`,);
    if (typeof entry === 'string')
      return Buffer.from(entry, 'utf8',);
    throw new Error(entry.error,);
  };
  // The speed test asks for the same bringing back `loop` times in one
  // Node start, so the start itself is not the work being timed.
  for (let turn = 0; turn < (input.loop ?? 1); turn += 1) {
    failures = await bringBackRunCommitResults({
      guestPathStyle: input.style,
      machineName: input.machineName,
      pullFile,
      targets: targets as never,
    },);
  }
}
const lines: string[] = [];
const exitCode = exitStatusWithWhatCameBack({
  commandExitCode: input.commandExitCode,
  failures: failures as never,
  rl: { error: (line: string,) => {
    lines.push(line,);
  }, },
},);
console.log(JSON.stringify({
  exitCode,
  failures,
  lines,
  refusal,
  targets,
},),);
