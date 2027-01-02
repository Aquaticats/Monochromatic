/**
 Answers the provider-record comparison cases from today's TypeScript
 functions as one JSON object on standard output, for the Rust test
 that compares today's record text with the Rust record text.

 Standard input holds the record texts the Rust test wrote, its
 refused names, and a flag saying whether to run the store cases.
 Two store cases each use a fresh folder of their own and remove it
 before this program ends.

 @module
 */

import {
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir, } from 'node:os';
import { join, } from 'node:path';

import {
  providerRecordOf,
  readyProviderRecordOf,
} from '../../cli/src/backend/provider-record-construction.ts';
import { createProviderRecordStore, } from '../../cli/src/backend/provider-records.ts';
import {
  isProviderRecord,
  NO_PROVIDER_RECORD,
  providerRecordPath,
  recordText,
  type ProviderRecord,
} from '../../cli/src/backend/provider-record-types.ts';

//region Types

/**
 The optional fields one case may set or leave absent.
 */
type CaseFields = {
  readonly computer?: string;
  readonly host?: string;
  readonly note?: string;
  readonly owner?: 'run';
  readonly processNamespace?: string;
  readonly project?: string;
  readonly providerName?: string;
  readonly rental?: 'spot';
  readonly worktree?: string;
  readonly zone?: string;
};

/**
 One named comparison case: the fields it sets and whether only
 today's program can hold its content.
 */
type ComparisonCase = {
  readonly fields: CaseFields;
  readonly name: string;
  readonly tsOnly?: boolean;
};

/**
 What the Rust test sends on standard input.
 */
type ComparisonRequest = {
  readonly cases: readonly {
    readonly creatingText: string;
    readonly name: string;
  }[];
  readonly refusedNames: readonly string[];
  readonly runStoreCases: boolean;
};

/**
 The provider's answer in every case that asks for a ready record.
 */
const READY_CHANGES = {
  note: 'ready note',
  project: 'project-ready',
  providerName: 'mvm-dev-01-ready',
  rental: 'on-demand',
  zone: 'zone-ready',
} as const;

//endregion Types

//region Fixtures

/**
 Every optional field set, so a case can leave one out or change it.
 */
const ALL_FIELDS: CaseFields = {
  computer: 'this-computer',
  host: 'host-a',
  note: 'note-a',
  owner: 'run',
  processNamespace: 'pid:[4026531836]',
  project: 'project-a',
  providerName: 'mvm-dev-01',
  rental: 'spot',
  worktree: 'worktree words',
  zone: 'zone-a',
};

/**
 Text with a quote, a backslash, a newline, a tab, a carriage return
 and the control characters U+0001, U+000B, U+001F and U+007F.
 */
const HOSTILE_NOTE = 'say "hi" \\ path\nnew\tline\rret\u0001\u000b\u001f\u007f';

/**
 Text in Latin, symbol, CJK and astral scripts, with U+2028.
 */
const SCRIPT_WORKTREE = 'héllo ☃ 中文 🚀\u2028end';

/**
 Every field absent, every field present, each one alone, hostile
 text, empty text, an empty process namespace, and the one case only
 today's program can hold.
 */
const CASES: readonly ComparisonCase[] = [
  { fields: {}, name: 'none', },
  { fields: ALL_FIELDS, name: 'all', },
  { fields: { rental: 'spot', }, name: 'only-rental', },
  { fields: { owner: 'run', }, name: 'only-owner', },
  { fields: { computer: 'this-computer', }, name: 'only-computer', },
  { fields: { worktree: 'worktree words', }, name: 'only-worktree', },
  { fields: { processNamespace: 'pid:[4026531836]', }, name: 'only-process-namespace', },
  { fields: { zone: 'zone-a', }, name: 'only-zone', },
  { fields: { project: 'project-a', }, name: 'only-project', },
  { fields: { providerName: 'mvm-dev-01', }, name: 'only-provider-name', },
  { fields: { host: 'host-a', }, name: 'only-host', },
  { fields: { note: 'note-a', }, name: 'only-note', },
  { fields: { ...ALL_FIELDS, note: HOSTILE_NOTE, }, name: 'hostile-note', },
  { fields: { ...ALL_FIELDS, worktree: SCRIPT_WORKTREE, }, name: 'hostile-worktree', },
  { fields: { ...ALL_FIELDS, note: '', }, name: 'empty-note', },
  { fields: { ...ALL_FIELDS, processNamespace: '', }, name: 'namespace-empty', },
  { fields: { note: 'x\ud800y', }, name: 'lone-surrogate-note', tsOnly: true, },
];

//endregion Fixtures

//region Calls

/**
 Builds the creating record of one case with today's construction.

 @param fields - the fields the case sets

 @returns the creating record
 */
function creatingOf(fields: CaseFields,): ProviderRecord {
  return providerRecordOf({
    attempt: 'attempt-1',
    createdAt: '2026-12-19T18:00:00-05:00',
    host: fields.host,
    identity: {
      computer: fields.computer,
      pid: 4242,
      processNamespace: fields.processNamespace,
      processStart: 'start-1',
    },
    name: 'dev-01',
    note: fields.note,
    owner: fields.owner,
    project: fields.project,
    provider: 'beam',
    providerName: fields.providerName,
    rental: fields.rental,
    state: 'creating',
    worktree: fields.worktree,
    zone: fields.zone,
  },);
}

/**
 Reads the Rust test's request from standard input.

 @returns the parsed request
 */
function readRequest(): ComparisonRequest {
  /**
   The request text on standard input.
   */
  const text = readFileSync(
    0,
    'utf8',
  );
  return JSON.parse(text,) as ComparisonRequest;
}

