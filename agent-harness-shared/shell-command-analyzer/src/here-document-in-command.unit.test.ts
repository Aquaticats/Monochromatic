/**
 Unit tests for the guardrail helper that finds here-documents in a shell command.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  analyzeShellCommand,
  HERE_DOCUMENT_BAN_REASON,
  holdsHereDocument,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer';

/**
 Shape of the command that pushed to GitHub by accident on 2026-12-16, with harmless lines in its place.
 Its text holds its own end word, and its last line is fish syntax that bash cannot parse.
 */
const ACCIDENT_SHAPED_COMMAND = [
  "cat > cases.txt <<'EOF'",
  'FOO=1 printf first',
  'cat <<EOF',
  'printf body',
  'EOF',
  'printf this-line-runs',
  'printf x > /dev/null; echo (printf y)',
  'EOF',
]
  .join('\n',);

/**
 Commands that hold a here-document, one for each place it can stand.
 */
const HOLDING: readonly string[] = [
  "cat <<'EOF'\ntext\nEOF",
  'cat <<EOF\ntext\nEOF',
  'cat <<-EOF\n\ttext\n\tEOF',
  'cat <<"EOF"\ntext\nEOF',
  'cat<<EOF\ntext\nEOF',
  'python3 - <<PY > out.txt\nprint(1)\nPY',
  'cat 3<<EOF\ntext\nEOF',
  'git commit --message "$(cat <<\'EOF\'\nsubject\nEOF\n)"',
  'echo `cat <<EOF\ntext\nEOF\n`',
  'diff <(cat <<EOF\ntext\nEOF\n) other.txt',
  '(cat <<EOF\ntext\nEOF\n)',
  'while read -r line; do echo "$line"; done <<EOF\ntext\nEOF',
  'echo $((1 << 2)); cat <<EOF\ntext\nEOF',
  'echo "it\'s"; cat <<EOF\ntext\nEOF',
  `echo "\${name:-}"; cat <<EOF\ntext\nEOF`,
  '# a note\ncat <<EOF\ntext\nEOF',
  "bash -c 'cat <<EOF\ntext\nEOF'",
  "timeout 60 bash -lc 'cat <<EOF\ntext\nEOF'",
  'cat <<EOF\nnever ended',
];

/**
 Commands whose `<<` is not a here-document, or that hold none.
 */
const NOT_HOLDING: readonly string[] = [
  'printf plain',
  'cat < notes.txt',
  'cat <<< "text"',
  'cat <<<text',
  'echo $((1 << 2))',
  'echo $(( (1 << 2) << 3 ))',
  '((shifted = 1 << 2))',
  'echo "<<EOF"',
  "echo '<<EOF'",
  String.raw`echo $'it\'s <<EOF'`,
  String.raw`echo \<\<EOF`,
  'echo ok # cat <<EOF',
  "python3 -c 'print(1 << 2)'",
  "rg --regexp '<<<<<<< ' notes.txt",
  'git commit --message "teach the parser <<EOF"',
  `echo "\${name:-<<EOF}"`,
  '',
];

await describe({
  name: '',
  children: [
    describe({
      name: holdsHereDocument.name,
      children: [
        it({
          name: 'finds it in the shape of the accident, which the parser rejects',
          fn: async function testAccidentShape() {
            expect(analyzeShellCommand(ACCIDENT_SHAPED_COMMAND,).parsed,).toBe(false,);
            expect(holdsHereDocument(ACCIDENT_SHAPED_COMMAND,),).toBe(true,);
          },
        },),
        ...HOLDING.map(function holdingCase(command,) {
          return it({
            name: `finds it in ${JSON.stringify(command,)}`,
            fn: async function testHolding() {
              expect(holdsHereDocument(command,),).toBe(true,);
            },
          },);
        },),
        ...NOT_HOLDING.map(function notHoldingCase(command,) {
          return it({
            name: `finds none in ${JSON.stringify(command,)}`,
            fn: async function testNotHolding() {
              expect(holdsHereDocument(command,),).toBe(false,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: 'HERE_DOCUMENT_BAN_REASON',
      children: [
        it({
          name: 'says what to do instead',
          fn: async function testReason() {
            expect(HERE_DOCUMENT_BAN_REASON,).toContain('file-writing tool',);
            expect(HERE_DOCUMENT_BAN_REASON,).toContain('--file=<path>',);
            expect(HERE_DOCUMENT_BAN_REASON,).toContain('here-string',);
          },
        },),
      ],
    },),
  ],
},);
