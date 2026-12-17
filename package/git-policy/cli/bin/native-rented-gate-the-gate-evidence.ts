/**
 The gate evidence lines and the variables a rented gate call reads.
 */

import { resolve, } from 'node:path';
import {
  RENTED_GATE_CHECKS_LOG,
  RENTED_GATE_LOG,
  RENTED_GATE_SAMPLES_FILE,
  RENTED_GATE_TIMELINE,
} from './native-rented-gate-script.ts';

/**
 The variable `mvm` reads a machine's size from, which this call sets for its own create and for nothing else.
 */
export const FLAVOR_VARIABLE = 'MVM_OVH_FLAVOR';

/**
 How many of a failed gate's own last lines a call prints.
 */
export const FAILED_GATE_TAIL_LINES = 40;

/**
 The worktree this script runs in, found from its own folder so a call never depends on the directory it was started in.
 */
export const WORKTREE_ROOT: string = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 One file of the run's evidence, as this call read it.

 @param path - the file's whole path inside the machine

 @param text - the file's whole text, as the read answered it
 */
type EvidenceText = {
  /**
   The file's whole path inside the machine.
   */
  readonly path: string;
  /**
   The file's whole text.
   */
  readonly text: string;
};

/**
 The sizes of the files one call leaves on the machine, which is what a reader checks a report against.

 @param checksText - the checks' own log, which every call's script writes

 @param gate - the three files a `gate` call's script writes, absent for a `checks` call that made no gate

 @returns one line per file a reader has, naming it and its own length in bytes

 @example
 ```ts
 const lines = evidenceLinesOf({ checksText, gate });
 ```
 */
export function evidenceLinesOf({
  checksText,
  gate,
}: {
  readonly checksText: string;
  readonly gate?: {
    readonly log: string;
    readonly samples: string;
    readonly timeline: string;
  };
},): readonly string[] {
  /**
   Each file of this run's evidence, in the order the reader names them: the gate's own first, which only a gate call
   has, then the checks' log, then the samples and the timeline.
   */
  const texts: readonly EvidenceText[] = [
    ...(gate === undefined
      ? []
      : [
        {
          path: RENTED_GATE_LOG,
          text: gate.log,
        },
      ]),
    {
      path: RENTED_GATE_CHECKS_LOG,
      text: checksText,
    },
    ...(gate === undefined
      ? []
      : [
        {
          path: RENTED_GATE_SAMPLES_FILE,
          text: gate.samples,
        },
        {
          path: RENTED_GATE_TIMELINE,
          text: gate.timeline,
        },
      ]),
  ];
  return texts.map(function size(file: EvidenceText,): string {
    /**
     The file's path, which the line names, and its text, whose length the line gives.
     */
    const filePath = file.path;
    /**
     The file's own text.
     */
    const { text, } = file;
    return `${filePath}=${String(text.length,)} bytes`;
  },);
}
