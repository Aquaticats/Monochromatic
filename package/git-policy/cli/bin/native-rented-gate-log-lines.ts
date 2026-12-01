/**
 The two clocks one rented gate's files carry: every line of its log, and every second of the machine's own state.

 A gate started on this workstation writes its log through a capped systemd unit, and that log holds no timestamps: the
 stage boundaries a person measured were `stat`'s birth and modification time and the two containers' `libpod-*.scope`
 lifetimes in the journal. A rented machine's log is written by a filter of this package's own, which puts the machine's
 epoch second in front of every line, so the stages are readable from the file alone.

 Each shape here keeps to the producer that writes it, and both producers are in `bin/native-rented-gate-script.ts`:

 - a log line is `<epoch second> <the line>`, written by the script's `awk` filter, which prints `systime()` and flushes;
 - a sample is `<epoch second> <MiB in use> [<container names, comma separated>]`, written once a second by the script's
   sampler, which reads `/proc/meminfo` and `podman ps`.

 A line neither producer could have written is dropped rather than read as a first line: a line without a stamp is a line
 some other writer put in the file, and a reader that kept it would place it at the beginning of the run. A reader that
 finds no stamp says so with its own answer rather than with a nullish return, because this repository models absence
 without nullish unions.

 Unapproved and non-final: the owner declares completion.

 @module
 */

//region The lines of a log

/**
 One line of a rented gate's log, with the machine's epoch second in front of it.
 */
export type TimedLine = {
  /**
   The machine's own epoch second, in milliseconds since the Unix epoch.
   */
  readonly atMilliseconds: number;
  /**
   The line the gate printed, without its timestamp.
   */
  readonly text: string;
};

/**
 What one line of a log came to: a line with its clock, or a line whose first word is no clock.
 */
export type StampedLine = {
  /**
   Marks a line the machine's filter wrote.
   */
  readonly kind: 'stamped';
  /**
   The line and its clock.
   */
  readonly line: TimedLine;
} | {
  /**
   Marks a line with no stamp, which is no line of this file.
   */
  readonly kind: 'unstamped';
};

/**
 The separator the machine's filter writes between the epoch second and the line.
 */
const STAMP_SEPARATOR = ' ';

/**
 Milliseconds in one second, which is the unit the filter stamps a line in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 The character a decimal digit starts at, which is where every stamp's own scan begins.
 */
const DIGIT_ZERO = '0';

/**
 The character a decimal digit ends at.
 */
const DIGIT_NINE = '9';

/**
 Whether a word is a whole number of seconds, which is what the filter and the sampler write.

 The scan is a walk over the word's own characters rather than a pattern: a stamp is short and has no structure to
 describe, and the digit run is all the answer needs.

 @param word - the candidate stamp

 @returns whether the word holds at least one character and every one of them is a decimal digit

 @example
 ```ts
 isEpochSeconds({ word: '1796091000' }); // true
 isEpochSeconds({ word: '1796091000.5' }); // false
 ```
 */
function isEpochSeconds({ word, }: { readonly word: string; },): boolean {
  if (word.length === 0)
    return false;
  for (const character of word) {
    if ((character < DIGIT_ZERO) || (character > DIGIT_NINE))
      return false;
  }
  return true;
}

/**
 Read one log line into its clock and its text.

 @param line - one whole line of the machine's log

 @returns the line with the machine's clock, or that the line carries no stamp

 @example
 ```ts
 stampedLineOf({ line: '1796091000 gate-exit-status=0' });
 ```
 */
function stampedLineOf({ line, }: { readonly line: string; },): StampedLine {
  /**
   Where the first separator stands, which is no place at all for a line that carries no stamp.
   */
  const at = line.indexOf(STAMP_SEPARATOR,);
  if (at <= 0)
    return { kind: 'unstamped', };
  /**
   The stamp's own text, which is not a clock unless every character of it is a decimal digit.
   */
  const stamp = line.slice(
    0,
    at,
  );
  if (!isEpochSeconds({ word: stamp, },))
    return { kind: 'unstamped', };
  return {
    kind: 'stamped',
    line: {
      atMilliseconds: Number(stamp,) * MILLISECONDS_PER_SECOND,
      text: line.slice(at + 1,),
    },
  };
}

/**
 Whether one line of a log carries the machine's stamp.

 A type guard rather than a second test inside the map that follows it: the answer's own `kind` is what decides, and a
 guard keeps that decision in one place.

 @param answer - what the line's own scan came to

 @returns whether the line carries a stamp, with its own kind narrowed for the reader

 @example
 ```ts
 isStamped({ kind: 'unstamped' }); // false
 ```
 */
