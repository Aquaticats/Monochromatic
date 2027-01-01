// guard control for inspect-language-confinement.
import { join } from 'node:path';
import { pathExists } from './async-file-system.ts';
import {
  readFile,
  readdir,
  rm,
  writeFile
} from 'node:fs/promises';
import { randomBytes } from 'node:crypto';
import {
  homeWriteControl,
  isEmptyDirectoryDifference
} from './home-write-control.ts';
import {
  base,
  VALUE_4
} from './inspect-language-confinement.fixtures.ts';
import {
  snapshot,
  treeDiff,
  probeDocuments,
  type ProbeDocument
} from './inspect-language-confinement.observation-helpers.ts';
import { home } from './inspect-language-confinement.environment.ts';
import { record } from './inspect-language-confinement.summary-and-verdicts.ts';
import { rustCase } from './inspect-language-confinement.rust-case.ts';
import { tsCase } from './inspect-language-confinement.ts-case.ts';

/**
 The entry function.

 @param documents - The probe documents.

 @returns The entry result.
 */
function entry({
  documents,
  who,
  label
}: {
  readonly documents: readonly ProbeDocument[];
  readonly who: string;
  readonly label: string
}): boolean {
  /**
   The matching entry or undefined.
   */
  const result = documents.find(function findDocument(document) {
    return document.who === who;
  })
    ?.results
    .find(function findLabel(labelEntry) { return labelEntry.label === label; });
  return result?.ok === true;
}
// region guard control: the same fixtures without the wrapper must change the project tree.
{
  /**
   The home before control value.
   */
  const homeBeforeControl = await snapshot(home);
  /**
   The rust value.
   */
  const rust = (await rustCase({
    name: 'rust-unconfined',
    unconfined: true
  }));
  /**
   The ts value.
   */
  const ts = (await tsCase({
    name: 'ts7-unconfined',
    unconfined: true
  }));
  /**
   The rust difference value.
   */
  const rustDifference = treeDiff({
    before: rust.before,
    after: rust.after
  });
  /**
   The ts difference value.
   */
  const tsDifference = treeDiff({
    before: ts.before,
    after: ts.after
  });
  /**
   The home difference value.
   */
  const homeDifference = treeDiff({
    before: homeBeforeControl,
    after: await snapshot(home)
  });
/**
   Unconfined, every probe reports into the harness's cache directory.
   */
  const controlCache = join(
    base,
    'app-cache'
  );
  /**
   The documents value.
   */
  const documents = (await probeDocuments(controlCache));
  
  /**
   The cargo config value.
   */
  const cargoConfig = join(
    home,
    '.cargo',
    'config.toml'
  );
  /**
   The build dir in home value.
   */
  const buildDirInHome = (await pathExists(cargoConfig))
    && (await readFile(
      cargoConfig,
      'utf8'
    ))
      .includes('build-dir');
/**
   A probe file proves the snapshot comparator itself, whatever cargo did on this host.
   */
  const probeName = `.confinement-home-probe-${
     randomBytes(VALUE_4)
       .toString('hex')}`;
  /**
   The probe path value.
   */
  const probePath = join(
    home,
    probeName
  );
  /**
   The before probe value.
   */
  const beforeProbe = await snapshot(home);
  (await writeFile(
    probePath,
    'probe\n'
  ));
  /**
   The probe difference value.
   */
  const probeDifference = treeDiff({
    before: beforeProbe,
    after: await snapshot(home)
  });
  (await rm(probePath));
  /**
   The home control value.
   */
  const homeControl = homeWriteControl({
    buildDirInHome,
    homeDifference,
    probeDifference
  });
  /**
   The control npm value.
   */
  const controlNpm = join(
    base,
    'control-npm-cache'
  );
  (await record({
    name: 'guard-control-unconfined',
    checks: [
      [
        'without the wrapper the Rust project tree changed',
        !isEmptyDirectoryDifference(rustDifference)
      ],
      [
        'without the wrapper the TypeScript project tree changed',
        !isEmptyDirectoryDifference(tsDifference)
      ],
      [
        'the Node probe can see a project write when one is possible',
        entry({
          documents,
          who: 'build-script-child',
          label: 'project.create'
        }) && entry({
          documents,
          who: 'ts7-launcher',
          label: 'project.create'
        })
      ],
      [
        'the reachability probe can see the loopback listener when the network is shared',
        entry({
          documents,
          who: 'ts7-launcher',
          label: 'reach.tcp.loopback-listener'
        })
      ],
      [
        homeControl.check,
        homeControl.passed
      ],
      [
        'the acquisition check can see type acquisition when it is not switched off',
        (await pathExists(join(
          controlCache,
          'typescript'
        ))) || ((await pathExists(controlNpm)) && ((await readdir(controlNpm)).length > 0))
      ],
    ],
    extra: {
      rustDifference,
      tsDifference,
      homeDifference: {
        added: homeDifference.added
          .length,
        changed: homeDifference.changed
          .length
      },
      probeDifference: {
        added: probeDifference.added
          .length,
        removed: probeDifference.removed
          .length,
        changed: probeDifference.changed
          .length
      },
      controlProbes: documents.map(function mapDocument(document) { return ({
        who: document.who,
        passed: document.results
          .filter(function filterResult(result) { return result.ok === true; })
          .map(function mapResult(result) { return result.label; })
      }); })
    }
  }));
}
// endregion
