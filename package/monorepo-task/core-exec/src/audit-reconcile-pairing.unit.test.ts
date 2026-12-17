/**
 Checks that the regex-necessity reconcile pass pairs each already-filed issue with the payload of its own site.

 The pass grouped filed issues and payloads by repository path and line, sorted the filed issues by title and the
 payloads by column and offset, and paired them by array index. Titles embed pattern text, so the two orders differ on
 any line carrying several sites, and the pass wrote one site's body into another site's issue.

 The stand-in `gh` records each issue edit's body by issue number; it is a stand-in and makes no claim about real `gh`
 behaviour beyond the arguments the script passes.
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { spawnSync, } from 'node:child_process';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { writeScript, } from './github-actions-step-fixture-process.ts';

//region Paths and the stand-in

/**
 The repository root, which the task runner does not leave as the working directory: a test file runs from its package
 folder, so a relative path would name no file at all.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The committed reconcile script under test.
 */
const reconcilePath = join(repositoryRoot, 'doc/audit/regex-necessity/reconcile.mjs',);

/**
 Bound of the child script, which edits two issues with a delay between them.
 */
const CHILD_TIMEOUT_MS = 30_000;

/**
 Source of the stand-in `gh`: it records each edited issue's number, arguments and body, and answers as a successful
 edit does.
 */
const fakeGhSource = `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
if (args[0] === 'issue' && args[1] === 'edit') {
  const number = args[2];
  const bodyIndex = args.indexOf('--body-file');
  const body = fs.readFileSync(args[bodyIndex + 1], 'utf8');
  fs.writeFileSync(
    path.join(process.env.FAKE_GH_RECORD_DIR, number + '.json'),
    JSON.stringify({ number, args, body }),
  );
  process.stdout.write('https://example.test/issues/' + number + '\\n');
} else {
  process.stderr.write('unexpected gh call: ' + args.join(' ') + '\\n');
  process.exit(1);
}
`;

/**
 One payload's body record the script reads through its `file` field.
 */
type BodyRecord = {
  readonly title: string;
  readonly labels: readonly string[];
  readonly body: string;
};

/**
 What the stand-in `gh` recorded for one issue edit.
 */
type EditRecord = {
  readonly number: string;
  readonly args: readonly string[];
  readonly body: string;
};

//endregion Paths and the stand-in

//region Fixture construction

/**
 Writes one payload body record and returns the payload entry the script's `payloads.json` holds for it.

 @param payloadFile - Absolute path the body record is written to

 @param bodyRecord - The body record's contents

 @param entry - Site fields of the payload entry

 @returns The payload entry

 @example
 ```ts
 await writePayload(...);
 ```
 */
async function writePayload(
  {
    payloadFile,
    bodyRecord,
    entry,
  }: {
    readonly payloadFile: string;
    readonly bodyRecord: BodyRecord;
    readonly entry: {
      readonly title: string;
      readonly repoPath: string;
      readonly line: number;
      readonly column: number;
      readonly offset: number;
      readonly length: number;
      readonly siteId: string;
    };
  },
): Promise<Record<string, unknown>> {
  await writeFile(
    payloadFile,
    JSON.stringify(bodyRecord,),
    'utf8',
  );
  return {
    file: payloadFile,
    labels: bodyRecord.labels,
    ...entry,
  };
}

/**
 Builds a disposable audit folder whose single line holds two sites, one whose title sorts first but whose column
 sorts second and one whose title sorts second but whose column sorts first.

 @param fixturePath - Disposable folder the audit folder and stand-ins live in

 @param withSiteIds - Whether the filed records also carry each site's `siteId`

 @returns The audit folder, the stand-in program folder and the two site identities

 @example
 ```ts
 const fixture = await buildAuditFixture({ fixturePath, withSiteIds: false });
 ```
 */