function isStamped(answer: StampedLine,): answer is StampedLine & { readonly kind: 'stamped'; } {
  return answer.kind === 'stamped';
}

/**
 Every line of one timestamped log, in the order the machine wrote them.

 @param text - the whole log, as the machine wrote it

 @returns the lines this reader can place on the machine's clock

 @example
 ```ts
 timedLinesOf({ text: '1796091000 one\n1796091001 two\n' });
 ```
 */
export function timedLinesOf({ text, }: { readonly text: string; },): readonly TimedLine[] {
  return text.split('\n',)
    .map(function stamped(line: string,): StampedLine {
      return stampedLineOf({ line, },);
    },)
    .filter(isStamped,)
    .map(function lineOf(answer: StampedLine & { readonly kind: 'stamped'; },): TimedLine {
      return answer.line;
    },);
}

//endregion The lines of a log

//region The samples of a machine

/**
 One sample of the machine's own state: what it had in use at that second, and which gate containers were running.
 */
export type MachineSample = {
  /**
   The machine's epoch second, in milliseconds.
   */
  readonly atMilliseconds: number;
  /**
   Memory in use, in MiB, as `/proc/meminfo`'s total less its available; absent when that read failed.
   */
  readonly usedMib?: number;
  /**
   The containers `podman ps` named at that second, which are the gate's own container names.
   */
  readonly containers: readonly string[];
};

/**
 What one line of a samples file came to: a sample with its clock, or a line with no clock.
 */
export type StampedSample = {
  /**
   Marks a line the machine's sampler wrote.
   */
  readonly kind: 'sampled';
  /**
   The sample and its clock.
   */
  readonly sample: MachineSample;
} | {
  /**
   Marks a line with no clock, which is no line of this file.
   */
  readonly kind: 'unsampled';
};

/**
 The field separator between the columns of one sample.
 */
const SAMPLE_SEPARATOR = ' ';

/**
 The separator the sampler joins several container names with.
 */
const CONTAINER_SEPARATOR = ',';

/**
 Read one sample line into its clock, its memory and its containers.

 @param line - one whole line of the samples file

 @returns the sample, or that the line carries no clock

 @example
 ```ts
 machineSampleOf({ line: '1796091000 6043 gpc-gate-native-lBOBrh-suite,' });
 ```
 */
function machineSampleOf({ line, }: { readonly line: string; },): StampedSample {
  /**
   The line's columns, which are the clock, the memory and the containers.
   */
  const columns = line.trim()
    .split(SAMPLE_SEPARATOR,);
  /**
   The clock column, which is not a clock unless every character of it is a decimal digit.
   */
  const stamp = columns[0] ?? '';
  if (!isEpochSeconds({ word: stamp, },))
    return { kind: 'unsampled', };
  /**
   The memory column, which a sample that could not read `/proc/meminfo` leaves out.
   */
  const used = columns[1] ?? '';
  return {
    kind: 'sampled',
    sample: {
      atMilliseconds: Number(stamp,) * MILLISECONDS_PER_SECOND,
      ...(isEpochSeconds({ word: used, },) ? { usedMib: Number(used,), } : {}),
      containers: (columns[2] ?? '').split(CONTAINER_SEPARATOR,)
        .filter(function named(name: string,): boolean {
          return name.length > 0;
        },),
    },
  };
}

/**
 Whether one line of a samples file carries the machine's clock.

 @param answer - what the line's own scan came to

 @returns whether the line carries a clock, with its own kind narrowed for the reader

 @example
 ```ts
 isSampled({ kind: 'unsampled' }); // false
 ```
 */
function isSampled(answer: StampedSample,): answer is StampedSample & { readonly kind: 'sampled'; } {
  return answer.kind === 'sampled';
}

/**
 Every sample of one machine's samples file, in the order the machine wrote them.

 @param text - the whole samples file

 @returns the samples this reader can place on the machine's clock

 @example
 ```ts
 machineSamplesOf({ text: '1796091000 6043 gpc-gate-native-lBOBrh-suite,\n' });
 ```
 */
export function machineSamplesOf({ text, }: { readonly text: string; },): readonly MachineSample[] {
  return text.split('\n',)
    .map(function sampled(line: string,): StampedSample {
      return machineSampleOf({ line, },);
    },)
    .filter(isSampled,)
    .map(function sampleOf(answer: StampedSample & { readonly kind: 'sampled'; },): MachineSample {
      return answer.sample;
    },);
}

//endregion The samples of a machine
