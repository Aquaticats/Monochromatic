/**
 What a run of a program did to the files under the folders a test names, and whether that is more than the job needs.

 A fast drive hides disk work, so a test counts it and does not time it.
 The counting itself needs the operating system, so it is done elsewhere; this judges what was counted.

 @module
 */

//region Types

/**
 How often a run did each kind of thing to one path.
 */
export type WorkOnAPath = {
  /**
   Times the path was opened.
   */
  readonly opens: number;

  /**
   Times opening it failed, as for a file that is not there: the drive was still asked.
   */
  readonly failedOpens: number;

  /**
   Times its size, kind or permissions were asked for.
   */
  readonly stats: number;

  /**
   Calls that read from it.
   */
  readonly reads: number;

  /**
   Bytes those calls delivered.
   */
  readonly bytesRead: number;

  /**
   Calls that asked a folder for its entries.
   */
  readonly listings: number;

  /**
   Times it was mapped into memory, after which its reads cannot be counted.
   */
  readonly maps: number;

  /**
   Calls that wrote to it.
   */
  readonly writes: number;

  /**
   Calls that waited for it to reach the drive.
   */
  readonly syncs: number;

  /**
   Times it was renamed, removed, truncated or made.
   */
  readonly changes: number;
};

/**
 Kinds of work a bound can name.
 */
export type KindOfWork = keyof WorkOnAPath;

/**
 What one run did: the work on each path under the named folders, and the programs it started.
 */
export type DiskWork = {
  /**
   Work by absolute path. A path with no work is absent.
   */
  readonly paths: ReadonlyMap<string, WorkOnAPath>;

  /**
   Program files the run started, one entry each time.
   */
  readonly programs: readonly string[];
};

/**
 The most of each kind of work one path may see. A kind that is absent may not happen at all.
 */
export type WorkAllowed = {
  readonly opens?: number;
  readonly failedOpens?: number;
  readonly stats?: number;
  readonly reads?: number;
  readonly bytesRead?: number;
  readonly listings?: number;
  readonly maps?: number;
  readonly writes?: number;
  readonly syncs?: number;
  readonly changes?: number;
};

/**
 What a run is judged against.
 */
export type DiskWorkRequest = {
  /**
   What was run, in words that begin the message of a failure.
   */
  readonly what: string;

  /**
   What the run did.
   */
  readonly work: DiskWork;

  /**
   The most the job needs done to a path, derived from the input the test gave the program:
   the files it wrote and how large each is. An empty answer allows nothing.
   */
  readonly allowed: (path: string,) => WorkAllowed;

  /**
   Paths the job cannot be done without opening.
   A count that shows none of them opened saw nothing, or the job was not done; either fails.
   */
  readonly mustOpen: readonly string[];

  /**
   The programs the job has to start, each as often as it starts it.
   */
  readonly programs?: readonly string[];
};

//endregion Types

//region Errors

/**
 Thrown when a run did more to the drive, or started more, than its job needs, or when the count saw too little to say.
 */
export class DiskWorkError extends Error {
  /**
   One line for each thing over its bound.
   */
  readonly excesses: readonly string[];

  /**
   Builds the error naming what was run and everything over its bound.

   @param what - what was run

   @param excesses - one line for each
   */
  constructor(
    {
      what,
      excesses,
    }: {
      readonly what: string;
      readonly excesses: readonly string[];
    },
  ) {
    super(`${what} did more than its job needs:\n  ${excesses.join('\n  ',)}`,);
    this.name = 'DiskWorkError';
    this.excesses = excesses;
  }
}

/**
 Thrown when a judgement is asked for that could pass whatever the run did.
 */
