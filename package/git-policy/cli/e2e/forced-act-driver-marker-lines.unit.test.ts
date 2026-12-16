/**
 Guard: the forced-act driver's marker list names every phase the arm prints, read from both sources, so a phase the
 arm adds and a marker nobody prints are both a failing control instead of a guest round.

 What:
  Hold `EXPECTED_MARKERS` of `forced-act-guest.ts`, as that file writes it, to the phase names the arm's own
  `phase_line` calls write, in both directions.
 Why:
  The arm is Rust of the guest's build and the driver is TypeScript, so the two share no constant, and they drifted
  before this control existed: the arm grew the stop's fallback for a unit the manager did not end, a task of another
  account and a task of a system unit, and the driver still named the ten markers it held before them (issue 6731).
  A run whose log missed one of those three phases would then pass as a whole arm, because the driver greps its own
  list and nothing else.

  A marker is text a printed line begins with, because the driver greps each one with `--fixed-strings` over the arm
  log, so a marker may be shorter than a phase name where one phase prints one of two words: the arm writes
  `taskless-namespace` or `taskless-namespace-unlistable`, and the driver's one marker is the prefix both hold.

  The lines of the arm's log are the ones the arm's own test prints, each a `phase_line` of a phase the test ran, so
  this guard reads the phase names of every `phase_line` call of the arm's own sources. It reads them from the files
  whose name begins with the arm's, the release step's own file aside, because that step's phases have a list of their
  own and their name is computed rather than written. A phase moved into a file this reading does not name turns the
  guard blind, which is why every file it reads must name a phase: a reading that reached nothing is refused and never
  passed over.

  The box the arm's files stand in is found through the module `the_forced_act_guest_arms`, by that module's own name, so
  the crate's source split moves them without turning this guard blind.
 */
import { readFileSync, } from 'node:fs';
import {
  basename,
  dirname,
  resolve,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { sourceTreeFiles, } from '../bin/source-tree-files.ts';
import { rustSourceFileOfModule, } from '../bin/rust-source-file-of-module.ts';

/**
 The driver whose marker list this control reads.
 */
const DRIVER_SOURCE = readFileSync(
  resolve(
    import.meta.dirname,
    'forced-act-guest.ts',
  ),
  'utf8',
);

/**
 This package's folder, found from this file so the crate is read wherever this file is started.
 */
const THE_CRATE_FOLDER = resolve(
  import.meta.dirname,
  '..',
);

/**
 What:
  The arm's own test file, found through the module `the_forced_act_guest_arms` its `#[path]` attribute declares.
 Why:
  A test that named the box this file stands in went red on the tree the crate's source split makes, while the crate
  builds; the module keeps its name wherever the split puts it (`bin/rust-source-file-of-module.ts`).
 */
const THE_ARMS_TEST_FILE = (await rustSourceFileOfModule({
  crateDirectory: THE_CRATE_FOLDER,
  module: 'the_forced_act_guest_arms',
},)).file;

/**
 The box the arm's own sources stand in, which the module's file names, and which every file beside it shares.
 */
const THE_ARMS_FOLDER = dirname(THE_ARMS_TEST_FILE,);

/**
 What every file of the arm's own phases is named by, which the release step's file is named by as well.
 */
const THE_ARMS_FILES_OPEN = 'the_forced_act_guest_arms';
/**
 The release step's own file, whose phases have a list of their own and a computed name this reading cannot follow.
 */
const THE_RELEASE_STEPS_FILE_OPEN = 'the_forced_act_guest_arms_release';
/**
 The file whose `phase_line` writes the words every marker opens with, which the arm log carries.
 */
const THE_PHASES_FORMATTER_FILE = 'the_forced_act_guest_fixture_tests.rs';
/**
 The format the formatter writes a phase's line with, which the driver's markers repeat from its first word.
 */
const THE_PHASE_LINE_FORMAT = 'format!("FORCEDACT phase={phase}")';

/**
 How the driver opens its list, which the guard finds by the declaration's own name.
 */
const LIST_OPENS = 'const EXPECTED_MARKERS = [';
/**
 How the driver closes its list.
 */
const LIST_CLOSES = '] as const;';
/**
 What a comment line inside the list begins with, which the driver writes above the marker it explains.
 */
const COMMENT_OPENS = '//';
/**
 The quote that stands on each side of one entry of the driver's list.
 */
const ENTRY_QUOTE = '\'';
/**
 The comma that follows every entry of the driver's list.
 */
const ENTRY_SEPARATOR = ',';

/**
 What every marker the driver greps opens with, which is the words the arm's own formatter writes first.
 */
const MARKER_OPENS = 'FORCEDACT phase=';
/**
 How the arm opens a call that writes one phase's line.
 */
const PHASE_LINE_OPENS = 'phase_line(';
/**
 The quote that stands on each side of a Rust string literal.
 */
const LITERAL_QUOTE = '"';
/**
 The escape that stands before a character a Rust literal writes as part of its text.
 */
const LITERAL_ESCAPE = '\\';
/**
 The character that ends a call's first argument where no bracket is open.
 */
const ARGUMENT_SEPARATOR = ',';
/**
 The character that closes a call, and the first argument with it, where no bracket is open.
 */
const ARGUMENT_CLOSES = ')';

/**
 What the arm's own last line states its phase count with, which a listing phase must move too.
 */
const THE_PHASES_FIELD_OPENS = '("phases", "';
/**
 The words the arm's own last line closes that count with.
 */
const THE_PHASES_FIELD_CLOSES = '")';
/**
 The phase names the arm writes that are no line of its log of their own: one of the taskless namespace's two words
 stands in the log, and its control's line is read by the phase and never printed.
 */
const THE_PHASES_WITHOUT_A_LOG_LINE_OF_THEIR_OWN: ReadonlySet<string> = new Set([
  'taskless-namespace',
  'taskless-namespace-unlistable',
  'taskless-namespace-control',
]);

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
    .indexOf(
    LIST_OPENS,
    );
  /**
   Where the declaration closes after it opens.
   */
  const closesAt = opensAt === (-1)
    ? (-1)
    : source
      .indexOf(
      LIST_CLOSES,
      opensAt,
      );
  if ((opensAt === (-1)) || (closesAt === (-1)))
    throw new Error(`the forced-act driver no longer declares EXPECTED_MARKERS as ${LIST_OPENS}...${LIST_CLOSES}`,);
  return source
    .slice(
    opensAt + LIST_OPENS.length,
    closesAt,
    )
    .split('\n',)
    .map(function trimmed(line: string,): string {
      return line
        .trim();
    },)
    .filter(function isNoComment(line: string,): boolean {
      return (line !== '') && (!line
        .startsWith(COMMENT_OPENS,));
    },)
    .map(function markerOf(line: string,): string {
      if (!(line
        .startsWith(ENTRY_QUOTE,) && line
          .endsWith(ENTRY_SEPARATOR,)))
        throw new Error(`the forced-act driver writes a marker this guard does not read: ${line}`,);
      return line
        .slice(
        1,
        -2,
        );
    },);
}

