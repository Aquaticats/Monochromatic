/**
 Keeping Microsoft's Windows evaluation ISO on the Hyper-V host: download it
 once when absent, check it against the digest mvm records, and answer that it
 is already there when present and whole.

 @module
 */

import { runHostPowerShell, } from './operations.ts';
import { downloadWindowsIsoScript, } from './windows-base-scripts.ts';

/**
 Keeps the evaluation ISO on the host, downloaded once and checked.

 @param alias - SSH alias of the host

 @param isoPath - path the ISO is kept at on the host

 @param spec - registry entry of the Windows evaluation image, its URL and digest


 @example
 ```ts
 await keepWindowsEvaluationIso({
   alias: 'win-host',
   isoPath: 'C:\\ProgramData\\mvm\\base\\windows-server-2025-eval.iso',
   spec: { integrity: { hex: 'ab'.repeat(32), }, url: 'https://example.invalid/eval.iso', },
 });
 ```
 */
export async function keepWindowsEvaluationIso({
  alias,
  isoPath,
  spec,
}: {
  readonly alias: string;
  readonly isoPath: string;
  readonly spec: {
    readonly integrity: {
      readonly algorithm: string;
      readonly hex: string;
    };
    readonly url: string;
  };
},): Promise<void> {
  /**
   Digest the evaluation image's registry entry records.
   */
  const { integrity, } = spec;
  /**
   What keeping the ISO answered.
   */
  const answer = await runHostPowerShell({
    alias,
    deadlineMs: 3_600_000,
    script: downloadWindowsIsoScript({
      isoPath,
      sha256: integrity.hex,
      url: spec.url,
    },),
  },);
  /**
   Standard output and error the host printed.
   */
  const {
    stderr,
    stdout,
  } = answer;
  /**
   Trimmed standard error text.
   */
  const stderrText = stderr.trim();
  /**
   Trimmed standard output text.
   */
  const stdoutText = stdout.trim();
  /**
   Whether the ISO was there already or was downloaded now.
   */
  const present = stdout.includes('ISO_PRESENT',);
  /**
   Whether the ISO was downloaded now.
   */
  const downloaded = stdout.includes('ISO_DOWNLOADED',);
  if (answer.status !== 0)
    throw new Error(`keeping the evaluation ISO on host ${alias} failed: ${stderrText} ${stdoutText}`,);
  if ((!present) && (!downloaded))
    throw new Error(`keeping the evaluation ISO on host ${alias} failed: ${stderrText} ${stdoutText}`,);
}
