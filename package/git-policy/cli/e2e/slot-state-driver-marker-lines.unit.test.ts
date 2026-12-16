/**
 Guard: the slot-state driver's marker list is the arm's own list, read from both sources, so a line the arm stops
 printing and a marker nobody prints are both a failing control instead of a guest round.

 What:
  Hold `EXPECTED_MARKERS` of `slot-state-and-move-refusal-guest.ts`, as that file writes it, to the `println!` literals
  of `src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_slot_state_guest_tests.rs`, in both directions.
 Why:
  The arm is Rust of the guest's build and the driver is TypeScript, so the two share no constant, and they drifted once
  before this control existed: since `b5fda7dced` the arm prints
  `REMOVAL wrapper class=known-unmounted-clone force=one status=removed ...` where the driver still looked for the same
  line without `force=`, and the same commit added the unforced answer
  (`REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands`) that the driver named nowhere.
  The guest run of 2026-11-28 therefore ended 1 with a green arm (`e2e/README.md`, "The slot-state arm").

  A marker is a prefix of a printed line, because the driver greps each one with `--fixed-strings` over the arm log, and
  the arm writes a placeholder where a value goes. So a marker names a line when every literal of that line's format
  string is found in the marker, in order, from the line's first word; the placeholders stand for the text between them.
  A value the arm computes at run time is what this reading cannot check, and the guest run is what checks that.

  Neither file is imported here: the driver runs its step as it is imported, so a control cannot load it, and a second
  module holding the list would leave the driver's own file silent about the lines it greps.
 */
