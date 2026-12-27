/**
 Pins the deny-list the scan composes, the deletion that keeps the repository secret out of the rest of the job, and the
 refusal that keeps a path Node cannot pass to a program from reaching the scanner under another name.

 The five steps this program replaced composed the deny-list in a step of its own and had no deletion: the file lived in the
 runner's temporary folder for the rest of the job, which the runner discards at the end. The plan for this work has the
 scan run first and delete its rules file, so the secret's bytes live no longer than the scan that reads them.

 @module
 */

import {
  mkdtempSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  APPENDIX_PATH,
  createScanFixture,
  FIXTURE_RULE,
  type ScanFixture,
  SENTINEL,
} from './forbidden-strings-scan-fixture.ts';

const { describe, expect, it, } = await import(
  '../../../test-harness/core/src/index.ts',
);
const { scratchRoot, } = await import(
  '../../../test-harness/core/src/scratch-root.ts',
);

/**
 A fake repository secret in the appendix's own format: one named rule forbidding one literal.

 Appending it opens a section of its own, so a finding can name the layer the match came from.
 */
const FAKE_SECRET = [
  '==> ci-scope-fixture-secret <==',
  'zzq-fixture-secret-value',
  '',
].join('\n',);

/**
 The literal the fake secret forbids, which no output of any step may show.
 */
const SECRET_LITERAL = 'zzq-fixture-secret-value';

/**
 The name of the rule section the fake secret opens.
 */
const SECRET_RULE = 'ci-scope-fixture-secret';

/**
 Bytes of one path that is not valid UTF-8: `bad`, the byte `0xFF`, then `.txt`.
 */
const INVALID_NAME_BYTES = Buffer.from([ 0x62, 0x61, 0x64, 0xFF, 0x2E, 0x74, 0x78, 0x74, ],);

/**
 Whether this host's filesystem can hold a name whose bytes are not valid UTF-8.
 */
type NonUtf8NameSupport =
  | { readonly supported: true; }
    | { readonly supported: false; readonly reason: string; };

/**
 Probes whether a file whose name is not valid UTF-8 can exist here at all, once, before the case that needs one runs.

 The refusal itself is about Node's arguments and holds on every filesystem. Whether a *fixture* can place such a name is
 the filesystem's business: this host's ZFS pool answers `EILSEQ` before any program sees the name, and the runner's ext4
 does not.

 @returns Whether such a name can be written, and why not when it cannot

 @example
 ```ts
 const support = nonUtf8NameSupport();
 ```
 */
function nonUtf8NameSupport(): NonUtf8NameSupport {
  /**
   A disposable folder of this probe's own, under the test scratch root.
   */
  const probe = mkdtempSync(join(scratchRoot(), 'non-utf8-name-',),);
  try {
    writeFileSync(
      Buffer.concat([
        Buffer.from(`${probe}/`,),
        INVALID_NAME_BYTES,
      ],),
      '',
    );
  }
  catch (error) {
    rmSync(
      probe,
      { recursive: true, force: true, },
    );
    if (((typeof error) === 'object') && (error !== null) && ('code' in error) && (error.code === 'EILSEQ')) {
      return {
        supported: false,
        reason: `This host's filesystem refuses a name whose bytes are not valid UTF-8, so a fixture cannot place the path this case refuses: ${caughtValueText(error,)}`,
      };
    }
    throw error;
  }
  rmSync(
    probe,
    { recursive: true, force: true, },
  );
  return { supported: true, };
}

/**
 What this host's filesystem answered about non-UTF-8 names, read once.
 */
const NON_UTF8_NAME_SUPPORT = nonUtf8NameSupport();

/**
 Plants the one run row a push case needs.

 @param fixture - The runner

 @param label - The label of the commit that becomes the validated baseline

 @example
 ```ts
 await plantBaseline({ fixture, label: 'A' });
 ```
 */
async function plantBaseline(
  {
    fixture,
    label,
  }: {
    readonly fixture: ScanFixture;
    readonly label: string;
  },
): Promise<void> {
  await fixture.writeRuns([
    {
      conclusion: 'success',
      event: 'push',
      headBranch: 'main',
      workflow: 'push-checks.yml',
      headSha: await fixture.repository.sha(label,),
    },
  ],);
}

