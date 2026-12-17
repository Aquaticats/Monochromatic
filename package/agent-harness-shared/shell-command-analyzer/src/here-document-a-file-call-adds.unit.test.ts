/**
 Unit tests for the guardrail helper that finds a here-document a file change adds to a shell script.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  changeAddsHereDocument,
  hereDocumentInScriptRefusal,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer';

/**
 Script text that holds a here-document.
 */
const WITH_ONE = '#!/bin/sh\ncat <<EOF\ntext\nEOF\n';

/**
 Script text that holds none.
 */
const WITHOUT = '#!/bin/sh\nprintf text\n';

await describe({
  name: changeAddsHereDocument.name,
  children: [
    ...[
      { label: 'a new script that holds one', path: '/repo/new.sh', before: '', after: WITH_ONE, adds: true, },
      { label: 'a script that gains its first', path: '/repo/old.sh', before: WITHOUT, after: WITH_ONE, adds: true, },
      { label: 'a script known by its first line alone', path: '/repo/setup', before: '', after: WITH_ONE, adds: true, },
      { label: 'a script that already held one', path: '/repo/old.sh', before: WITH_ONE, after: `${WITH_ONE}cat <<END\nmore\nEND\n`, adds: false, },
      { label: 'a script that loses its last', path: '/repo/old.sh', before: WITH_ONE, after: WITHOUT, adds: false, },
      { label: 'a script without one', path: '/repo/new.sh', before: '', after: WITHOUT, adds: false, },
      { label: 'notes that show one', path: '/repo/notes.md', before: '', after: 'cat <<EOF\ntext\nEOF\n', adds: false, },
    ].map(function changeCase({ label, path, before, after, adds, },) {
      return it({
        name: `answers ${String(adds,)} for ${label}`,
        fn: async function testChange() {
          expect(changeAddsHereDocument({ path, before, after, },),).toBe(adds,);
        },
      },);
    },),
    it({
      name: 'names the file in its refusal',
      fn: async function testRefusal() {
        expect(hereDocumentInScriptRefusal({ path: '/repo/new.sh', },),).toContain('/repo/new.sh',);
      },
    },),
  ],
},);