/**
 What:
  The literals a `phase_line` call hands as the phase's name, read from the call's first argument.
 Why:
  One phase body writes one of two names, `if ignores_the_ask { "path-holder-killed" } else { "path-holder-asked" }`,
  so the names are the literals that stand outside a bracket of the argument rather than a single literal. A call that
  hands the guard no literal is refused: a name computed at run time is what this reading cannot follow, and passing
  over it would leave a phase unnamed in silence.

 @param source - a source of the arm

 @param from - where the call's first argument opens

 @returns the phase names the argument writes, and where the argument ends

 @throws Error when a literal is never closed
 */
function phaseNamesAt({
  source,
  from,
}: {
  readonly source: string;
  readonly from: number;
},): { readonly names: readonly string[]; readonly endsAt: number; } {
  /**
   The phase names the argument writes so far.
   */
  const names: string[] = [];
  /**
   What the scan of the argument has taken so far: how many brackets of it are open, which a comma inside one does not
   end the argument with, and where the scan stands.
   */
  const cursor = { depth: 0, at: from, };
  while (cursor.at < source.length) {
    /**
     The character the scan stands on.
     */
    const character = source[cursor.at] ?? '';
    if (character === LITERAL_QUOTE) {
      /**
       The literal's text read so far, escapes kept as the source writes them.
       */
      let text = '';
      /**
       Where the scan of the literal stands.
       */
      let scan = cursor.at + 1;
      /**
       Whether the character before the scan was the escape that takes the next one as text.
       */
      let escaped = false;
      while (scan < source.length) {
        /**
         The character the scan of the literal stands on.
         */
        const inner = source[scan] ?? '';
        if ((!escaped) && (inner === LITERAL_QUOTE))
          break;
        text += inner;
        escaped = (!escaped) && (inner === LITERAL_ESCAPE);
        scan += 1;
      }
      if (scan >= source.length)
        throw new Error('a string literal of the forced act\'s phases is never closed',);
      if (cursor.depth === 0)
        names
          .push(
          text,
          );
      cursor.at = scan + LITERAL_QUOTE.length;
      continue;
    }
    if (character === '(')
      cursor.depth += 1;
    else if (character === ARGUMENT_CLOSES) {
      if (cursor.depth === 0)
        return { names, endsAt: cursor.at + 1, };
      cursor.depth -= 1;
    }
    else if ((character === ARGUMENT_SEPARATOR) && (cursor.depth === 0))
      return { names, endsAt: cursor.at + 1, };
    cursor.at += 1;
  }
  throw new Error('a `phase_line` call of the forced act\'s arm is never closed',);
}