/**
 Runs one push scan whose delta the case built.

 @param fixture - The runner

 @param headLabel - The commit the push is for

 @param secret - The repository secret the run holds, when it holds one

 @returns What the program printed and how it ended

 @example
 ```ts
 const run = await pushScan({ fixture, headLabel: 'B', secret: FAKE_SECRET });
 ```
 */
async function pushScan(
  {
    fixture,
    headLabel,
    secret,
  }: {
    readonly fixture: ScanFixture;
    readonly headLabel: string;
    readonly secret?: string;
  },
) {
  return await fixture.runScan({
    eventName: 'push',
    headLabel,
    branch: 'main',
    ...(secret === undefined ? {} : { secret, }),
  },);
}

await describe({
  name: 'deny-list',
  concurrency: 1,
  children: [
    it({
      name: 'appends the repository secret to the committed appendix, and the scanner reads both layers',
      fn: async function appendsSecret() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        // The committed appendix's own rule and the secret's rule each find their literal in this one change.
        await fixture.repository.put({ path: 'x.txt', content: `clean\n${SENTINEL}\n${SECRET_LITERAL}\n`, },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({
          fixture,
          headLabel: 'B',
          secret: FAKE_SECRET,
        },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`x.txt:2 rule=${FIXTURE_RULE}`,);
        expect(run.stderr,).toContain(`x.txt:3 rule=${SECRET_RULE}`,);
        expect(await fixture.rulesFilePresent(),).toBe(false,);
        expect(JSON.stringify(run,),).not.toContain(SECRET_LITERAL,);
      },
    },),
    it({
      name: 'says which layers it read when the repository configures no secret',
      fn: async function noSecretNotice() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'x.txt', content: 'clean\nchanged\n', },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('::notice::FORBIDDEN_STRINGS_LIST secret not set; baseline + shared appendix scan.',);
        expect(await fixture.rulesFilePresent(),).toBe(false,);
      },
    },),
    it({
      name: 'deletes the deny-list after a scan that found something',
      fn: async function deletesAfterFinding() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'x.txt', content: `clean\n${SENTINEL}\n`, },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({
          fixture,
          headLabel: 'B',
          secret: FAKE_SECRET,
        },);

        expect(run.status,).toBe(1,);
        expect(await fixture.rulesFilePresent(),).toBe(false,);
        // The deny-list's own files stay in the runner's temporary folder, which the runner discards with the job.
        expect(await fixture.readStateFile('forbidden-strings.comparison',),).toBe(
          `${await fixture.repository.sha('A',)}..${await fixture.repository.sha('B',)}\n`,
        );
      },
    },),
    it({
      name: 'fails, naming the committed appendix, when the checkout has none',
      fn: async function missingAppendix() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        await fixture.repository.put({ path: 'x.txt', content: 'clean\nchanged\n', },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);
        rmSync(
          join(
            fixture.checkout,
            APPENDIX_PATH,
          ),
          { force: true, },
        );

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('::error::The step "Materialize deny-list" failed:',);
        expect(run.stderr,).toContain(APPENDIX_PATH,);
        // The steps after the failing one are skipped, as the runner skips them, so nothing was scanned.
        expect(run.stdout,).not.toContain('Scanning',);
        expect(run.stdout,).toContain('No link or gitlink entry to scan in this run.',);
      },
    },),
    it({
      name: 'refuses a changed path whose bytes are not valid UTF-8, instead of scanning another name',
      skip: NON_UTF8_NAME_SUPPORT.supported ? false : NON_UTF8_NAME_SUPPORT.reason,
      fn: async function refusesNonUtf8Path() {
        await using fixture = await createScanFixture();
        await fixture.repository.writeWorkflowRevision(true,);
        await fixture.repository.put({ path: 'x.txt', content: 'clean\n', },);
        await fixture.repository.commit('A',);
        // A repository path can hold any byte but NUL, and Node can pass a program only arguments it encodes from its own
        // text, so this name has no argument that names it: the scan refuses rather than scanning `bad<NUL>`.
        await fixture.repository.putRawName({
          nameBytes: INVALID_NAME_BYTES,
          content: 'clean\n',
        },);
        await fixture.repository.commit('B',);
        await plantBaseline({ fixture, label: 'A', },);

        const run = await pushScan({ fixture, headLabel: 'B', },);

        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('whose bytes are not valid UTF-8',);
        // The deny-list is still deleted, because it holds the repository secret's bytes.
        expect(await fixture.rulesFilePresent(),).toBe(false,);
      },
    },),
  ],
},);
