/**
 The proof each line a fan-out adds owes, and the reading that decides whether a line the list already holds still stands.

 The first line of a fan-out takes the old line's place, so its finding is answered where it stands: the link or the use it
 records is the one the move wrote. Each line beyond the first is a line the list gains, and the list takes no line for a use
 the tree did not hold: a fan-out whose pair stands only in a test file or under `#[cfg(test)]` proves nothing, and that line
 is dropped rather than written without a pair.
 */

import type {
  AddedAllowLine,
} from './native-source-folder-move-types.ts';


/**
 One fan-out's lines, with the file pair that proves each line beyond the first.

 The first line takes the old line's place, so its finding is answered where it stands: the link or the use it records is the
 one the move wrote. Each line beyond the first is a line the list gains, and the list takes no line for a use the tree did
 not hold: a fan-out whose pair stands only in a test file or under `#[cfg(test)]` proves nothing, and that line is dropped
 rather than written without a pair.

 @param lines - the lines the fan-out wrote

 @param proofs - the proof of each line, in the order the fan-out wrote them

 @returns the lines the list keeps, and each line beyond the first with its proof

 @example
 ```ts
 const proved = provedAllowLines({ lines, proofs });
 ```
 */
export function provedAllowLines({
  lines,
  proofs,
}: {
  readonly lines: readonly string[];
  readonly proofs: readonly {
    readonly usedBy: readonly string[];
    readonly stoodBefore: readonly string[]
  }[];
},): {
  readonly lines: readonly string[];
  readonly added: readonly AddedAllowLine[]
} {
  /**
   The line that takes the old line's place, and nothing when the fan-out wrote none.
   */
  const [first,] = lines;
  /**
   Each line beyond the first whose pair proves it, with that pair.
   */
  const proved: readonly {
    readonly line: string;
    readonly proof: {
      readonly usedBy: readonly string[];
      readonly stoodBefore: readonly string[]
    }
  }[] = lines.slice(1,)
    .flatMap(function one(
      line,
      position
    ): readonly {
      readonly line: string;
      readonly proof: {
        readonly usedBy: readonly string[];
        readonly stoodBefore: readonly string[]
      }
    }[] {
      /**
       The proof of this line, which the fan-out wrote beside it.
       */
      const proof = proofs[position + 1];
      if ((proof === undefined) || (proof.usedBy
        .length
        === 0)) return [];
      return [{
        line,
        proof,
      },];
    },);
  return {
    lines: first === undefined ? [] : [
      first,
      ...proved.map(function line(one): string {
        return one.line;
      },),
    ],
    added: proved.map(function added(one): AddedAllowLine {
      return {
        line: one.line,
        usedBy: one.proof
          .usedBy,
        stoodBefore: one.proof
          .stoodBefore,
      };
    },),
  };
}

/**
 Whether a line the move reads may stand as the text the move would write for it.

 A line whose text does not change records the use it recorded where it stood, so it stands without a pair to prove it:
 a move of the folder that holds the line's ends carries no file of them, and the line as it is says what it said. A line
 whose text changes is written only where a file pair of the tree proves the use the new line records.

 @param stood - the line as it stood

 @param next - the line the move would write

 @param proof - the file pair that proves the use the new line records

 @returns whether the move writes the line

 @example
 ```ts
 lineMayStand({ stood: 'missing-link a -> b', next: 'missing-link a -> b', proof: { usedBy: [], stoodBefore: [] } }); // true
 ```
 */
export function lineMayStand({
  stood,
  next,
  proof
}: {
  readonly stood: string;
  readonly next: string;
  readonly proof: { readonly usedBy: readonly string[]; };
},): boolean {
  return (next === stood) || (proof.usedBy
    .length
    > 0);
}

/**
 The words a line of the allow list the move cannot write is refused with.

 A line of the list records a use, a missing link or a name of a group, and the move rewrites it only where it can say
 what the line becomes. A line it cannot write stops the move before its first write, with the line's whole text and the
 folder its words name, and with the two ways a person writes it: by hand, for the folder the use lands in, or by moving
 the folder the line names as a folder of its own.

 @param line - the line as the list held it

 @param word - the folder the line's words name in a shape the move does not rewrite

 @returns the sentence the move stops with

 @example
 ```ts
 anAllowListLineTheMoveCannotWrite({ line: 'missing-link a -> b', word: 'b' }); // a refusal naming both
 ```
 */
export function anAllowListLineTheMoveCannotWrite({
  line,
  word
}: {
  readonly line: string;
  readonly word: string;
},): string {
  return `'layout-allow-list/folder-rule.txt' holds the line '${line}', which names '${word}' in a shape this tool does not rewrite: no file pair of the tree proves the use the line records, so write the line by hand for the folder its use lands in, or move the folder the line names as a folder of its own`;
}