/**
 What:
  The phase names one source writes, one reading per `phase_line` call it holds.
 Why:
  A phase's line is the formatter's words and the call's own name, so the name is what the log carries and what a
  marker must hold.

 @param source - a source of the arm or of one of its phases

 @returns the phase names, in the order the source writes them

 @throws Error when a call hands no literal, or a literal or a call is never closed
 */
function phaseNamesOf(source: string,): readonly string[] {
  /**
   The phase names read so far.
   */
  const names: string[] = [];
  /**
   Where the scan for the next call stands.
   */
  let at = 0;
  while (at < source.length) {
    /**
     Where the next call's name opens, or `-1` when the source writes no more of them.
     */
    const callAt = source
      .indexOf(
      PHASE_LINE_OPENS,
      at,
      );
    if (callAt === (-1))
      break;
    /**
     The names this call's first argument writes, and where that argument ends.
     */
    const read = phaseNamesAt({
      source,
      from: callAt + PHASE_LINE_OPENS.length,
    },);
    if (read.names.length === 0)
      throw new Error('a `phase_line` call of the forced act\'s arm hands no literal this guard reads',);
    names
      .push(
      ...read.names,
      );
    at = read.endsAt;
  }
  return names;
}

/**
 What:
  The phase names the arm's own sources write, and how many each one names.
 Why:
  The arm's log holds what its test prints, so a file the reading found no phase in is a file this guard cannot see:
  the count is what refuses that instead of passing with the file read and understood.

 @returns every phase name, and how many one file names, in the order the files are read

 @throws Error when one of the arm's own files names no phase, or when no file of the folder is the arm's
 */
async function theArmsPhases(): Promise<{
  readonly names: readonly string[];
  readonly byFile: ReadonlyMap<string, number>;
}> {
  /**
   The arm's own sources, the release step's aside.
   */
  const files = (await sourceTreeFiles({ root: THE_ARMS_FOLDER, },))
    .filter(function isTheArms(one: string,): boolean {
      /**
       The file's own name, which carries what it is.
       */
      const name = basename(one,);
      return name
        .startsWith(THE_ARMS_FILES_OPEN,) && (!name
          .startsWith(THE_RELEASE_STEPS_FILE_OPEN,));
    },);
  /**
   The phase names read so far.
   */
  const names: string[] = [];
  /**
   How many phase names one file named, by the file's own name.
   */
  const byFile = new Map<string, number>();
  for (const file of files) {
    /**
     The phase names this file writes.
     */
    const read = phaseNamesOf(readFileSync(file, 'utf8',),);
    if (read.length === 0)
      throw new Error(`the forced act's arm names no phase in ${file}, so this guard cannot see its phases`,);
    names
      .push(
      ...read,
      );
    byFile
      .set(
      basename(file,),
      read.length,
      );
  }
  if (byFile.size === 0)
    throw new Error(`no file of ${THE_ARMS_FOLDER} begins ${THE_ARMS_FILES_OPEN}, so this guard read no phase at all`,);
  return { names, byFile, };
}

/**
 What:
  The phase name one marker names, which is what the driver greps after the formatter's words.

 @param marker - one line the driver expects in the arm log

 @returns the phase name the marker names

 @throws Error when the marker opens with no phase at all
 */
function phaseNameOf({ marker, }: { readonly marker: string; },): string {
  if (!marker
    .startsWith(MARKER_OPENS,))
    throw new Error(`a marker of the forced-act driver names no phase: ${marker}`,);
  return marker
    .slice(MARKER_OPENS.length,);
}

/**
 What:
  The phases no marker of a list names, in the arm's order.
 Why:
  The driver greps every marker and no phase, so a phase no marker holds is a phase a run may miss and still pass.

 @param phases - the phase names the arm writes

 @param markers - the lines the driver expects

 @returns the phases no marker holds, empty when every one is held

 @throws Error when a marker names no phase
 */
