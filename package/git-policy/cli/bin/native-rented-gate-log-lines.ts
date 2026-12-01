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
 some other writer put in the file, and a reader that kept it would place it at the beginning of the run.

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
 The separator the machine's filter writes between the epoch second and the line.
 */
const STAMP_SEPARATOR = ' ';

/**
 Milliseconds in one second, which is the unit the filter stamps a line in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Whether a word is a whole number of seconds, which is what the filter and the sampler write.

 @param word - the candidate stamp

 @returns whether every character of the word is a decimal digit, and the word holds at least one

 @example
 ```ts
 isEpochSeconds({ word: '1796091000' }); // true
 isEpochSeconds({ word: '1796091000.5' }); // false
 ```
 */
function isEpochSeconds({ word, }: { readonly word: string; },): boolean {
  return /^[0-9]+$/.test(word,);
}

/**
 Read one timestamped line into its clock and its text.

 @param line - one whole line of the machine's log

 @returns the line with the machine's clock, or nothing when the line carries no stamp this reader reads

 @example
 ```ts
 timedLineOf({ line: '1796091000 gate-exit-status=0' }); // { atMilliseconds: 1796091000000, text: 'gate-exit-status=0' }
 ```
 */
function timedLineOf({ line, }: { readonly line: string; },): TimedLine | undefined {
  /**
   Where the first separator stands, which is no place at all for a line that carries no stamp.
   */
  const at = line.indexOf(STAMP_SEPARATOR,);
  if (at <= 0)
    return undefined;
  /**
   The stamp's own text, which is not a clock unless every character of it is a decimal digit.
   */
  const stamp = line.slice(
    0,
    at,
  );
  if (!isEpochSeconds({ word: stamp, },))
    return undefined;
  return {
    atMilliseconds: Number(stamp,) * MILLISECONDS_PER_SECOND,
    text: line.slice(at + 1,),
  };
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
    .map(function timed(line: string,): TimedLine | undefined {
      return timedLineOf({ line, },);
    },)
    .filter(function placed(line: TimedLine | undefined,): line is TimedLine {
      return line !== undefined;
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
   Memory in use, in MiB, as `/proc/meminfo`'s total less its available, absent when that read failed.
   */
  readonly usedMib?: number;
  /**
   The containers `podman ps` named at that second, which are the gate's own container names.
   */
  readonly containers: readonly string[];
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

 @returns the sample, or nothing when the line carries no clock this reader reads

 @example
 ```ts
 machineSampleOf({ line: '1796091000 6043 gpc-gate-native-lBOBrh-suite,' });
 ```
 */
function machineSampleOf({ line, }: { readonly line: string; },): MachineSample | undefined {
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
    return undefined;
  /**
   The memory column, which a sample that could not read `/proc/meminfo` leaves out.
   */
  const used = columns[1] ?? '';
  return {
    atMilliseconds: Number(stamp,) * MILLISECONDS_PER_SECOND,
    ...(isEpochSeconds({ word: used, },) ? { usedMib: Number(used,), } : {}),
    containers: (columns[2] ?? '').split(CONTAINER_SEPARATOR,)
      .filter(function named(name: string,): boolean {
        return name.length > 0;
      },),
  };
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
    .map(function parsed(line: string,): MachineSample | undefined {
      return machineSampleOf({ line, },);
    },)
    .filter(function kept(sample: MachineSample | undefined,): sample is MachineSample {
      return sample !== undefined;
    },);
}

//endregion The samples of a machine
