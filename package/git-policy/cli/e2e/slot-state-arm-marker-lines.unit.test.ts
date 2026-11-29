/**
 Guard: the slot-state driver's marker list is the arm's own list, read from the arm's source, so a line the arm stops
 printing and a marker nobody prints are both a failing control instead of a guest round.

 What:
  Hold `SLOT_STATE_ARM_MARKERS` (`slot-state-arm-marker-lines.ts`) to the `println!` literals of
  `src/native/binary/binary_zfs_slot_state_guest_tests.rs`, in both directions.
 Why:
  The arm is Rust and the driver is TypeScript, so the two share no constant, and they drifted once already: since
  `b5fda7dced` the arm prints `REMOVAL wrapper class=known-unmounted-clone force=one status=removed ...` where the driver
  still looked for the same line without `force=`, and the same commit added the unforced answer
  (`REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands`) that the driver named nowhere.
  The guest run of 2026-11-28 therefore ended 1 with a green arm (`e2e/README.md`, "The slot-state arm").

  A marker is a prefix of a printed line, because the driver greps each one with `--fixed-strings` over the arm log, and
  the arm writes its placeholders where a value goes. So a marker names a line when every literal of that line's format
  string is found in the marker, in order, from the line's first word; the placeholders stand for the text between them.
 */
import { readFileSync, } from 'node:fs';
import { resolve, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { SLOT_STATE_ARM_MARKERS, } from './slot-state-arm-marker-lines.ts';

/**
 The arm's own source, which prints the lines this driver's markers name.
 */
const ARM_SOURCE = readFileSync(
  resolve(
    import.meta.dirname,
    '../src/native/binary/binary_zfs_slot_state_guest_tests.rs',
  ),
  'utf8',
);

/**
 The driver's own source, which must name the list above rather than a second copy of it.
 */
const DRIVER_SOURCE = readFileSync(
  resolve(
    import.meta.dirname,
    'slot-state-and-move-refusal-guest.ts',
  ),
  'utf8',
);

/**
 The words the arm's marker lines begin with, one per family of line the driver expects.
 */
const MARKER_FAMILIES = [
  'SLOT-STATE ',
  'MOVE-REFUSAL ',
  'REMOVAL ',
  'PRUNE-POINTER ',
  'REPAIR ',
] as const;

/**
 The two lines the removal of the known unmounted clone prints, which the merge of `b5fda7dced` split in two: the list
 holds both or a run cannot tell a refusal from a removal.
 */
const THE_TWO_REMOVAL_LINES = [
  'REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands',
  'REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone',
] as const;

/**
 How a Rust format string stands for a printed line: its literals in order, each `{}` and `{name}` standing for a value.
 */
const PLACEHOLDER = /\{[^{}]*\}/g;

/**
 What:
  Every string literal of the arm's source that begins with one of the marker families.
 Why:
  The arm prints its lines with `println!` and this guard reads the format string as the line, so a line the arm stops
  printing leaves the list below with nothing to name.

 @param source - the arm's Rust source

 @returns the printed lines as format strings, in the order the source writes them

 @example
 ```ts
 const lines = printedLines(ARM_SOURCE);
 ```
 */
function printedLines(source: string,): readonly string[] {
  /**
   The string literals of the source, in the order they are written.
   */
  const literals = [...source.matchAll(/"((?:[^"\\\n]|\\.)*)"/g,),]
    .map(function bodyOf(match: RegExpMatchArray,): string {
      return match[1] ?? '';
    },);
  return literals
    .filter(function belongsToAMarkerFamily(literal: string,): boolean {
      return MARKER_FAMILIES
        .some(function familyIsNamed(family: string,): boolean {
          return literal
            .startsWith(family,);
        },);
    },);
}

/**
 What:
  The literals of one format string, in order, with the placeholders that stand between them dropped.
 Why:
  A marker is a prefix of what the format string prints, so the guard asks which of these literals the marker holds in
  order from the line's first word.

 @param line - one printed line as the arm writes it

 @returns the literals, the first of them the line's own opening words

 @example
 ```ts
 const parts = literalsOf('SLOT-STATE mounted class={} dataset={}');
 ```
 */