function phasesNoMarkerNames({
  phases,
  markers,
}: {
  readonly phases: readonly string[];
  readonly markers: readonly string[];
},): readonly string[] {
  /**
   The phase names the markers hold, read once for every phase below.
   */
  const named = markers
    .map(function phaseOf(marker: string,): string {
      return phaseNameOf({ marker, },);
    },);
  return phases
    .filter(function isNamedByNone(phase: string,): boolean {
      return named
        .every(function missesThePhase(name: string,): boolean {
          return !phase
            .startsWith(name,);
        },);
    },);
}

/**
 What:
  The markers of a list that name no phase of the arm, in the order the driver lists them.
 Why:
  A marker no phase prints is a run that fails on a green arm, which is the drift the guest round of 2026-11-28 met
  in the slot-state driver's list of the same shape.

 @param markers - the lines the driver expects

 @param phases - the phase names the arm writes

 @returns the markers naming no phase, empty when every one names a phase

 @throws Error when a marker names no phase
 */
function markersNamingNoPhase({
  markers,
  phases,
}: {
  readonly markers: readonly string[];
  readonly phases: readonly string[];
},): readonly string[] {
  return markers
    .filter(function namesNothing(marker: string,): boolean {
      /**
       The phase name this marker names, which must open one of the arm's.
       */
      const name = phaseNameOf({ marker, },);
      return phases
        .every(function missesTheName(phase: string,): boolean {
          return !phase
            .startsWith(name,);
        },);
    },);
}

/**
 The number the arm's own last line states, which is how many phases it ran.

 @param source - the arm's own test source

 @returns the count the arm writes into its `arm-finished` line

 @throws Error when the line states no count this guard reads
 */
function thePhasesTheArmStates(source: string,): number {
  /**
   Where the arm's last line's fields open, or `-1` when the arm no longer writes it.
   */
  const at = source
    .indexOf(
    THE_PHASES_FIELD_OPENS,
    );
  if (at === (-1))
    throw new Error(`the forced act's arm states no phase count as ${THE_PHASES_FIELD_OPENS}`,);
  /**
   Where the count it states ends.
   */
  const end = source
    .indexOf(
    THE_PHASES_FIELD_CLOSES,
    at,
    );
  if (end === (-1))
    throw new Error('the phase count the forced act\'s arm states is never closed',);
  /**
   The count as text, which must be a number.
   */
  const stated = source
    .slice(
    at + THE_PHASES_FIELD_OPENS.length,
    end,
    );
  if (!isADecimalCount(stated,))
    throw new Error(`the forced act's arm states a phase count this guard does not read: ${stated}`,);
  return Number(stated,);
}

/**
 What:
  Whether a word is one decimal count and nothing else.
 Why:
  The count the arm states is a numeral, and a reading that took any other word for one would compare the arm's own
  line against a number it never wrote.

 @param word - the text the arm states

 @returns whether every character of it is a decimal digit
 */
function isADecimalCount(word: string,): boolean {
  if (word.length === 0)
    return false;
  for (const character of word) {
    if (!((character >= '0') && (character <= '9')))
      return false;
  }
  return true;
}

/**
 The phase names the arm's own sources write, read once for every control below.
 */
const ARMS_PHASES = await theArmsPhases();