async function buildAuditFixture(
  {
    fixturePath,
    withSiteIds,
  }: {
    readonly fixturePath: string;
    readonly withSiteIds: boolean;
  },
): Promise<{
  readonly audit: string;
  readonly programs: string;
  readonly records: string;
  readonly siteTitleFirstAlphabetically: string;
  readonly siteTitleLastAlphabetically: string;
  readonly bodyTitleFirstAlphabetically: string;
  readonly bodyTitleLastAlphabetically: string;
}> {
  /**
   The scratch audit folder the script reads and writes.
   */
  const audit = join(
    fixturePath,
    'audit',
  );
  /**
   Folder holding the stand-in `gh`.
   */
  const programs = join(
    fixturePath,
    'programs',
  );
  /**
   Folder receiving an edit record per issue.
   */
  const records = join(
    fixturePath,
    'records',
  );
  /**
   Folder holding the payload body records.
   */
  const bodies = join(
    audit,
    'bodies',
  );
  await Promise.all([
    mkdir(
      audit,
      { recursive: true, },
    ),
    mkdir(
      programs,
      { recursive: true, },
    ),
    mkdir(
      records,
      { recursive: true, },
    ),
    mkdir(
      bodies,
      { recursive: true, },
    ),
  ],);
  await writeScript({
    path: join(
      programs,
      'gh',
    ),
    source: fakeGhSource,
  },);
  /**
   Repository path both sites sit in.
   */
  const repoPath = 'src/example.ts';
  /**
   Line both sites sit on.
   */
  const line = 7;
  /**
   Site whose title sorts first alphabetically but whose column sorts second.
   */
  const siteTitleFirstAlphabetically = {
    title: 'A-title',
    repoPath,
    line,
    column: 20,
    offset: 200,
    length: 5,
    siteId: `${repoPath}:200:5`,
    body: 'BODY OF THE SITE WHOSE TITLE SORTS FIRST',
  };
  /**
   Site whose title sorts second alphabetically but whose column sorts first.
   */
  const siteTitleLastAlphabetically = {
    title: 'Z-title',
    repoPath,
    line,
    column: 10,
    offset: 100,
    length: 5,
    siteId: `${repoPath}:100:5`,
    body: 'BODY OF THE SITE WHOSE TITLE SORTS SECOND',
  };
  /**
   Payload bodies by the site they belong to.
   */
  const payloadA = await writePayload({
    payloadFile: join(
      bodies,
      'a.json',
    ),
    bodyRecord: {
      title: siteTitleFirstAlphabetically.title,
      labels: ['bug',],
      body: siteTitleFirstAlphabetically.body,
    },
    entry: siteTitleFirstAlphabetically,
  },);
  /**
   The second site's payload entry.
   */
  const payloadZ = await writePayload({
    payloadFile: join(
      bodies,
      'z.json',
    ),
    bodyRecord: {
      title: siteTitleLastAlphabetically.title,
      labels: ['bug',],
      body: siteTitleLastAlphabetically.body,
    },
    entry: siteTitleLastAlphabetically,
  },);
  await writeFile(
    join(
      audit,
      'payloads.json',
    ),
    JSON.stringify([
      payloadZ,
      payloadA,
    ],),
    'utf8',
  );
  /**
   Issue number the earlier run gave the site whose title sorts first.
   */
  const numberForTitleFirst = '11';
  /**
   Issue number the earlier run gave the site whose title sorts second.
   */
  const numberForTitleSecond = '12';
  /**
   Earlier run's ledger records.
   */
  const previous = [
    {
      url: `https://example.test/issues/${numberForTitleFirst}`,
      repoPath,
      line,
      title: siteTitleFirstAlphabetically.title,
      ...(withSiteIds ? { siteId: siteTitleFirstAlphabetically.siteId, } : {}),
    },
    {
      url: `https://example.test/issues/${numberForTitleSecond}`,
      repoPath,
      line,
      title: siteTitleLastAlphabetically.title,
      ...(withSiteIds ? { siteId: siteTitleLastAlphabetically.siteId, } : {}),
    },
  ];
  await writeFile(
    join(
      audit,
      'filed.jsonl',
    ),
    `${previous.map(function lineOf(record,) {
      return JSON.stringify(record,);
    },)
      .join('\n',)}\n`,
    'utf8',
  );
  return {
    audit,
    programs,
    records,
    siteTitleFirstAlphabetically: siteTitleFirstAlphabetically.siteId,
    siteTitleLastAlphabetically: siteTitleLastAlphabetically.siteId,
    bodyTitleFirstAlphabetically: siteTitleFirstAlphabetically.body,
    bodyTitleLastAlphabetically: siteTitleLastAlphabetically.body,
  };
}