function literalsOf(line: string,): readonly string[] {
  /**
   Where the search for the next placeholder starts.
   */
  let from = 0;
  /**
   The literals read so far.
   */
  const literals: string[] = [];
  for (const match of line
    .matchAll(PLACEHOLDER,)) {
    literals
      .push(line
        .slice(
          from,
          match.index,
        ),);
    from = match.index + match[0].length;
  }
  literals
    .push(line
      .slice(from,),);
  return literals;
}

/**
 What:
  How many of a line's literals a marker holds, in order, from the line's first word, or `-1` when it holds none.
 Why:
  A marker may stop inside a placeholder, so it names a line when it holds that line's first literal and as many of the
  literals after it as it reaches; the ones it does not reach print after the marker and the grep never sees them.

 @param marker - one line the driver expects to find in the arm log
 @param literals - the printed line's literals, in order

 @returns the count of literals the marker holds, `-1` when it holds none

 @example
 ```ts
 const covered = literalsCovered('SLOT-STATE mounted class=mounted managed clone dataset=', ['SLOT-STATE mounted class=', ' dataset=', '']);
 ```
 */
function literalsCovered(
  { marker, literals }: { readonly marker: string; readonly literals: readonly string[]; },
): number {
  /**
   The line's own opening words, which the marker must hold for the line to be the one it names.
   */
  const first = literals[0] ?? '';
  if (!marker
    .startsWith(first,))
    return -1;
  /**
   Where in the marker the next literal is looked for.
   */
  let at = first.length;
  /**
   How many literals the marker holds.
   */
  let covered = 1;
  for (const literal of literals
    .slice(1,)) {
    /**
     Where this literal stands in the marker, or `-1` when the marker ends before it.
     */
    const found = marker
      .indexOf(
        literal,
        at,
      );
    if (found === (-1))
      return covered;
    at = found + literal.length;
    covered += 1;
  }
  return covered;
}

/**
 What:
  Whether a printed line's own opening literal names something past its family word.
 Why:
  A script that echoes a label it was handed (`echo "PROBE $3"`, `say $1=$2`) prints its family word alone, and such a
  line would name every marker of that family and prove nothing. This arm's lines all write their claim, so the guard
  reads a line as a marker only when its first literal reads past the family word.

 @param literals - the printed line's literals, in order

 @returns whether the line's first literal reads past its family word

 @example
 ```ts
 const namesItsOwnLine = namesPastTheFamily(['SLOT-STATE done', '']);
 ```
 */
function namesPastTheFamily(literals: readonly string[],): boolean {
  /**
   The line's first literal, which carries its family word and whatever it says after it.
   */
  const first = (literals[0] ?? '').trim();
  /**
   The family word the line opens with, which is what a bare echo of a label leaves behind.
   */
  const family = first
    .split(' ',)[0] ?? '';
  return first.length > family.length;
}

/**
 What:
  The lines of the arm's source one marker names.
 Why:
  The driver's expectation is a list of markers and the arm's source is a list of printed lines, so the guard reports
  the pairing rather than a yes or a no a reader cannot check.

 @param marker - one line the driver expects
 @param lines - the arm's printed lines

 @returns the printed lines the marker names

 @example
 ```ts
 const named = linesNamedBy({ marker: 'SLOT-STATE done', lines: printedLines(ARM_SOURCE) });
 ```
 */
function linesNamedBy(
  { marker, lines }: { readonly marker: string; readonly lines: readonly string[]; },
): readonly string[] {
  return lines
    .filter(function holdsTheMarker(line: string,): boolean {
      /**
       The line's literals, read once for both questions below.
       */
      const literals = literalsOf(
        line,
      );
      return namesPastTheFamily(
        literals,
      ) && (literalsCovered({
        marker,
        literals,
      },) >= 1);
    },);
}

