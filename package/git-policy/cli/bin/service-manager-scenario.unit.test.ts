import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  earlierServiceText,
} from './service-manager-earlier-unit-text.data.ts';
import {
  containerRuntimeDirectory,
} from './service-manager-machine.ts';

/**
 The program word `0.6.1-alpha.14` filled the service template with: the notes folder's own `service-program` pointer,
 recorded in `doc/planning/git-wrapper-reload-remedy.md`, "The migration from the units an earlier release left behind".
 */
const earlierProgram = `${containerRuntimeDirectory}/systemd/user/monochromatic-git-policy-cli-worktree-notes/service-program`;

/**
 The program word every release since names, which is a link of one name rather than a path of the release's own.
 */
const thisReleasesProgram = `${containerRuntimeDirectory}/monochromatic-git-policy-cli-bin`;

/**
 What:
  The service unit text the fixture writes, which is the one fact this round's second gap rests on: the machine carries a
  text an earlier release wrote and no release under test did.

 Why:
  The text is a copy of a release's own template with its placeholders filled, so a control that read only the file would
  pass on a half-filled template the manager refuses; each control here names one word that must be filled or one word that
  must be the earlier release's.

 @example
 ```ts
 await describe({ name: '', children: [] });
 ```
 */
await describe({
  name: '',
  children: [
    describe({
      name: 'earlierServiceText',
      children: [
        it({
          name: 'names the program pointer 0.6.1-alpha.14 wrote, which is not the link this release writes',
          fn: async () => {
            expect(earlierServiceText,)
              .toContain(`ExecStart=${earlierProgram} monochromatic-git-policy-cli service run`,);
            expect(earlierServiceText,)
              .not.toContain(thisReleasesProgram,);
          },
        }),
        it({
          name: 'fills every placeholder the template carries, so the manager reads a whole unit',
          fn: async () => {
            expect(earlierServiceText,)
              .not.toContain('@SERVICE_BINARY@',);
            expect(earlierServiceText,)
              .not.toContain('@GIT@',);
            expect(earlierServiceText,)
              .not.toContain('@STOP_TIMEOUT_SECONDS@',);
            expect(earlierServiceText,)
              .toContain('--git /usr/bin/git',);
            expect(earlierServiceText,)
              .toContain('TimeoutStopSec=30',);
          },
        }),
        it({
          name: 'holds the two sections a service unit needs, so the manager loads it as one',
          fn: async () => {
            expect(earlierServiceText,)
              .toContain('[Unit]',);
            expect(earlierServiceText,)
              .toContain('[Service]',);
            expect(earlierServiceText,)
              .toContain('Requires=monochromatic-git-policy-cli@%i.socket',);
          },
        }),
      ],
    },),
  ],
},);