/**
 Reads the edit records the stand-in `gh` wrote.

 @param recordsFolder - Folder holding one JSON file per edited issue

 @returns The edit records keyed by issue number

 @example
 ```ts
 const edits = await readEditRecords(records);
 ```
 */
async function readEditRecords(recordsFolder: string,): Promise<readonly EditRecord[]> {
  /**
   Issue numbers the fixture expects edits for.
   */
  const numbers = ['11', '12',] as const;
  return await Promise.all(numbers.map(async function read(number,) {
    return JSON.parse(await readFile(
      join(
        recordsFolder,
        `${number}.json`,
      ),
      'utf8',
    ),) as EditRecord;
  },),);
}

//endregion Fixture construction

await describe({
  name: 'regex-necessity reconcile pairing',
  children: [
    it({
      name: 'pairs filed issues that carry no siteId by the same title order as their payloads, not by column order',
      timeout: CHILD_TIMEOUT_MS,
      fn: async function pairsByTitleWhenNoSiteId() {
        await using fixture = await mkdtempDisposable(join(
          scratchRoot(),
          'audit-reconcile-title-',
        ),);
        /**
         The fixture's audit folder and stand-in folders.
         */
        const built = await buildAuditFixture({
          fixturePath: fixture.path,
          withSiteIds: false,
        },);
        /**
         The reconcile run over the fixture.
         */
        const run = spawnSync(
          process.execPath,
          [reconcilePath,],
          {
            cwd: repositoryRoot,
            encoding: 'utf8',
            env: {
              ...process.env,
              PATH: `${built.programs}:${process.env.PATH ?? ''}`,
              FAKE_GH_RECORD_DIR: built.records,
              REGEX_AUDIT_WORK: built.audit,
            },
            timeout: CHILD_TIMEOUT_MS,
          },
        );
        expect(run.error,).toBeUndefined();
        expect(run.status,).toBe(0,);
        /**
         The two issue edits the stand-in recorded.
         */
        const edits = await readEditRecords(built.records,);
        expect(edits[0]?.body,).toContain(built.bodyTitleFirstAlphabetically,);
        expect(edits[1]?.body,).toContain(built.bodyTitleLastAlphabetically,);
      },
    },),
    it({
      name: 'pairs filed issues that carry a siteId by that siteId',
      timeout: CHILD_TIMEOUT_MS,
      fn: async function pairsBySiteIdWhenPresent() {
        await using fixture = await mkdtempDisposable(join(
          scratchRoot(),
          'audit-reconcile-site-id-',
        ),);
        /**
         The fixture's audit folder and stand-in folders.
         */
        const built = await buildAuditFixture({
          fixturePath: fixture.path,
          withSiteIds: true,
        },);
        /**
         The reconcile run over the fixture.
         */
        const run = spawnSync(
          process.execPath,
          [reconcilePath,],
          {
            cwd: repositoryRoot,
            encoding: 'utf8',
            env: {
              ...process.env,
              PATH: `${built.programs}:${process.env.PATH ?? ''}`,
              FAKE_GH_RECORD_DIR: built.records,
              REGEX_AUDIT_WORK: built.audit,
            },
            timeout: CHILD_TIMEOUT_MS,
          },
        );
        expect(run.error,).toBeUndefined();
        expect(run.status,).toBe(0,);
        /**
         The ledger lines the reconcile pass appended.
         */
        const ledger = (await readFile(
          join(
            built.audit,
            'filed2.jsonl',
          ),
          'utf8',
        ))
          .split('\n',)
          .filter(function notEmpty(line,) {
            return line !== '';
          },)
          .map(function parse(line,) {
            return JSON.parse(line,) as { readonly siteId: string; readonly number: string; };
          },);
        /**
         Issue number the ledger assigned to the site whose title sorts first.
         */
        const numberForTitleFirst = ledger.find(function namesSite(entry,) {
          return entry.siteId === built.siteTitleFirstAlphabetically;
        },)?.number;
        /**
         Issue number the ledger assigned to the site whose title sorts second.
         */
        const numberForTitleSecond = ledger.find(function namesSite(entry,) {
          return entry.siteId === built.siteTitleLastAlphabetically;
        },)?.number;
        expect(numberForTitleFirst,).toBe('11',);
        expect(numberForTitleSecond,).toBe('12',);
      },
    },),
  ],
},);