await describe({
  name: 'the slot-state driver\'s marker list and the arm\'s printed lines',
  children: [
    it({
      name: 'every marker names a line the arm prints',
      fn: async () => {
        /**
         The arm's printed lines, read once for every marker below.
         */
        const lines = printedLines(ARM_SOURCE,);
        expect(lines.length,)
          .toBeGreaterThan(0,);
        /**
         The markers no line of the arm prints, which an empty list is what a passing run shows.
         */
        const unnamed = SLOT_STATE_ARM_MARKERS
          .filter(function namesNothing(marker: string,): boolean {
            return linesNamedBy({
              marker,
              lines,
            },)
              .length === 0;
          },);
        expect(unnamed,)
          .toEqual([],);
      },
    },),
    it({
      name: 'every line the arm prints is named by a marker',
      fn: async () => {
        /**
         The printed lines no marker names, which an empty list is what a passing run shows.
         */
        const unnamed = printedLines(ARM_SOURCE,)
          .filter(function namesNothing(line: string,): boolean {
            return SLOT_STATE_ARM_MARKERS
              .every(function missesTheLine(marker: string,): boolean {
                return linesNamedBy({
                  marker,
                  lines: [line,],
                },)
                  .length === 0;
              },);
          },);
        expect(unnamed,)
          .toEqual([],);
      },
    },),
    it({
      name: 'both answers of the unmounted clone\'s removal are named',
      fn: async () => {
        /**
         The two removal lines the list does not hold, which an empty list is what a passing run shows.
         */
        const unlisted = THE_TWO_REMOVAL_LINES
          .filter(function isNotListed(line: string,): boolean {
            return !(SLOT_STATE_ARM_MARKERS as readonly string[])
              .includes(line,);
          },);
        expect(unlisted,)
          .toEqual([],);
        /**
         The two removal lines the arm no longer prints, which an empty list is what a passing run shows.
         */
        const unprinted = THE_TWO_REMOVAL_LINES
          .filter(function isNotPrinted(line: string,): boolean {
            return linesNamedBy({
              marker: line,
              lines: printedLines(ARM_SOURCE,),
            },)
              .length === 0;
          },);
        expect(unprinted,)
          .toEqual([],);
      },
    },),
    it({
      name: 'the driver greps the list and holds no copy of its own',
      fn: async () => {
        expect(DRIVER_SOURCE,)
          .toContain('SLOT_STATE_ARM_MARKERS',);
        for (const marker of SLOT_STATE_ARM_MARKERS) {
          expect(
            DRIVER_SOURCE,
            `the driver writes ${marker} itself instead of reading the list`,
          )
            .not
            .toContain(`'${marker}'`,);
        }
      },
    },),
    //region A changed line or a changed marker is a failing control
    it({
      name: 'the marker the driver held before the merge names nothing',
      fn: async () => {
        /**
         The line the driver expected until 2026-11-29, which the arm no longer prints: it kept no `force=` where the
         arm names the force count.
         */
        const beforeTheMerge = 'REMOVAL wrapper class=known-unmounted-clone status=removed clone=gone records=gone';
        expect(SLOT_STATE_ARM_MARKERS,)
          .not
          .toContain(beforeTheMerge,);
        expect(linesNamedBy({
          marker: beforeTheMerge,
          lines: printedLines(ARM_SOURCE,),
        },),)
          .toHaveLength(0,);
      },
    },),
    it({
      name: 'a line taken out of the arm leaves its marker naming nothing',
      fn: async () => {
        /**
         The arm's source without the unforced removal's line, which is the change this list exists for.
         */
        const withoutTheRefusal = ARM_SOURCE
          .replace(
            'println!("REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands");',
            '',
          );
        expect(withoutTheRefusal,)
          .not
          .toBe(ARM_SOURCE,);
        expect(linesNamedBy({
          marker: 'REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands',
          lines: printedLines(withoutTheRefusal,),
        },),)
          .toHaveLength(0,);
      },
    },),
    it({
      name: 'a changed word in a line leaves its marker naming nothing',
      fn: async () => {
        /**
         The reason the guest run of 2026-11-28 failed, made on the source: the arm names the force count and the marker
         does not.
         */
        const withTheForce = ARM_SOURCE
          .replace(
            '"REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone"',
            '"REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=kept"',
          );
        expect(withTheForce,)
          .not
          .toBe(ARM_SOURCE,);
        expect(linesNamedBy({
          marker: 'REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone',
          lines: printedLines(withTheForce,),
        },),)
          .toHaveLength(0,);
      },
    },),
    //endregion A changed line or a changed marker is a failing control
  ],
},);