/**
 Answers what today's checks make of one record text the Rust test
 wrote, and what today's program makes of it after the provider's
 answer.

 @param name - the case name

 @param creatingText - the record text the Rust test wrote

 @returns the parsed record's fields and the completed record's text
 */
function answerOfRustText({
  creatingText,
  name,
}: {
  readonly creatingText: string;
  readonly name: string;
},): unknown {
  /**
   The parsed JSON value of the Rust record text.
   */
  const parsed: unknown = JSON.parse(creatingText,);
  if (!isProviderRecord(parsed,)) {
    return {
      name,
      readOk: false,
      readyText: null,
      roundtripText: null,
    };
  }
  return {
    name,
    readOk: true,
    readyText: recordText(readyProviderRecordOf({
      creating: parsed,
      ...READY_CHANGES,
    },),),
    roundtripText: recordText(parsed,),
  };
}

/**
 Answers the sentence today's path check gives for one refused name,
 or empty text when it accepts the name.

 @param name - candidate machine name

 @returns the refusal sentence or empty text
 */
function refusalOf(name: string,): string {
  try {
    providerRecordPath({
      dir: '/fixture',
      name,
    },);
    return '';
  }
  catch (error: unknown) {
    if (!(Error.isError(error,))) {
      throw error;
    }
    return error.message;
  }
}

/**
 Runs today's store in a fresh folder for one scenario.

 @param scenario - what the store case does

 @returns the scenario's answer
 */
async function inStoreFolder<T,>(scenario: (dir: string,) => Promise<T>,): Promise<T> {
  /**
   Folder the scenario works in.
   */
  const dir = mkdtempSync(join(
    tmpdir(),
    'mvm-provider-record-compare-',
  ),);
  try {
    return await scenario(dir,);
  }
  finally {
    rmSync(
      dir,
      { force: true, recursive: true, },
    );
  }
}

/**
 Answers what today's store does when a temporary file a killed
 writer left stands beside a corrupt record, and then a record is
 replaced.

 @returns the folder and record answers
 */
async function temporaryFileAnswer(): Promise<unknown> {
  return await inStoreFolder(async function temporaryCase(dir,) {
    writeFileSync(
      join(dir, '.dev-01.crashed.tmp',),
      'half a record',
    );
    writeFileSync(
      join(dir, 'dev-02.json',),
      '{ this is not json',
    );
    /**
     Today's store over the fixture folder.
     */
    const store = createProviderRecordStore({
      dir,
    },);
    /**
     Whether reading each file answers the absent sentinel.
     */
    const dev01ReadAbsent = (await store.read('dev-01',)) === NO_PROVIDER_RECORD;
    const dev02ReadAbsent = (await store.read('dev-02',)) === NO_PROVIDER_RECORD;
    /**
     Entries in the folder before the replacement.
     */
    const before = readdirSync(dir,).sort();
    /**
     Names the store listed before the replacement.
     */
    const listedBefore = (await store.list()).map(function nameOf(record,) {
      return record.name;
    },);
    await store.writeReplacing(creatingOf({}),);
    /**
     Entries in the folder after the replacement.
     */
    const after = readdirSync(dir,).sort();
    return {
      dev01ReadAbsent,
      dev02ReadAbsent,
      before,
      listedBefore,
      after,
      listedAfter: (await store.list()).map(function nameOf(record,) {
        return record.name;
      },),
    };
  },);
}

/**
 Answers what today's store does for a second creating write of the
 same name.

 @returns the error's name and message, and the first record's text
 */
async function secondWriterAnswer(): Promise<unknown> {
  return await inStoreFolder(async function secondWriterCase(dir,) {
    /**
     Today's store over the fixture folder.
     */
    const store = createProviderRecordStore({
      dir,
    },);
    await store.writeCreating(creatingOf({}),);
    /**
     What the second claim threw.
     */
    let errorName = '';
    /**
     The second claim's error message.
     */
    let errorMessage = '';
    try {
      await store.writeCreating(creatingOf({}),);
    }
    catch (error: unknown) {
      if (!(Error.isError(error,))) {
        throw error;
      }
      errorName = error.name;
      errorMessage = error.message;
    }
    /**
     The first record's text on disk.
     */
    const onDisk = readFileSync(
      join(dir, 'dev-01.json',),
      'utf8',
    );
    return {
      errorMessage,
      errorName,
      onDisk,
    };
  },);
}

//endregion Calls

//region Answer

/**
 The request the Rust test sent.
 */
const request: ComparisonRequest = readRequest();

/**
 The answers for the cases today's program builds itself.
 */
const cases = CASES.map(function caseAnswer(caseOfProgram,) {
  /**
   The creating record today's construction builds.
   */
  const creating = creatingOf(caseOfProgram.fields,);
  return {
    name: caseOfProgram.name,
    creatingText: recordText(creating,),
    isRecord: isProviderRecord(JSON.parse(recordText(creating,),),),
    readyText: recordText(readyProviderRecordOf({
      creating,
      ...READY_CHANGES,
    },),),
    tsOnly: caseOfProgram.tsOnly === true,
  };
},);

/**
 The answers for the record texts the Rust test wrote.
 */
const answersForRustTexts = request.cases.map(answerOfRustText,);

/**
 The answers for each refused name.
 */
const refusals = request.refusedNames.map(function refusalAnswer(name,) {
  return {
    name,
    message: refusalOf(name,),
  };
},);

/**
 The store cases' answers, or nothing when the Rust test did not ask.
 */
const storeAnswers = request.runStoreCases
  ? {
    temporaryFile: await temporaryFileAnswer(),
    secondWriter: await secondWriterAnswer(),
  }
  : null;

process.stdout.write(`${JSON.stringify({
  cases,
  answersForRustTexts,
  refusals,
  storeAnswers,
},)}\n`,);

//endregion Answer
