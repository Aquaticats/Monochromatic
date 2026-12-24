// TEMPORARY, removed after one run: what Clippy costs beside the closure rule check, and whether each risky crate lints
// on a GitHub runner.
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { lintCrates, summaryLinesOfLint, } from './ci-push-checks-rust-lint-job-run.ts';
import {
  CLOSURE_LIBRARY_PATH,
  isProgramFile,
  warmClosureDriver,
} from './lint-monochromatic-lint-warm.ts';
import { runProgram, runStep, say, } from './github-actions-step-support.ts';

await runStep(async function probe(): Promise<void> {
  const cwd = process.cwd();
  const toolchain = process.env.RUSTUP_TOOLCHAIN ?? '';
  const timed = (process.env.TIMED ?? '').split(' ').filter(Boolean);
  const lintOnly = (process.env.LINT_ONLY ?? '').split(' ').filter(Boolean);
  const shared = (process.env.SHARED ?? '').split(' ').filter(Boolean);
  const warm = await warmClosureDriver({ cwd, baseEnvironment: process.env, holdsProgram: isProgramFile, library: CLOSURE_LIBRARY_PATH, },);
  say(`probe: driver warm status ${String(warm.status,)}`,);
  const environment = { PATH: warm.environment.PATH ?? '', RUSTUP_TOOLCHAIN: warm.environment.RUSTUP_TOOLCHAIN ?? '', };
  const seconds = (from: number,) => String(Math.round((Date.now() - from) / 1000,),);
  const disk = async () => { await runProgram({ file: 'df', args: ['--human-readable', '--output=avail', '.',], cwd, },); };
  const report: string[] = [];
  for (const folder of timed) {
    await runProgram({ file: 'cargo', args: ['fetch', '--locked', '--manifest-path', `${folder}/Cargo.toml`,], cwd, },);
    let from = Date.now();
    const closure = await runProgram({ file: 'monochromatic-lint', args: [folder,], cwd, env: environment, captureStdout: true, captureStderr: true, },);
    report.push(`probe: ${folder} closure-check ${seconds(from,)}s status ${String(closure.status,)}`,);
    say(report.at(-1,) ?? '',);
    // What a Clippy in the dylint build folder costs after the closure check, which a Pants task cannot do.
    from = Date.now();
    const reuse = await runProgram({
      file: 'cargo',
      args: ['clippy', '--locked', '--all-targets', '--', '-D', 'warnings',],
      cwd: join(cwd, folder,),
      env: { ...environment, CARGO_TARGET_DIR: join(cwd, folder, 'target/dylint/target', `${toolchain}-x86_64-unknown-linux-gnu`,), },
    },);
    report.push(`probe: ${folder} dev-profile-clippy-in-dylint-folder ${seconds(from,)}s status ${String(reuse.status,)}`,);
    say(report.at(-1,) ?? '',);
    const outcomes = await lintCrates({ folders: [folder,], cwd, },);
    for (const line of summaryLinesOfLint({ outcomes, },)) say(line,);
    report.push(`probe: ${folder} pants-format-and-clippy ${String(Math.round((outcomes[0]?.milliseconds ?? 0) / 1000,),)}s ${outcomes[0]?.verdict ?? ''}`,);
    await runProgram({ file: 'du', args: ['--summarize', '--human-readable', `${folder}/target`,], cwd, },);
    await disk();
  }
  const others = await lintCrates({ folders: lintOnly, cwd, },);
  for (const line of summaryLinesOfLint({ outcomes: others, },)) say(line,);
  for (const outcome of others) report.push(`probe: ${outcome.folder} pants-format-and-clippy ${String(Math.round(outcome.milliseconds / 1000,),)}s ${outcome.verdict}`,);
  await disk();
  // The same crates once more with one target folder for all, which Cargo reads from its home config.
  await writeFile(join(process.env.CARGO_HOME ?? join(process.env.HOME ?? '', '.cargo',), 'config.toml',), `[build]\ntarget-dir = "${join(process.env.RUNNER_TEMP ?? cwd, 'shared-target',)}"\n`,);
  const sharedOutcomes = await lintCrates({ folders: shared, cwd, },);
  for (const outcome of sharedOutcomes) report.push(`probe: ${outcome.folder} shared-target-dir ${String(Math.round(outcome.milliseconds / 1000,),)}s ${outcome.verdict}`,);
  await runProgram({ file: 'du', args: ['--summarize', '--human-readable', join(process.env.RUNNER_TEMP ?? cwd, 'shared-target',),], cwd, },);
  await disk();
  for (const line of report) say(line,);
},);
