#!/usr/bin/env node
/**
 Run the full suite by default, or one explicitly named slice in the same isolated source snapshot.
 Throws when more than one filter is given or the run fails.
 */
import {
  cp,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  diskCrateRepository,
  pathDependencyClosureOfCrate,
} from '../../../container-limit/core/src/crate-path-dependency-mounts.ts';

import {
  diskWeightArguments,
  runCaptured,
} from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';

// The gate image runs the suite with the runner the git-policy/cli gate pins by version and checksum.
import { copyNextest } from '@monochromatic-dev/test-container-core/ts/native-nextest-snapshot.ts';
import {
  refusePinnedBase,
  type TestBaseImage,
  testBaseImage,
} from './base-image.ts';

/**
 Scratch lives inside the package's gitignored node_modules/.monochromatic, never the system temporary directory,
 whose backing device is unknowable.
 */
const scratchBase = join(
  import.meta.dirname,
  '..',
  'node_modules',
  '.monochromatic',
  'monochromatic-lint',
);

/**
 Crate entries the snapshot copies from this package and from the JSONC editing crate.
 */
const copiedNames: readonly string[] = [
  'Cargo.toml',
  'Cargo.lock',
  'BUILD',
  'src',
  'fixtures',
  // Read at compile time by the control that the permitted-word list in `README.md` is the crate's.
  'README.md',
];

/**
 Build the snapshot image from the package sources and run the suite, or one nextest test-name filter, in it.

 @param source - the package directory whose sources the snapshot copies

 @param context - the build context directory to fill

 @param testImage - the name the snapshot image gets

 @param base - the CachyOS image this host's CPU runs, which the build takes as its `CACHYOS_IMAGE` argument

 @param filter - the nextest test-name filter, or nothing for the full suite

 @throws Error when vendoring, the image build or the container run fails

 @example
 ```ts
 await buildAndRun({ source: process.cwd(), context, testImage });
 ```
 */
