/**
 How a release binary proves that it starts and is the release it was built as, for the binary just built and for the one
 extracted from its archive: by its version line, or by the Git wrapper's own checks.

 @module
 */

/**
 The check kinds a matrix entry may name, the same names `package/crate-release/cli/src/constants.ts` holds.
 */
export const SMOKE_KINDS = [
  'version-line',
  'version-then-shadowed-tools',
  'version-json-line',
  'git-policy-release-smoke',
] as const;

/**
 One check kind.
 */
export type SmokeKind = typeof SMOKE_KINDS[number];

/**
 Manifest of the program that checks the Git wrapper's executable.
 */
const GIT_POLICY_SMOKE_MANIFEST = 'package/git-policy/cli.container-tests/Cargo.toml';

/**
 What `cargo` is asked for to check one Git wrapper executable.

 @param binary - Path of the executable

 @param version - Release version it must report

 @returns The arguments of the `cargo run` command the workflow's own smoke step runs on the built executable

 @example
 ```ts
 gitPolicySmokeArguments({ binary: 'target/release/monochromatic-git-policy-cli', version: '1.0.0', },);
 ```
 */
export function gitPolicySmokeArguments(
  {
    binary,
    version,
  }: {
    readonly binary: string;
    readonly version: string;
  },
): readonly string[] {
  return [
    'run',
    '--locked',
    '--quiet',
    '--manifest-path',
    GIT_POLICY_SMOKE_MANIFEST,
    '--bin',
    'release_smoke',
    '--',
    '--binary',
    binary,
    '--version',
    version,
  ];
}

/**
 Whether the line a binary printed for `--version` is the line its release must print.

 @param kind - The check kind, one of the three version kinds

 @param bin - Binary name

 @param version - Release version

 @param line - What the binary printed, without trailing line breaks

 @returns The line that was wanted, when the printed one is not it; nothing when it passes

 @example
 ```ts
 versionLineFault({ kind: 'version-line', bin: 'a', version: '1.0.0', line: 'a 1.0.0', },);
 ```
 */
export function versionLineFault(
  {
    kind,
    bin,
    version,
    line,
  }: {
    readonly kind: Exclude<SmokeKind, 'git-policy-release-smoke'>;
    readonly bin: string;
    readonly version: string;
    readonly line: string;
  },
): string | undefined {
  /**
   The start every kind shares.
   */
  const named = `${bin} ${version}`;
  if (kind === 'version-line')
    return line === named ? undefined : named;
  if (kind === 'version-then-shadowed-tools') {
    /**
     Since search-shadow 0.2.1 the line goes on to name the shadowed tools.
     */
    const start = `${named}, a shadow of `;
    return line.startsWith(start,) ? undefined : `${start}...`;
  }
  /**
   Every line of the file-enforcer CLI is one JSON object, so the version sits inside one.
   */
  const inside = `${named}"`;
  return (line.includes('"type":"version"',) && line.includes(inside,))
    ? undefined
    : `a JSON line with "type":"version" and ${inside}`;
}
