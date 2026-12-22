#!/usr/bin/env node

/**
 Stand-in for pnpm in the README recordings: answers only the commands the
 scenarios need, with sample data, and says so on every visible run.

 @module
 */

import {
  appendFile,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

/**
 Loopback registry URL the stand-in reports to pnpm config queries.
 */
const REGISTRY_URL = 'http://127.0.0.1:8123/\n';

/**
 Exit status of the strict release-age and peer-dependency failures.
 */
const FAILURE_EXIT_CODE = 1;

/**
 Exit status for a command the stand-in does not answer.
 */
const UNKNOWN_COMMAND_EXIT_CODE = 2;

/**
 Writes one line to standard error.

 @param text - line content without its newline
 */
function writeStderr(text: string,): void {
  process.stderr
    .write(`${text}\n`,);
}

/**
 Writes JSON to standard output without a trailing newline.

 @param value - answer object the diagnosis reads
 */
function writeJson(value: unknown,): void {
  process.stdout
    .write(JSON.stringify(value,),);
}

/**
 Arguments after the program name.
 */
const args = process.argv
  .slice(2,);
/**
 Failure mode selected by the scenario shell start-up, when one does.
 */
const failure = process.env
  .DEPS_UPDATE_STANDIN_FAILURE;

writeStderr('pnpm (stand-in): sample answers for this recording',);

if ((args[0] === 'update') && args.includes('--recursive',)
  && args.includes('--no-save',)) {
  if (failure === 'peer') {
    // Copied from the real pnpm 12.4.2 failure captured in
    // doc/troubleshooting/pnpm-update-no-save-strict-release-age.md, section
    // "Verified workarounds", with the invented peer package name.
    writeStderr('Progress: resolved 0, reused 688, downloaded 0, added 0, done',);
    writeStderr('[ERR_PNPM_PEER_DEP_ISSUES] Unmet peer dependencies',);
    writeStderr('\u2715 missing peer @invented/plume',);
  }
  else {
    // Copied from the real pnpm 12.4.2 refusal captured in
    // doc/troubleshooting/pnpm-update-no-save-strict-release-age.md, section
    // "Symptom".
    writeStderr('Progress: resolved 0, reused 496, downloaded 0, added 0',);
    writeStderr('Error: ERR_PNPM_STRICT_MIN_RELEASE_AGE_REQUIRES_SAVE',);
    writeStderr('',);
    writeStderr('  \u00D7 updating dependencies',);
    writeStderr(
      '  \u2570\u2500\u25B6 minimumReleaseAgeStrict cannot be combined with --no-save: approval would require writing to',
    );
    writeStderr('      minimumReleaseAgeExclude in pnpm-workspace.yaml, which --no-save prevents.',);
    writeStderr('  help: Drop --no-save so the exclude list can be persisted, or set minimumReleaseAgeStrict: false.',);
  }
  process.exitCode = FAILURE_EXIT_CODE;
}
else if ((args[0] === 'list') && args.includes('--json',)) {
  writeJson([
    {
      name: 'invented-workspace',
      version: '0.0.0',
      path: process.cwd(),
      private: true,
    },
    {
      name: '@invented/agent-core',
      version: '1.4.0',
      path: join(
        process.cwd(),
        'package/agent-core',
      ),
      private: true,
    },
    {
      name: '@invented/agent-cli',
      version: '1.4.0',
      path: join(
        process.cwd(),
        'package/agent-cli',
      ),
      private: true,
    },
  ],);
}
else if ((args[0] === 'config') && (args[1] === 'get')) {
  process.stdout
    .write(REGISTRY_URL,);
}
else if ((args[0] === 'update') && args.includes('--lockfile-only',)) {
  /**
   Path of the copied workspace manifest the loose resolution edits.
   */
  const manifestPath = join(
    process.cwd(),
    'pnpm-workspace.yaml',
  );
  /**
   Copied manifest text before pnpm appends its picks.
   */
  const manifest = await readFile(
    manifestPath,
    'utf8',
  );
  if (!manifest.includes('@invented/rocket@1.4.0',)) {
    await appendFile(
      manifestPath,
      "  - '@invented/rocket@1.4.0'\n",
    );
  }
}
else if ((args[0] === 'why') && args.includes('--json',)) {
  writeJson([
    {
      name: '@invented/rocket',
      version: '1.4.0',
      dependents: [
        {
          name: '@invented/agent-core',
          version: '1.4.0',
        },
        {
          name: '@invented/agent-cli',
          version: '1.4.0',
        },
      ],
    },
  ],);
}
else {
  writeStderr(`pnpm (stand-in): unexpected command ${args.join(' ',)}`,);
  process.exitCode = UNKNOWN_COMMAND_EXIT_CODE;
}