await describe({
  name: 'the forced-act driver\'s marker list and the arm\'s phases',
  children: [
    //region The list and the arm, held to one another
    it({
      name: 'every phase the arm writes is named by a marker',
      fn: async () => {
        /**
         The phases no marker of the driver holds, an empty list being what a whole arm shows.
         */
        const unnamed = phasesNoMarkerNames({
          phases: ARMS_PHASES.names,
          markers: driverMarkers(DRIVER_SOURCE,),
        },);
        expect(unnamed,)
          .toEqual([],);
      },
    },),
    it({
      name: 'every marker names a phase the arm writes',
      fn: async () => {
        /**
         The markers naming no phase of the arm, an empty list being what a passing run shows.
         */
        const stray = markersNamingNoPhase({
          markers: driverMarkers(DRIVER_SOURCE,),
          phases: ARMS_PHASES.names,
        },);
        expect(stray,)
          .toEqual([],);
      },
    },),
    it({
      name: 'the arm states the number of phases this reading finds',
      fn: async () => {
        /**
         How many phases the arm says it ran, which no control held before this one.
         */
        const stated = thePhasesTheArmStates(readFileSync(
          THE_ARMS_TEST_FILE,
          'utf8',
        ),);
        /**
         The phases the arm prints a log line for, which the two variant words and the control line are not among:
         one of `taskless-namespace` and `taskless-namespace-unlistable` stands in the log, and
         `taskless-namespace-control` is read by its phase and never printed.
         */
        const printed = ARMS_PHASES.names
          .filter(function isOneLogLine(phase: string,): boolean {
            return !THE_PHASES_WITHOUT_A_LOG_LINE_OF_THEIR_OWN
              .has(phase,);
          },);
        expect(new Set(printed,).size,)
          .toBe(stated,);
      },
    },),
    it({
      name: 'the arm writes its phases under the words the driver greps',
      fn: async () => {
        expect(readFileSync(
          resolve(
            THE_ARMS_FOLDER,
            THE_PHASES_FORMATTER_FILE,
          ),
          'utf8',
        ),)
          .toContain(THE_PHASE_LINE_FORMAT,);
      },
    },),
    //endregion The list and the arm, held to one another
    //region What the guard refuses, and the drift it exists for
    it({
      name: 'a marker taken out of the list leaves its phase unnamed',
      fn: async () => {
        /**
         The markers the driver lists, of which the first is taken out below.
         */
        const markers = driverMarkers(DRIVER_SOURCE,);
        /**
         The first marker, whose phase the rest of the list must leave unnamed.
         */
        const [takenOut] = markers;
        expect(takenOut,)
          .toBeDefined();
        if (takenOut === undefined)
          return;
        expect(phasesNoMarkerNames({
          phases: ARMS_PHASES.names,
          markers: markers
            .slice(1,),
        },),)
          .toContain(phaseNameOf({ marker: takenOut, },),);
      },
    },),
    it({
      name: 'a phase a source adds is reported unnamed',
      fn: async () => {
        /**
         The name a source of the arm would write for a phase no marker holds.
         */
        const added = 'a-phase-no-marker-names';
        /**
         A source of the arm with that phase's call after everything it writes.
         */
        const source = `${readFileSync(
          THE_ARMS_TEST_FILE,
          'utf8',
        )}\nfn f() { return phase_line("${added}", &[]); }\n`;
        expect(phaseNamesOf(source,),)
          .toContain(added,);
        expect(phasesNoMarkerNames({
          phases: phaseNamesOf(source,),
          markers: driverMarkers(DRIVER_SOURCE,),
        },),)
          .toContain(added,);
      },
    },),
    it({
      name: 'a marker for a phase no source writes is reported',
      fn: async () => {
        /**
         A marker whose phase the arm writes nowhere.
         */
        const stray = `${MARKER_OPENS}a-phase-no-source-writes`;
        expect(markersNamingNoPhase({
          markers: [...driverMarkers(DRIVER_SOURCE,), stray,],
          phases: ARMS_PHASES.names,
        },),)
          .toContain(stray,);
      },
    },),
    it({
      name: 'a phase line the guard cannot read is refused, never guessed',
      fn: async () => {
        /**
         The failures the reading must report instead of passing with nothing read.
         */
        const refused = [
          'fn f() { return phase_line(the_name, &[]); }',
          'fn f() { return phase_line("a-phase-never-closed); }',
        ]
          .map(function readOrCatch(source: string,): unknown {
            try {
              phaseNamesOf(source,);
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
      name: 'a driver without its list is refused, never guessed',
      fn: async () => {
        /**
         The failure a driver that no longer declares its list earns.
         */
        let caught: unknown;
        try {
          driverMarkers(DRIVER_SOURCE
            .replace(
            LIST_OPENS,
            'const EXPECTED_MARKER = [',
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
      name: 'a marker line the guard cannot read is refused, never guessed',
      fn: async () => {
        /**
         The failure a marker written as a pattern rather than as a line earns.
         */
        let caught: unknown;
        try {
          driverMarkers(DRIVER_SOURCE
            .replace(
            "  'FORCEDACT phase=arm-finished',",
            '  /FORCEDACT phase=arm-finished/',
            ),);
        }
        catch (thrown) {
          caught = thrown;
        }
        expect(caught,)
          .toBeInstanceOf(Error,);
        expect(driverMarkers(DRIVER_SOURCE,),)
          .toContain(`${MARKER_OPENS}arm-finished`,);
      },
    },),
    //endregion What the guard refuses, and the drift it exists for
  ],
},);
