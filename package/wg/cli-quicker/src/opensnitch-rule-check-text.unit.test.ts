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
          text: '/srv/me/bin/tool (command line: /srv/me/bin/tool arg)',
          homes: ['/srv/me',],
        },),).toBe('~/bin/tool (command line: ~/bin/tool arg)',);
        expect(abbreviateHome({
          text: "regexp process.path '^(?:/srv/me|/mnt/srv/me)/x$'",
          homes: ['/srv/me', '/mnt/srv/me',],
        },),).toBe("regexp process.path '^(?:~|~)/x$'",);
      },
    },),
    it({
      name: 'leaves a longer name that starts with the home path alone',
      fn: async () => {
        expect(abbreviateHome({
          text: '/srv/me2/bin/tool /tmp/srv/me/bin',
          homes: ['/srv/me',],
        },),).toBe('/srv/me2/bin/tool /tmp/srv/me/bin',);
      },
    },),
    it({
      name: 'replaces the longer home spelling before the shorter one',
      fn: async () => {
        expect(abbreviateHome({
          text: '/mnt/srv/me/bin/node',
          homes: ['/srv/me', '/mnt/srv/me',],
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
            target: '/srv/me/bin/tool',
            ruleName: 'allow-tool',
            detail: "simple process.path '/srv/me/bin/tool'",
          },
          homes: ['/srv/me',],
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
