import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  PROCESS_NAME_WAIT_BAN_REASON,
  waitsOnProcessName,
} from '@monochromatic-dev/agent-harness-shared-shell-command-analyzer';

await describe({
  name: 'process-name wait guard helpers',
  children: [
    describe({
      name: waitsOnProcessName.name,
      children: [
        it({
          name: 'detects until-negated pgrep in the condition list',
          fn: async function testUntilNegatedPgrep() {
            expect(waitsOnProcessName('until ! pgrep -f build; do sleep 1; done',),).toBe(true,);
          },
        },),
        it({
          name: 'detects while pgrep in the condition list',
          fn: async function testWhilePgrep() {
            expect(waitsOnProcessName('while pgrep --full build >/dev/null; do sleep 1; done',),)
              .toBe(true,);
          },
        },),
        it({
          name: 'detects pidof in the condition list',
          fn: async function testWhilePidof() {
            expect(waitsOnProcessName('while pidof build; do sleep 1; done',),).toBe(true,);
          },
        },),
        it({
          name: 'detects pgrep in the loop body',
          fn: async function testPgrepInBody() {
            expect(waitsOnProcessName('while true; do pgrep -f build || break; sleep 1; done',),)
              .toBe(true,);
          },
        },),
        it({
          name: 'detects pgrep in a nested loop after other commands',
          fn: async function testNestedLoop() {
            expect(
              waitsOnProcessName('cd x && for i in 1 2; do until ! pgrep build; do sleep 1; done; done',),
            )
              .toBe(true,);
          },
        },),
        it({
          name: 'detects pgrep loop inside a nested bash -c script',
          fn: async function testNestedScript() {
            expect(waitsOnProcessName("timeout 60 bash -c 'until ! pgrep -f build; do sleep 1; done'",),)
              .toBe(true,);
          },
        },),
        it({
          name: 'detects a lookup command spelled by path',
          fn: async function testLookupByPath() {
            expect(waitsOnProcessName('while /usr/bin/pgrep -f build; do sleep 1; done',),).toBe(true,);
          },
        },),
        it({
          name: 'runs no program when command is asked for a name lookup',
          fn: async function testCommandNameLookup() {
            expect(waitsOnProcessName('while command -v pgrep; do sleep 1; done',),).toBe(false,);
            expect(waitsOnProcessName('until ! command -V pidof; do sleep 1; done',),).toBe(false,);
            expect(waitsOnProcessName('while command -v pgrep; do sleep 1; done "unterminated',),)
              .toBe(false,);
          },
        },),
        it({
          name: 'allows straight-line pgrep',
          fn: async function testStraightLinePgrep() {
            expect(waitsOnProcessName('pgrep --list-full --full build',),).toBe(false,);
          },
        },),
        it({
          name: 'allows pgrep inside a for loop',
          fn: async function testForLoopPgrep() {
            expect(waitsOnProcessName('for name in a b; do pgrep "$name"; done',),).toBe(false,);
          },
        },),
        it({
          name: 'allows pgrep after a finished loop',
          fn: async function testPgrepAfterLoop() {
            expect(waitsOnProcessName('while read -r line; do echo "$line"; done < in; pgrep x',),)
              .toBe(false,);
          },
        },),
        it({
          name: 'allows PID-based waiting loops',
          fn: async function testPidWait() {
            expect(waitsOnProcessName('while kill -0 "$pid"; do sleep 1; done',),).toBe(false,);
            expect(waitsOnProcessName('timeout 600 tail --pid=123 --follow /dev/null',),).toBe(false,);
          },
        },),
        it({
          name: 'allows prose mentioning pgrep inside a loop',
          fn: async function testProseInLoop() {
            expect(waitsOnProcessName('while read -r l; do echo "use pgrep later"; done < in',),)
              .toBe(false,);
          },
        },),
        it({
          name: 'allows pgrep named only in a function body outside any loop',
          fn: async function testFunctionBodyOutsideLoop() {
            expect(waitsOnProcessName('f(){ pgrep x; }; f',),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a process-name wait in a loop the parser cannot read',
          fn: async function testUnparsableLoop() {
            expect(waitsOnProcessName('until ! pgrep x; do',),).toBe(true,);
            expect(waitsOnProcessName('until ! pgrep -f build; do sleep 1; done "unterminated',),)
              .toBe(true,);
            expect(waitsOnProcessName('while pgrep --full build >/dev/null; do sleep 1; done "unterminated',),)
              .toBe(true,);
            expect(waitsOnProcessName('while true; do pgrep -f build || break; sleep 1; done "unterminated',),)
              .toBe(true,);
          },
        },),
        it({
          name: 'refuses a process-name wait behind a wrapper in a command the parser cannot read',
          fn: async function testUnparsableWrappedWait() {
            expect(waitsOnProcessName('env pgrep -f build "unterminated',),).toBe(true,);
            expect(
              waitsOnProcessName("timeout 60 bash -c 'until ! pgrep -f build; do sleep 1; done' \"unterminated",),
            )
              .toBe(true,);
            expect(waitsOnProcessName('eval while pgrep -f build; do sleep 1; done "unterminated',),).toBe(true,);
          },
        },),
        it({
          name: 'refuses a lookup command behind a redirection in a command the parser cannot read',
          fn: async function testUnparsableRedirect() {
            expect(waitsOnProcessName('while >/dev/null pgrep -f build; do sleep 1; done "unterminated',),)
              .toBe(true,);
            expect(waitsOnProcessName('while 2>/dev/null pidof build; do sleep 1; done "unterminated',),)
              .toBe(true,);
            expect(waitsOnProcessName('while pgrep</dev/null -f build; do sleep 1; done "unterminated',),)
              .toBe(true,);
          },
        },),
        it({
          name: 'refuses a lookup behind a descriptor redirection or a joined line in a command the parser cannot read',
          fn: async function testUnparsableJoinedSpellings() {
            expect(waitsOnProcessName('while >&2 pgrep -f build; do sleep 1; done "unterminated',),)
              .toBe(true,);
            expect(waitsOnProcessName('while pg\\\nrep -f build; do sleep 1; done "unterminated',),)
              .toBe(true,);
            expect(waitsOnProcessName("while $'pgrep' -f build; do sleep 1; done \"unterminated",),)
              .toBe(true,);
          },
        },),
        it({
          name: 'refuses a lookup written below a quote the command never closes',
          fn: async function testUnparsableUnclosedQuote() {
            expect(
              waitsOnProcessName("cat <<'EOF'\ndon't\nEOF\nwhile pgrep x; do sleep 1; done \"unterminated",),
            )
              .toBe(true,);
            expect(
              waitsOnProcessName('echo don\'t && while pgrep x; do sleep 1; done "unterminated',),
            )
              .toBe(true,);
          },
        },),
        it({
          name: 'refuses a lookup command the parser cannot read outside any visible loop',
          fn: async function testUnparsableStraightLineLookup() {
            expect(waitsOnProcessName('pgrep -af build "unterminated',),).toBe(true,);
          },
        },),
        it({
          name: 'refuses a lookup command the parser cannot read inside a here-document body',
          fn: async function testUnparsableHeredocBody() {
            expect(
              waitsOnProcessName('cat <<EOF\nwhile pgrep x; do sleep 1; done\nEOF\necho "unterminated',),
            )
              .toBe(true,);
          },
        },),
        it({
          name: 'allows prose naming a lookup command in a command the parser cannot read',
          fn: async function testUnparsableProse() {
            expect(waitsOnProcessName('printf pgrep pidof "unterminated',),).toBe(false,);
            expect(waitsOnProcessName('echo "use pgrep in a while loop',),).toBe(false,);
          },
        },),
        it({
          name: 'allows a shell word carrying a lookup as an argument, not as the program',
          fn: async function testUnparsableShellWordArgument() {
            expect(waitsOnProcessName('printf bash -c pgrep "unterminated',),).toBe(false,);
            expect(waitsOnProcessName('echo bash -c "pgrep x" "unterminated',),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'PROCESS_NAME_WAIT_BAN_REASON',
      children: [
        it({
          name: 'names the self-match cause and the PID-based replacements',
          fn: async function testBanReason() {
            expect(PROCESS_NAME_WAIT_BAN_REASON.includes('wrapper',),).toBe(true,);
            expect(PROCESS_NAME_WAIT_BAN_REASON.includes('tail --pid=<pid>',),).toBe(true,);
            expect(PROCESS_NAME_WAIT_BAN_REASON.includes('systemd-run --user --wait',),).toBe(true,);
          },
        },),
        it({
          name: 'says a command it cannot parse is refused on the lookup command alone',
          fn: async function testBanReasonUnparsable() {
            expect(PROCESS_NAME_WAIT_BAN_REASON.includes('cannot parse',),).toBe(true,);
          },
        },),
        it({
          name: 'shows the long-run unit with memory, CPU, task and disk-weight limits and a disk weight of 10',
          fn: async function testBanReasonLimits() {
            for (const property of ['MemoryMax=', 'CPUQuota=', 'TasksMax=',])
              expect(PROCESS_NAME_WAIT_BAN_REASON.includes(`--property=${property}`,),).toBe(true,);
            expect(PROCESS_NAME_WAIT_BAN_REASON.includes('--property=IOWeight=10',),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