export class DiskWorkInputError extends Error {
  /**
   Rejects the judgement.

   @param message - why it could not fail
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'DiskWorkInputError';
  }
}

//endregion Errors

//region Judging

/**
 Every kind of work, in the order a report names them.
 */
const KINDS: readonly KindOfWork[] = [
  'opens',
  'failedOpens',
  'stats',
  'reads',
  'bytesRead',
  'listings',
  'maps',
  'writes',
  'syncs',
  'changes',
];

/**
 One line for each path that saw work, and one for the programs started.

 @param work - what a run did

 @returns the lines, paths in their order as text

 @example
 ```ts
 diskWorkLines(work,).join('\n',);
 ```
 */
export function diskWorkLines(work: DiskWork,): readonly string[] {
  /**
   Lines of the paths.
   */
  const lines = [...work.paths
    .keys(),]
    .toSorted()
    .map(function lineOfPath(path: string,): string {
      /**
       Work on this path.
       */
      const done = work.paths
        .get(path,);
      /**
       Each kind that happened, with how often.
       */
      const counted = KINDS
        .filter(function happened(kind: KindOfWork,): boolean {
          return (done?.[kind] ?? 0) > 0;
        },)
        .map(function named(kind: KindOfWork,): string {
          return `${kind} ${String(done?.[kind] ?? 0,)}`;
        },)
        .join(', ',);
      return `${path}: ${counted}`;
    },);
  /**
   Programs the run started, as one list in words.
   */
  const started = (work.programs
    .length
    === 0)
    ? 'none'
    : work.programs
      .join(', ',);
  return [
    ...lines,
    `programs started: ${started}`,
  ];
}

/**
 What one path saw beyond what is allowed for it.

 @param path - the path

 @param done - work it saw

 @param allowed - most the job needs

 @returns one line for each kind over its bound

 @example
 ```ts
 excessesOnAPath({ path, done, allowed: { opens: 1, }, });
 ```
 */
function excessesOnAPath(
  {
    path,
    done,
    allowed,
  }: {
    readonly path: string;
    readonly done: WorkOnAPath;
    readonly allowed: WorkAllowed;
  },
): readonly string[] {
  return KINDS
    .filter(function isOver(kind: KindOfWork,): boolean {
      return done[kind] > (allowed[kind] ?? 0);
    },)
    .map(function named(kind: KindOfWork,): string {
      return `${path}: ${kind} ${String(done[kind],)}, at most ${String(allowed[kind] ?? 0,)} needed`;
    },);
}

/**
 Programs of one list that another list does not account for, one for one.

 @param started - programs to account for

 @param expected - programs that account for them

 @returns the ones left over

 @example
 ```ts
 leftOver({ started: ['a', 'a',], expected: ['a',], }); // ['a']
 ```
 */
function leftOver(
  {
    started,
    expected,
  }: {
    readonly started: readonly string[];
    readonly expected: readonly string[];
  },
): readonly string[] {
  /**
   Expected programs not yet matched.
   */
  const unmatched = [...expected,];
  return started.filter(function isExtra(program: string,): boolean {
    if (!unmatched.includes(program,))
      return true;
    unmatched.splice(
      unmatched.indexOf(program,),
      1,
    );
    return false;
  },);
}

/**
 Fails when a run did more to any path under the named folders than its job needs, started a program the job does not,
 or left a path unopened that the job cannot do without.

 @param what - what was run

 @param work - what it did

 @param allowed - most the job needs done to a path, from the input it was given

 @param mustOpen - paths the job cannot be done without; at least one, so that a count that saw nothing fails

 @param programs - programs the job has to start

 @throws {@link DiskWorkError} naming every excess

 @throws {@link DiskWorkInputError} when no path has to be opened

 @example
 ```ts
 expectDiskWorkWithin({ what: 'one check', work, allowed, mustOpen: ruleFiles, });
 ```
 */
export function expectDiskWorkWithin(
  {
    what,
    work,
    allowed,
    mustOpen,
    programs = [],
  }: DiskWorkRequest,
): void {
  if (mustOpen.length === 0) {
    throw new DiskWorkInputError(
      'name at least one path the job has to open: without one, a count that saw nothing would pass',
    );
  }
  /**
   Everything over its bound, then everything the count should have seen and did not.
   */
  const excesses = [
    ...[...work.paths
      .entries(),]
      .flatMap(function ofPath([path, done,]: readonly [
        string,
        WorkOnAPath,
      ],): readonly string[] {
        return excessesOnAPath({
          path,
          done,
          allowed: allowed(path,),
        },);
      },),
    ...leftOver({
      started: work.programs,
      expected: programs,
    },)
      .map(function extra(program: string,): string {
        return `started ${program}, which the job does not need`;
      },),
    ...leftOver({
      started: programs,
      expected: work.programs,
    },)
      .map(function missing(program: string,): string {
        return `never started ${program}, so the job was not done or the count did not see it`;
      },),
    ...mustOpen
      .filter(function isUnseen(path: string,): boolean {
        return (work.paths
          .get(path,)
          ?.opens
          ?? 0) === 0;
      },)
      .map(function unseen(path: string,): string {
        return `${path}: never opened, so the job was not done or the count did not see it`;
      },),
  ];
  if (excesses.length > 0) {
    throw new DiskWorkError({
      what,
      excesses,
    },);
  }
}

//endregion Judging
