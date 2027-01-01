/**
 Which provider create refusals mean no machine could be rented: the kinds each
 provider's own failure says, a local capacity refusal that is not a missing
 tool, a container route refusal, and a host backend's plain error that stays a
 refusal of another kind.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  AwsCreateFailureError,
  AwsSignInError,
  BeamCreateFailureError,
  ContainerRouteFailureError,
  ExecutableNotFoundError,
  GcloudRunCommitFailureError,
  runCommitRefusedForNoMachine,
} from '../../../dist/final/node/index.mjs';

//region Refusal kinds by provider

/**
 Refusals of each provider, with the answer the classifier must give.
 */
const CASES: readonly {
  readonly error: unknown;
  readonly expected: boolean;
  readonly provider: string;
  readonly what: string;
}[] = [
  {
    error: new BeamCreateFailureError({ kind: 'capacity', message: 'full', },),
    expected: true,
    provider: 'beam',
    what: 'Beam capacity',
  },
  {
    error: new BeamCreateFailureError({ kind: 'account-quota', message: 'quota', },),
    expected: true,
    provider: 'beam',
    what: 'Beam account quota',
  },
  {
    error: new BeamCreateFailureError({ kind: 'outage', message: 'down', },),
    expected: true,
    provider: 'beam',
    what: 'Beam outage',
  },
  {
    error: new BeamCreateFailureError({ kind: 'shared-size', message: 'too big', },),
    expected: false,
    provider: 'beam',
    what: 'Beam shared-tier size',
  },
  {
    error: new GcloudRunCommitFailureError({ kind: 'capacity', message: 'no zone', },),
    expected: true,
    provider: 'gcloud',
    what: 'Google Cloud capacity',
  },
  {
    error: new GcloudRunCommitFailureError({ kind: 'quota', message: 'full', },),
    expected: true,
    provider: 'gcloud',
    what: 'Google Cloud quota',
  },
  {
    error: new GcloudRunCommitFailureError({ kind: 'outage', message: 'no answer', },),
    expected: true,
    provider: 'gcloud',
    what: 'Google Cloud outage',
  },
  {
    error: new GcloudRunCommitFailureError({ kind: 'machine-did-not-answer', message: 'did not answer SSH', },),
    expected: false,
    provider: 'gcloud',
    what: 'Google Cloud machine did not answer',
  },
  {
    error: new GcloudRunCommitFailureError({ kind: 'busy-template', message: 'busy', },),
    expected: false,
    provider: 'gcloud',
    what: 'Google Cloud busy template',
  },
  {
    error: new GcloudRunCommitFailureError({ kind: 'name-taken', message: 'taken', },),
    expected: false,
    provider: 'gcloud',
    what: 'Google Cloud name taken',
  },
  {
    error: new AwsCreateFailureError({ kind: 'capacity', message: 'no capacity', },),
    expected: true,
    provider: 'aws',
    what: 'AWS capacity',
  },
  {
    error: new AwsCreateFailureError({ kind: 'quota', message: 'limit', },),
    expected: true,
    provider: 'aws',
    what: 'AWS quota',
  },
  {
    error: new AwsCreateFailureError({ kind: 'outage', message: 'down', },),
    expected: true,
    provider: 'aws',
    what: 'AWS outage',
  },
  {
    error: new AwsSignInError('nobody is signed in',),
    expected: false,
    provider: 'aws',
    what: 'AWS sign-in',
  },
  {
    error: new Error('/dev/kvm is not usable',),
    expected: true,
    provider: 'libvirt',
    what: 'local capacity',
  },
  {
    error: new ExecutableNotFoundError({
      cause: new Error('ENOENT',),
      executable: 'virsh',
      remedy: '',
    },),
    expected: false,
    provider: 'libvirt',
    what: 'missing local tool',
  },
  {
    error: new Error('a wrong option',),
    expected: false,
    provider: 'libvirt',
    what: 'local request refusal',
  },
  {
    error: new ContainerRouteFailureError({ kind: 'capacity', message: 'full', },),
    expected: true,
    provider: 'beam-container',
    what: 'Beam container capacity',
  },
  {
    error: new ContainerRouteFailureError({ kind: 'quota', message: 'limit', },),
    expected: true,
    provider: 'gcloud-run',
    what: 'Cloud Run quota',
  },
  {
    error: new ContainerRouteFailureError({ kind: 'capacity', message: 'full', },),
    expected: true,
    provider: 'podman',
    what: 'container route capacity',
  },
  {
    error: new ContainerRouteFailureError({ kind: 'quota', message: 'limit', },),
    expected: true,
    provider: 'podman',
    what: 'container route quota',
  },
  {
    error: new ContainerRouteFailureError({ kind: 'request', message: 'bad', },),
    expected: false,
    provider: 'podman',
    what: 'container route request',
  },
  {
    error: new ContainerRouteFailureError({ kind: 'outage', message: 'down', },),
    expected: true,
    provider: 'podman',
    what: 'container route outage',
  },
  {
    error: new Error('the host had no room',),
    expected: false,
    provider: 'hyper-v',
    what: 'host backend plain error',
  },
  {
    error: new Error('the host had no room',),
    expected: false,
    provider: 'utm',
    what: 'UTM plain error',
  },
];

await describe({
  name: runCommitRefusedForNoMachine.name,
  children: CASES.map(function oneCase(testCase,) {
    return it({
      name: `${testCase.provider}: ${testCase.what}`,
      fn: async function classify() {
        expect(
          runCommitRefusedForNoMachine({
            error: testCase.error,
            provider: testCase.provider,
          },),
        ).toBe(testCase.expected,);
      },
    },);
  },),
},);
