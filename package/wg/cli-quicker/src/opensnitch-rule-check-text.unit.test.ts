import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  abbreviateHome,
  formatCheckOutcome,
} from '../dist/final/node/opensnitch-rule-check-text.mjs';

await describe({
  name: abbreviateHome.name,
  children: [
    it({
      name: 'shows the home directory as a tilde wherever it stands as a whole path prefix',
      fn: async () => {
        expect(abbreviateHome({
          text: '/home/me/bin/tool (command line: /home/me/bin/tool arg)',
          homes: ['/home/me',],
        },),).toBe('~/bin/tool (command line: ~/bin/tool arg)',);
        expect(abbreviateHome({
          text: "regexp process.path '^(?:/home/me|/var/home/me)/x$'",
          homes: ['/home/me', '/var/home/me',],
        },),).toBe("regexp process.path '^(?:~|~)/x$'",);
      },
    },),
    it({
      name: 'leaves a longer name that starts with the home path alone',
      fn: async () => {
        expect(abbreviateHome({
          text: '/home/me2/bin/tool /srv/home/me/bin',
          homes: ['/home/me',],
        },),).toBe('/home/me2/bin/tool /srv/home/me/bin',);
      },
    },),
    it({
      name: 'replaces the real home spelling before the configured one',
      fn: async () => {
        expect(abbreviateHome({
          text: '/var/home/me/bin/node',
          homes: ['/home/me', '/var/home/me',],
        },),).toBe('~/bin/node',);
      },
    },),
  ],
},);

await describe({
  name: formatCheckOutcome.name,
  children: [
    it({
      name: 'renders the verdict, target path, rule name or dash, and detail columns with home abbreviated',
      fn: async () => {
        expect(formatCheckOutcome({
          outcome: {
            verdict: 'allow',
            target: '/home/me/bin/tool',
            ruleName: 'allow-tool',
            detail: "simple process.path '/home/me/bin/tool'",
          },
          homes: ['/home/me',],
        },),).toBe("allow\t~/bin/tool\tallow-tool\tsimple process.path '~/bin/tool'",);
        expect(formatCheckOutcome({
          outcome: {
            verdict: 'ask',
            target: '/usr/bin/other',
            detail: 'no rule matches',
          },
          homes: [],
        },),).toBe('ask\t/usr/bin/other\t-\tno rule matches',);
      },
    },),
  ],
},);
