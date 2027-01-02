/**
 Controls for the issue the daily update opens for a failed image update: no
 provider identifier and no home folder path of the person reaches its text,
 while the image, the command and the status stay readable.

 @module
 */

import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  fixture,
  FIXTURE_REPOSITORY,
} from './daily-update-checks-fixture.ts';
import {
  type FileText,
  type ImageBackendProbe,
  imageUpdateFailureFile,
  runUpdateWithChecks,
  updateMvmImages,
} from '../dist/final/node/testing.mjs';

//region Fixtures

/**
 A stand-in for the error text of Google, built the way gcloud's messages name
 a resource path, a project number and a service account, from the shapes in
 `package/mvm/cli/src/backend/gcloud/gcloud-backend.unit.test.ts` and the
 warnings of Google's Compute Engine API; it is a stand-in and no capture of a
 provider answer.
 */
const GOOGLE_ERROR_TEXT = 'ERROR: (gcloud.compute.instances.list) PERMISSION_DENIED: Required "compute.instances.list" permission for "projects/blue-example-project/zones/us-central1-a" for 123456789012-compute@developer.gserviceaccount.com (project number 1234567890123456789) at 203.0.113.7 https://compute.googleapis.com/compute/v1/projects/blue-example-project/zones/us-central1-a';

/**
 A stand-in for a Beam error line carrying an address and a VM handle, copied
 from the masking case of `maskBeamText` in
 `package/mvm/cli/src/backend/beam/beam-parts.unit.test.ts`; the text is a test
 stand-in and no capture of a Beam answer.
 */
const BEAM_ERROR_TEXT = 'connect https://app.beam.cloud/ws vm-0123456789abcdef 203.0.113.7 2001:db8::1 550e8400-e29b-41d4-a716-446655440000 user@example.com and running at once';

/**
 Directory of the home folder used in the planted command line, taken from the
 running process so the test never names a person.
 */
const HOME = homedir();

/**
 The template path under the home folder the planted command line names.
 */
const TEMPLATE_PATH = join(
  HOME,
  '.cache',
  'mvm',
  'images',
  'template-cachyos-20270101T000000Z-0123456789ab.qcow2',
);

/**
 A stand-in for a libvirt update failure line naming the home folder, built as
 `CommandFailedError` in `package/mvm/cli/src/spawn-errors.ts` words a failed
 `qemu-img` command; the stand-in words rest on no capture.
 */
const HOME_PATH_LINE = `mvm: renewing cachyos failed: Command exited with status 1: qemu-img convert -f qcow2 -O qcow2 ${TEMPLATE_PATH} ${TEMPLATE_PATH}.out`;

/**
 Overrides a test passes to the machine probe.
 */
type ProbeOverrides = {
  readonly env?: Readonly<Record<string, string>>;
  readonly executable?: (word: string,) => Promise<boolean>;
  readonly fileExists?: (path: string,) => Promise<boolean>;
  readonly kvmUsable?: () => Promise<boolean>;
  readonly platform?: NodeJS.Platform;
  readonly readText?: (path: string,) => Promise<FileText>;
};

/**
 A machine probe that can use every image-keeping backend.

 @param overrides - probe values a case changes

 @returns the probe
 */
function usableProbe({
  env = {},
  executable = async function returnsTrue() { return true; },
  fileExists = async function fileIsAlwaysThere() { return true; },
  kvmUsable = async function kvmIsUsable() { return true; },
  platform = 'linux' as NodeJS.Platform,
  readText = async function readConfigured(path: string,): Promise<FileText> {
    return path.endsWith('config_default',) ? '[core]\nproject = fixture\n' : '';
  },
}: ProbeOverrides,): ImageBackendProbe {
  return {
    env: {
      HOME: '/home/fixture',
      ...env,
    },
    executable,
    fileExists,
    kvmUsable,
    platform,
    readText,
  };
}

/**
 Runs one daily update over a world whose libvirt failure record holds the
 planted failure lines.

 @param lines - failure lines the record holds

 @returns what the update did and the world it ran in
 */
async function runImageNight(lines: readonly string[],): Promise<{
  readonly built: ReturnType<typeof fixture>;
  readonly result: Awaited<ReturnType<typeof runUpdateWithChecks>>;
}> {
  const built = fixture({ tracked: { 'pnpm-lock.yaml': "lockfileVersion: '9.0'\n", }, },);
  built.world.files.set(
    imageUpdateFailureFile({ backend: 'libvirt', repository: FIXTURE_REPOSITORY, },),
    JSON.stringify({
      backend: 'libvirt',
      endedAt: '2027-01-03T05:36:12.000Z',
      exitCode: 1,
      failureLines: [...lines,],
      signal: '',
      startedAt: '2027-01-03T05:10:00.000Z',
    },),
  );
  const result = await runUpdateWithChecks({
    effects: built.effects,
    checkEffects: built.checkEffects,
    groups: [],
    updateImages: function images({ checkEffects, effects, problems, },) {
      return updateMvmImages({
        checkEffects,
        effects,
        probe: usableProbe({},),
        problems,
        repository: FIXTURE_REPOSITORY,
      },);
    },
  },);
  return { built, result, };
}

//endregion Fixtures

await describe({
  name: 'the issue of a failed image update',
  children: [
    it({
      name: 'masks provider identifiers and shows the home folder as ~ while keeping image, command and status',
      fn: async () => {
        const { built, result, } = await runImageNight([
          `mvm: renewing alpine failed: ${GOOGLE_ERROR_TEXT}`,
          `mvm: renewing ubuntu failed: ${BEAM_ERROR_TEXT}`,
          HOME_PATH_LINE,
        ],);
        const create = built.world.ghCalls
          .find(function isCreate(call,) {
            return call.args[1] === 'create';
          },);
        expect(create,).toBeDefined();
        const issueText = `${create?.stdin ?? ''}\n${create?.args.join(' ',) ?? ''}`;
        for (const secret of [
          'blue-example-project',
          '1234567890123456789',
          '123456789012-compute@developer.gserviceaccount.com',
          '203.0.113.7',
          '2001:db8::1',
          'vm-0123456789abcdef',
          '550e8400-e29b-41d4-a716-446655440000',
          'user@example.com',
          'app.beam.cloud',
          HOME,
        ]) {
          expect(issueText,).not.toContain(secret,);
        }
        expect(issueText,).toContain('~/.cache/mvm/images/template-cachyos-',);
        expect(issueText,).toContain('renewing alpine failed',);
        expect(issueText,).toContain('renewing ubuntu failed',);
        expect(issueText,).toContain('qemu-img convert',);
        expect(issueText,).toContain('status 1',);
        expect(issueText,).toContain('connect',);
        expect(issueText,).toContain('and running at once',);
        expect(result.exitCode,).toBe(0,);
      },
    },),
  ],
},);
