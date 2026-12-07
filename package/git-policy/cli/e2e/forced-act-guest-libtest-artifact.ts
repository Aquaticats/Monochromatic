/**
 The executable `cargo` reported for the library's test target, read out of the container build's own JSON lines.

 `cargo zigbuild` refuses `--no-run`, so the container builds the library's test target through the words that select test
 targets, and `--message-format=json` is what says where the binary it wrote stands. This module is that reading alone,
 apart from the helper that starts the container, packs the binary and pushes it, so each file stays inside the linter's
 line budget.
 */

import { GuestDriverError, } from '../bin/mvm-guest-error.ts';

/**
 What the reading wants out of `cargo`'s own messages: one target's path, and nothing else.
 */
type TheBuiltTarget = {
  /**
   The path the built target stands at, which `cargo` reports for a target a program can start.
   */
  readonly executable: string;
};

/**
 What:
  Whether one message `cargo` wrote is the library's own test target, built and given a path to start.
 Why:
  `cargo` writes one JSON line per artifact and a run of progress lines between them,
  and the library's test target is the one artifact whose own kind is `lib`:
  the crate's two integration test targets are kinds `test`,
  and their paths would run tests that are not this arm.
 Narrowed by `in`:
  the message arrives as parsed JSON,
  so every field is read by its own name and checked before it is used,
  and a message of another shape leaves the reading with nothing rather than with a guess.

 @param value - one parsed line `cargo` wrote

 @returns true for the artifact this module packs

 @example
 ```ts
 isTheLibraryTestArtifact({ reason: 'compiler-artifact', executable: '/x/git_policy_cli-1', target: { kind: ['lib'] } }); // true
 ```
 */
function isTheLibraryTestArtifact(value: unknown,): value is TheBuiltTarget {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if (!('reason' in value))
    return false;
  if (value.reason !== 'compiler-artifact')
    return false;
  if (!('executable' in value))
    return false;
  if ((typeof value.executable) !== 'string')
    return false;
  if (!('target' in value))
    return false;
  /**
   The message's own target, which holds the kind read next.
   */
  const target: unknown = value.target;
  if ((typeof target) !== 'object')
    return false;
  if (target === null)
    return false;
  if (!('kind' in target))
    return false;
  /**
   The target's own kinds, one of which is `lib` for the library and `test` for an integration test.
   */
  const kind: unknown = target.kind;
  if (!Array.isArray(kind))
    return false;
  return kind
    .includes('lib',);
}

/**
 What the artifact line opens with: `cargo` writes one compact JSON object per line, and only an artifact's own reason
 stands first in the ones this reading parses.

 Those lines are parsed rather than every line that begins with a brace, so a progress line that happens to open with one
 is a line the reading passes over instead of a parse error.
 */
const THE_ARTIFACT_LINE_OPENS = '{"reason":"compiler-artifact"';

/**
 The executable `cargo` reported for the library's test target.

 @param buildLog - the container build's whole output, both streams

 @param logName - the log's own name, which the refusal names

 @returns the path `cargo` gave, as the container holds it

 @throws GuestDriverError when the log holds no such artifact, or holds a line this reading cannot parse

 @example
 ```ts
 const built = executableOf({ buildLog: await readFile('/logs/host-libtest-build.log', 'utf8'), logName: 'host-libtest-build.log' });
 ```
 */
export function executableOf({
  buildLog,
  logName,
}: {
  readonly buildLog: string;
  readonly logName: string;
},): string {
  /**
   Every artifact of the log that is the library's test target, in the order `cargo` wrote them.
   */
  const artifacts: readonly TheBuiltTarget[] = buildLog
    .split('\n',)
    .filter(function isAnArtifactLine(line: string,): boolean {
      return line
        .startsWith(THE_ARTIFACT_LINE_OPENS,);
    },)
    .map(function parsed(line: string,): unknown {
      try {
        return JSON.parse(line,) as unknown;
      }
      catch (error) {
        // A line this reading cannot parse is a line its own reading of `cargo` is wrong about, so it is refused with the
        // line in the sentence rather than passed over as a message of another kind.
        throw new GuestDriverError(
          `cargo wrote an artifact line this reading cannot parse: ${line}`,
          { cause: error, },
        );
      }
    },)
    .filter(isTheLibraryTestArtifact,);
  /**
   The last one, which is the path a rebuild reported: a second build of one target writes the same path.
   */
  const [found] = artifacts
    .slice(-1,);
  if (found === undefined) {
    throw new GuestDriverError(
      `the container's build reported no executable for the library's test target, so there is no binary for the arm to start; the whole of its output is in ${logName}`,
    );
  }
  return found.executable;
}