import { readFileSync, } from 'node:fs';
import { resolve, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 The driver whose marker list this control reads.
 */
const DRIVER_SOURCE = readFileSync(
  resolve(
    import.meta.dirname,
    'slot-state-and-move-refusal-guest.ts',
  ),
  'utf8',
);

/**
 The arm whose printed lines the list must name.
 */
const ARM_SOURCE = readFileSync(
  resolve(
    import.meta.dirname,
    '../src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_slot_state_guest_tests.rs',
  ),
  'utf8',
);

/**
 How the driver opens its list, which the guard finds by the declaration's own name.
 */
const LIST_OPENS = 'const EXPECTED_MARKERS = [';
/**
 How the driver closes its list.
 */
const LIST_CLOSES = '] as const;';
/**
 How one entry of the list begins, the driver's own indentation and quote.
 */
const ENTRY_OPENS = "  '";
/**
 How one entry of the list ends.
 */
const ENTRY_CLOSES = "',";
/**
 The quote that stands on each side of a Rust string literal.
 */
const LITERAL_QUOTE = '"';
/**
 The escape that stands before a character a Rust literal writes as part of its text.
 */
const LITERAL_ESCAPE = '\\';
/**
 How the arm opens a call that prints one line, which is the only printing the arm does.
 */
const PRINTLN_OPENS = 'println!(';
/**
 What every line of the arm that names no marker family must be: the arm's own guard, which says it runs only in the
 guest and hands the driver a `SKIP` line on a machine that is not the guest.
 */
const THE_ARMS_ONLY_LINE_OUTSIDE_THE_FAMILIES = 'SKIP worktree_clone_slot_state::guest:';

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
 The two lines the removal of the known unmounted clone prints, which `b5fda7dced` split in two: the list holds both,
 or a run cannot tell a refusal from a removal.
 */
const THE_TWO_REMOVAL_LINES = [
  'REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands',
  'REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone',
] as const;

/**
 What:
  The markers the driver's own source lists, one per line of the declaration.
 Why:
  The driver greps these and nothing else, so a guard that read a copy of them elsewhere would pass while the driver's
  own list went stale.

 @param source - the driver's TypeScript source

 @returns the markers in the order the driver lists them

 @throws Error when the declaration or one of its lines is not the shape this guard reads
 */
function driverMarkers(source: string,): readonly string[] {
  /**
   Where the declaration opens, or `-1` when the driver no longer declares it.
   */
  const opensAt = source
    .indexOf(LIST_OPENS,);
  /**
   Where the declaration closes after it opens.
   */
  const closesAt = opensAt === (-1) ? (-1) : source
    .indexOf(
    LIST_CLOSES,
    opensAt,
    );
  if ((opensAt === (-1)) || (closesAt === (-1)))
    throw new Error(`the slot-state driver no longer declares EXPECTED_MARKERS as ${LIST_OPENS}...${LIST_CLOSES}`);
  return source
    .slice(
    opensAt + LIST_OPENS.length,
    closesAt,
    )
    .split('\n',)
    .filter(function isNotEmpty(line: string,): boolean {
      return line
        .trim() !== '';
    },)
    .map(function markerOf(line: string,): string {
      if (!(line
        .startsWith(ENTRY_OPENS,) && line
          .endsWith(ENTRY_CLOSES,)))
        throw new Error(`the slot-state driver writes a marker this guard does not read: ${line}`);
      return line
        .slice(
        ENTRY_OPENS.length,
        line.length - ENTRY_CLOSES.length,
        );
    },);
}

/**
 What:
  Every string literal the arm's source hands a `println!`, read in one pass over the source.
 Why:
  The arm's marker line is the first argument of a `println!`, and this guard reads that literal rather than the source
  line, so nothing after the literal's closing quote stands in for the line's text. One pass keeps the reading linear in
  the source, and the escape that writes a quote inside a literal is stepped over rather than searched for.

 @param source - the arm's Rust source

 @returns the printed literals, in the order the source writes them

 @throws Error when a `println!` hands no literal, or a literal is never closed
 */
function printedLines(source: string,): readonly string[] {
  return (function theLinesEveryPrintlnWrites(): readonly string[] {
    /**
     The literals read so far.
     */
    const lines: string[] = [];
    /**
     Where the scan for the next `println!` stands.
     */
    let at = 0;
    while (at < source.length) {
      /**
       Where the next call's name opens, or `-1` when the arm prints nothing more.
       */
      const callAt = source
        .indexOf(
        PRINTLN_OPENS,
        at,
        );
      if (callAt === (-1))
        break;
      /**
       Where the literal this call prints opens, or `-1` when the call hands the macro no literal at all.
       */
      const quoteAt = source
        .indexOf(
        LITERAL_QUOTE,
        callAt,
        );
      if (quoteAt === (-1))
        throw new Error(`the slot-state arm hands a ${PRINTLN_OPENS} no literal this guard reads`);
      /**
       Where the scan of the literal stands.
       */
      let index = quoteAt + LITERAL_QUOTE.length;
      /**
       The literal's text read so far, escapes kept as the source writes them.
       */
      let text = '';
      /**
       Whether the character before the scan was the escape that takes the next one as text.
       */
      let escaped = false;
      while (index < source.length) {
        /**
         The character the scan stands on.
         */
        const character = source[index] ?? '';
        if ((!escaped) && (character === LITERAL_QUOTE))
          break;
        text += character;
        escaped = (!escaped) && (character === LITERAL_ESCAPE);
        index += 1;
      }
      if (index >= source.length)
        throw new Error('a string literal of the slot-state arm is never closed');
      lines
        .push(
        text,
        );
      at = index + LITERAL_QUOTE.length;
    }
    return lines;
  })();
}

/**
 What:
  The printed literals whose line names one of the marker families.
 @param lines - the arm's printed literals, in order
 @returns the ones a marker can name
 */
function markerLines(lines: readonly string[],): readonly string[] {
  return lines
    .filter(function belongsToAMarkerFamily(line: string,): boolean {
      return MARKER_FAMILIES
        .some(function familyIsNamed(family: string,): boolean {
          return line
            .startsWith(family,);
        },);
    },);
}

/**
 What:
  The printed literals whose line names no marker family, which are the arm's own guard lines and nothing else.
 @param lines - the arm's printed literals, in order
 @returns the ones no marker family names
 */
function linesOutsideTheFamilies(lines: readonly string[],): readonly string[] {
  return lines
    .filter(function namesNoFamily(line: string,): boolean {
      return !MARKER_FAMILIES
        .some(function familyIsNamed(family: string,): boolean {
          return line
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
 */
function literalsOf(line: string,): readonly string[] {
  /**
   The literals read so far.
   */
  const literals: string[] = [];
  /**
   Where the search for the next placeholder starts.
   */
  let from = 0;
  for (let opens = line
    .indexOf(
    '{',
    from,
    ); opens !== (-1); opens = line
      .indexOf(
      '{',
      from,
      )) {
    /**
     Where the placeholder this one opens closes, which a `{` inside it is not.
     */
    const closes = line
      .indexOf(
      '}',
      opens,
      );
    if (closes === (-1))
      break;
    literals
      .push(line
        .slice(
        from,
        opens,
        ),);
    from = closes + 1;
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
  A script that echoes a label it was handed prints its family word alone, and such a line would name every marker of
  that family and prove nothing. This arm's lines all write their claim, so the guard reads a line as a marker only when
  its first literal reads past the family word.

 @param literals - the printed line's literals, in order

 @returns whether the line's first literal reads past its family word
 */
function namesPastTheFamily(literals: readonly string[],): boolean {
  /**
   The line's first literal, trimmed, which carries its family word and whatever it says after it.
   */
  const first = (literals[0] ?? '').trim();
  /**
   The family word the line opens with, which a bare echo of a label leaves behind on its own.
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

/**
 What:
  Whether the control reports a marker as naming no line of the arm.
 @param marker - one line the driver expects
 @param lines - the arm's printed lines
 @returns whether no line the arm prints names the marker
 */
function namesNothing(
  { marker, lines }: { readonly marker: string; readonly lines: readonly string[]; },
): boolean {
  return linesNamedBy({
    marker,
    lines,
  },)
    .length === 0;
}

await describe({
  name: 'the slot-state driver\'s marker list and the arm\'s printed lines',
  children: [
    it({
      name: 'every marker names a line the arm prints',
      fn: async () => {
        /**
         The driver's own markers, read from the file that greps them.
         */
        const markers = driverMarkers(DRIVER_SOURCE,);
        /**
         The arm's marker lines, read once for every marker below.
         */
        const lines = markerLines(printedLines(ARM_SOURCE,),);
        /**
         The markers no line of the arm prints, which an empty list is what a passing run shows.
         */
        const unnamed = markers
          .filter(function missesEveryLine(marker: string,): boolean {
            return namesNothing({
              marker,
              lines,
            },);
          },);
        expect(unnamed,)
          .toEqual([],);
      },
    },),
    it({
      name: 'every line the arm prints is named by a marker',
      fn: async () => {
        /**
         The driver's own markers, which the arm's lines must all be named by.
         */
        const markers = driverMarkers(DRIVER_SOURCE,);
        /**
         The printed lines no marker names, which an empty list is what a passing run shows.
         */
        const unnamed = markerLines(printedLines(ARM_SOURCE,),)
          .filter(function isNamedByNone(line: string,): boolean {
            return markers
              .every(function missesTheLine(marker: string,): boolean {
                return namesNothing({
                  marker,
                  lines: [line,],
                },);
              },);
          },);
        expect(unnamed,)
          .toEqual([],);
      },
    },),
    it({
      name: 'a line of the arm outside every marker family is the arm\'s own guard',
      fn: async () => {
        /**
         The printed lines no marker family names, which must all be the one line that says the arm runs only in the
         guest: a family the list does not know prints no marker and fails here instead of passing unseen.
         */
        const outside = printedLines(ARM_SOURCE,)
          .filter(function namesNoFamily(line: string,): boolean {
            return !markerLines([line,],)
              .includes(line,);
          },);
        expect(outside.filter(function isNoGuard(line: string,): boolean {
          return !line
            .startsWith(THE_ARMS_ONLY_LINE_OUTSIDE_THE_FAMILIES,);
        },),)
          .toEqual([],);
        expect(linesOutsideTheFamilies(printedLines(ARM_SOURCE,),).length,)
          .toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'both answers of the unmounted clone\'s removal are named',
      fn: async () => {
        /**
         The driver's own markers, which both answers must stand in.
         */
        const markers = driverMarkers(DRIVER_SOURCE,);
        /**
         The two removal lines the list does not hold, which an empty list is what a passing run shows.
         */
        const unlisted = THE_TWO_REMOVAL_LINES
          .filter(function isNotListed(line: string,): boolean {
            return !markers
              .includes(line,);
          },);
        expect(unlisted,)
          .toEqual([],);
        /**
         The two removal lines the arm no longer prints, which an empty list is what a passing run shows.
         */
        const unprinted = THE_TWO_REMOVAL_LINES
          .filter(function isNotPrinted(line: string,): boolean {
            return namesNothing({
              marker: line,
              lines: markerLines(printedLines(ARM_SOURCE,),),
            },);
          },);
        expect(unprinted,)
          .toEqual([],);
      },
    },),
    //region What the guard refuses, and the drift it exists for
    it({
      name: 'a list the guard cannot read is refused, never guessed',
      fn: async () => {
        let caught: unknown;
        try {
          driverMarkers(DRIVER_SOURCE
            .replace(
            ENTRY_OPENS,
            '  EXPECTED_MARKER = "',
            ),);
        }
        catch (thrown) {
          caught = thrown;
        }
        expect(caught,)
          .toBeInstanceOf(Error,);
      },
    },),
    it({
      name: 'a print the guard cannot read is refused, never guessed',
      fn: async () => {
        /**
         The failures the reading must report instead of passing with nothing read.
         */
        const refused = [
          'fn f() { println!("REMOVAL wrapper',
          'fn f() { println!(GUEST_VARIABLE); }',
        ]
          .map(function readOrCatch(source: string,): unknown {
            try {
              printedLines(source,);
              return 'the guard read it';
            }
            catch (thrown) {
              return thrown;
            }
          },);
        expect(refused
          .filter(function isNoError(value: unknown,): boolean {
            return !(Error.isError(value,));
          },),)
          .toEqual([],);
      },
    },),
    it({
      name: 'the marker the driver held before the merge names nothing',
      fn: async () => {
        /**
         The line the driver expected until 2026-11-29, which the arm no longer prints: it kept no `force=` where the
         arm names the force count.
         */
        const beforeTheMerge = 'REMOVAL wrapper class=known-unmounted-clone status=removed clone=gone records=gone';
        expect(driverMarkers(DRIVER_SOURCE,),)
          .not
          .toContain(beforeTheMerge,);
        expect(namesNothing({
          marker: beforeTheMerge,
          lines: markerLines(printedLines(ARM_SOURCE,),),
        },),)
          .toBe(true,);
      },
    },),
    it({
      name: 'a line taken out of the arm leaves its marker naming nothing',
      fn: async () => {
        /**
         The arm's source without the unforced removal's line, which is the answer this list exists for.
         */
        const withoutTheRefusal = ARM_SOURCE
          .replace(
          'println!("REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands");',
          '',
          );
        expect(withoutTheRefusal,)
          .not
          .toBe(ARM_SOURCE,);
        expect(namesNothing({
          marker: 'REMOVAL wrapper class=known-unmounted-clone force=none status=refused clone=stands',
          lines: markerLines(printedLines(withoutTheRefusal,),),
        },),)
          .toBe(true,);
      },
    },),
    it({
      name: 'a changed word in a line leaves its marker naming nothing',
      fn: async () => {
        /**
         The drift the guest run of 2026-11-28 met, made on the source: the arm changes a word its marker repeats.
         */
        const withAnotherWord = ARM_SOURCE
          .replace(
          '"REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone"',
          '"REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=kept"',
          );
        expect(withAnotherWord,)
          .not
          .toBe(ARM_SOURCE,);
        expect(namesNothing({
          marker: 'REMOVAL wrapper class=known-unmounted-clone force=one status=removed clone=gone records=gone',
          lines: markerLines(printedLines(withAnotherWord,),),
        },),)
          .toBe(true,);
      },
    },),
    //endregion What the guard refuses, and the drift it exists for
  ],
},);