async function buildAndRun({
  source,
  context,
  testImage,
  base,
  filter,
}: {
  readonly source: string;
  readonly context: string;
  readonly testImage: string;
  readonly base: TestBaseImage;
  readonly filter?: string;
}): Promise<void> {
  await Promise.all(
    copiedNames.flatMap(function copyOf(name) {
      return [
        cp(
          join(
            source,
            name,
          ),
          join(
            context,
            'monochromatic-lint',
            name,
          ),
          { recursive: true },
        ),
        cp(
          resolve(
            source,
            '../../jsonc-edit/core-rust',
            name,
          ),
          join(
            context,
            'jsonc-edit',
            name,
          ),
          { recursive: true },
        ),
      ];
    }),
  );
  /**
   Repository root above the package folder.
   */
  const repositoryRoot = resolve(
    source,
    '../../..',
  );
  /**
   Repository files read from the checkout.
   */
  const repository = diskCrateRepository({ root: repositoryRoot, },);
  /**
   Relative path from the repository root to the crate folder.
   */
  const relativeFolder = relative(
    repositoryRoot,
    source,
  );
  /**
   Repository-relative folder of the crate under test, with `/` separators.
   */
  const crateFolder = relativeFolder.replaceAll(
    sep,
    '/',
  );
  /**
   Files a path-dependency crate brings into the test context.
   */
  const dependencyFiles = [
    'Cargo.toml',
    'Cargo.lock',
    'build.rs',
    'src',
    'tests',
    'fixtures',
    'data',
    '.cargo',
    'README.md',
    'LICENSES',
  ];
  /**
   Containerfile lines that copy path-dependency crates into the image.
   */
  const dependencyCopyLines: string[] = [];
  /**
   Copies of path-dependency crates still to finish.
   */
  const dependencyCopies: Promise<void>[] = [];
  for (const dependency of pathDependencyClosureOfCrate({
    crate: crateFolder,
    repository,
  })) {
    if ((dependency === '')
      || (dependency === 'package/linter/monochromatic-lint')
      || (dependency === 'package/jsonc-edit/core-rust')) continue;
    /**
     Host folder of the dependency package.
     */
    const dependencySource = join(
      repositoryRoot,
      dependency,
    );
    for (const name of dependencyFiles.filter(function present(file) {
      return repository.hasFile(`${dependency}/${file}`,);
    },)) {
      dependencyCopies.push(cp(
        join(
          dependencySource,
          name,
        ),
        join(
          context,
          dependency,
          name,
        ),
        { recursive: true, },
      ),);
    }
    dependencyCopyLines.push(`COPY ${dependency} /work/${dependency}`);
  }
  await Promise.all(dependencyCopies,);
  /**
   Where `cargo vendor` places the dependency sources inside the context.
   */
  const vendorPath = join(
    context,
    'vendor',
  );
  /**
   What the offline vendoring left behind: the source mapping on standard output.
   */
  const vendor = await runCaptured({
    program: 'cargo',
    args: [
      'vendor',
      '--locked',
      '--offline',
      '--versioned-dirs',
      vendorPath,
    ],
    capture: true,
  });
  if (vendor.status !== 0) throw new Error(`Cargo vendor failed: ${vendor.stderr}`);
  /**
   The Cargo configuration that maps the vendored sources to their place in the image.
   */
  const config = vendor.stdout
    .replaceAll(
    JSON.stringify(vendorPath),
    '"/work/vendor"',
    );
  if (!config.includes('directory = "/work/vendor"'))
    throw new Error('Cargo vendor did not emit the expected source mapping');
  await mkdir(
    join(
      context,
      'cargo-config',
    ),
    { recursive: true },
  );
  await writeFile(
    join(
      context,
      'cargo-config/config.toml',
    ),
    config,
  );
  await cp(
    resolve(
      source,
      '../../../clippy.toml',
    ),
    join(
      context,
      'clippy.toml',
    ),
  );
  // The registry guard test validates the repository's own configuration, so the snapshot carries it.
  await cp(
    resolve(
      source,
      '../../../monochromatic-lint.config.jsonc',
    ),
    join(
      context,
      'monochromatic-lint.config.jsonc',
    ),
  );
  /**
   Text of the test image's Containerfile, refused before podman reads it when its base is pinned.
   */
  const containerfile = (await readFile(
    join(
      source,
      'test.Containerfile',
    ),
    'utf8',
  )).replace(
    '\nWORKDIR ',
    `${dependencyCopyLines.length === 0 ? '' : `\n${dependencyCopyLines.join('\n',)}`}\nWORKDIR `,
  );
  refusePinnedBase({
    containerfile: 'test.Containerfile',
    text: containerfile,
  },);
  await writeFile(
    join(
      context,
      'Containerfile',
    ),
    containerfile,
  );
  await copyNextest({ context });
  /**
   What the image build left behind.
   */
  const build = await runCaptured({
    program: process.execPath,
    args: [
      // The shared builder mounts a `pacman` that tries another mirror when one lacks a file.
      resolve(
        source,
        '../../test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts',
      ),
      '--image',
      testImage,
      '--containerfile',
      join(
        context,
        'Containerfile',
      ),
      '--context',
      context,
      // The builder compares build arguments only, and the sources come from the context: podman's layer cache decides.
      '--force',
      '--bounding-flag=--memory=2g',
      '--bounding-flag=--cpu-period=100000',
      '--bounding-flag=--cpu-quota=200000',
      '--',
      // The package manager step that installs the Rust toolchain reads the network on a cold layer cache; every
      // step after it copies files, and the run itself stays `--network=none`.
      '--pull=never',
      ...base.buildArguments,
    ],
    capture: false,
  });
  if (build.status !== 0) throw new Error(`Container build failed: ${build.status}`);
  /**
   What the test container left behind.
   */
  const run = await runCaptured({
    program: 'podman',
    args: [
      'run',
      '--rm',
      '--init',
      '--network=none',
      '--memory=2g',
      '--cpus=2',
      '--pids-limit=128',
      ...diskWeightArguments(),
      testImage,
      ...(filter === undefined ? [] : [
        'cargo',
        'nextest',
        'run',
        '--offline',
        '--locked',
        '--all-targets',
        filter,
      ]),
    ],
    capture: false,
  });
  if (run.status !== 0) throw new Error(`Container test failed: ${run.status}`);
}

/**
 The optional nextest test-name filter, then anything extra, which is rejected.
 */
const [filter, ...extra] = process.argv
  .slice(2);
if (extra.length > 0) throw new Error('Expected at most one nextest test-name filter');
await mkdir(
  scratchBase,
  { recursive: true },
);
/**
 The disposable build context, removed when this function ends.
 */
await using context = await mkdtempDisposable(join(
  scratchBase,
  'monochromatic-lint-test-',
));
/**
 The CachyOS image this host's CPU runs, pulled once so the build starts from the registry's current `latest` tag.
 */
const base = await testBaseImage();
console.log(`Test image base ${base.image} (${base.id}).`,);
await buildAndRun({
  source: process.cwd(),
  context: context.path,
  base,
  // Concurrent worktrees set MONOCHROMATIC_LINT_IMAGE_TAG so one snapshot never runs another's image.
  testImage: `localhost/monochromatic-lint-test:${process.env
    .MONOCHROMATIC_LINT_IMAGE_TAG
    ?? 'development'}`,
  ...(filter === undefined ? {} : { filter }),
});
