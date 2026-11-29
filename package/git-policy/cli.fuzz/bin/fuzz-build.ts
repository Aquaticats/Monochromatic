/**
 Build the instrumented fuzz targets with a read-only compiler inside bounded containers.

 The compiler is a separate read-only input mounted only while compiling; fuzz execution never sees it.
 */
import {
  copyFile,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join } from 'node:path';

import {
  copyNextest,
  nextestCopyLines
} from '../../cli/bin/native-nextest-snapshot.ts';
import {
  buildLimitArguments,
  defaultContainerLimits,
  parallelJobs,
} from '../../cli/bin/container-limits.ts';
import {
  type FuzzBaseImage,
  baseImageInstructions,
  refusePinnedContainerfile,
} from '../../cli/bin/native-fuzz-base-image.ts';
import {
  createContainer,
  NativeVerificationError,
  runCommand,
} from '../../cli/bin/native-verification-process.ts';
import {
  buildImage,
  buildLimits,
} from './fuzz-images.ts';
import {
  copyInputs,
  executable,
} from './fuzz-inputs.ts';
import { targets } from './fuzz-options.ts';

/**
 Run `cargo vendor` and map the vendored directory to its path inside the build image.

 @param context - build context directory
 
 @returns the Cargo source configuration for the image
 */
async function vendoredConfig(context: string): Promise<string> {
  /**
   Result of `cargo vendor`, whose standard output is the source configuration for the host path.
   */
  const vendor = await runCommand({
    command: 'cargo',
    args: [
      'vendor',
      '--locked',
      '--offline',
      '--versioned-dirs',
      join(
        context,
        'vendor',
      ),
    ],
    capture: true,
  });
  /**
   The configuration rewritten to the vendor directory inside the image.
   */
  const config = vendor.stdout
    .replaceAll(
    JSON.stringify(join(
      context,
      'vendor',
    )),
    '"/work/vendor"',
    );
  if (!config.includes('directory = "/work/vendor"'))
    throw new NativeVerificationError('Cargo vendor did not emit the expected source directory mapping.');
  return config;
}

/**
 Write the Containerfile of the build image and build it.

 The base is the CachyOS image the resolver names on its latest tag, so the build names it through the
 `CACHYOS_IMAGE` argument and this step is the campaign's only one that needs the network: the image carries no
 compiler, and the instrumented build links with one.

 @param context - build context directory holding the copied inputs

 @param base - the resolved base image and the arguments that hand it to the Containerfile
 */
async function buildImageFrom({
  context,
  base,
}: {
  readonly context: string;
  readonly base: FuzzBaseImage;
}): Promise<void> {
  /**
   The Containerfile text, checked against the record's base rule before podman reads it.
   */
  const text = [
    '# The base is the CachyOS image the resolver names on its latest tag; the compiler is a separate read-only input.',
    ...baseImageInstructions(),
    '# The instrumented build links with the image toolchain: libfuzzer-sys compiles its bundled C++ through the cc',
    '# crate and links libstdc++ (its build.rs: build.cpp(true) and build.std("c++17")), and rustc links through cc.',
    '# Arch keeps the C++ compiler out of base-devel, so g++ is named beside it. Nothing is pinned: these are pacman',
    '# current packages, as the gate base installs its own (doc/decision/container-base-distro.md).',
    'RUN --mount=type=cache,target=/var/cache/pacman/pkg,sharing=locked \\',
    '    ["pacman", "--disable-sandbox", "--sync", "--refresh", "--sysupgrade", "--noconfirm", "--needed", \\',
    '     "base-devel", "g++"]',
    'COPY package /work/package',
    'COPY vendor /work/vendor',
    'COPY .cargo /work/.cargo',
    'COPY cargo-fuzz /usr/local/cargo/bin/cargo-fuzz',
    'RUN ["cargo-fuzz", "--version"]',
    ...nextestCopyLines(),
    'WORKDIR /work/package/git-policy/cli.fuzz',
    `ENV CARGO_BUILD_JOBS=${String(parallelJobs(defaultContainerLimits))} CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0`,
    'ENV PATH="/toolchain/bin:/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"',
    'ENV RUSTC="/toolchain/bin/rustc" RUSTDOC="/toolchain/bin/rustdoc"',
    '',
  ].join('\n');
  refusePinnedContainerfile({
    containerfile: 'Containerfile',
    text,
  });
  await writeFile(
    join(
      context,
      'Containerfile',
    ),
    text,
  );
  await runCommand({
    command: 'podman',
    args: [
      'build',
      '--pull=never',
      ...base.buildArguments,
      ...buildLimitArguments(defaultContainerLimits),
      '--tag',
      buildImage,
      context,
    ],
  });
}

/**
 Generator controls and Clippy prove the invariants are reached before any fuzzing result is trusted.

 @param compilerMount - `podman run` options that mount the read-only compiler
 */
async function proveGeneratorControls(compilerMount: readonly string[]): Promise<void> {
  /**
   The `podman run` arguments both proof steps share, up to `cargo`.
   */
  const prefix = [
    'run',
    '--rm',
    ...buildLimits,
    ...compilerMount,
    buildImage,
    'cargo',
  ];
  await runCommand({
    command: 'podman',
    args: [
      ...prefix,
      'nextest',
      'run',
      '--lib',
      '--offline',
      '--locked',
    ],
  });
  await runCommand({
    command: 'podman',
    args: [
      ...prefix,
      'clippy',
      '--lib',
      '--offline',
      '--locked',
      '--',
      '-D',
      'warnings',
    ],
  });
}

/**
 Build the AddressSanitizer targets in a container and copy their binaries into the context.

 @param context - build context

 @param evidence - evidence directory receiving the container state

 @param compilerMount - read-only compiler mount

 @throws NativeVerificationError when the instrumented build exits nonzero
 */
async function compileTargets({
  context,
  evidence,
  compilerMount,
}: {
  readonly context: string;
  readonly evidence: string;
  readonly compilerMount: readonly string[];
}): Promise<void> {
  /**
   The build container, kept until its binaries are copied out and then removed.
   */
  await using container = await createContainer({
    args: [
      'create',
      ...buildLimits,
      ...compilerMount,
      buildImage,
      'cargo',
      'fuzz',
      'build',
      '--fuzz-dir',
      '.',
      '--sanitizer',
      'address',
      '--target',
      'x86_64-unknown-linux-gnu',
      '--target-dir',
      '/work/build',
    ],
  });
  /**
   Outcome of the instrumented build, whose failure is reported after the container state is retained.
   */
  const built = await runCommand({
    command: 'podman',
    args: [
      'start',
      '--attach',
      container.id,
    ],
    allowFailure: true,
  });
  /**
   The container's state, kept as evidence whether or not the build passed.
   */
  const state = await runCommand({
    command: 'podman',
    args: [
      'inspect',
      '--format',
      '{{json .State}}',
      container.id,
    ],
    capture: true,
  });
  await writeFile(
    join(
      evidence,
      'build-state.json',
    ),
    state.stdout,
  );
  if (built.status !== 0)
    throw new NativeVerificationError(`Instrumented build exited ${String(built.status ?? 'without a status')}; container state retained in ${evidence}.`);
  await mkdir(
    join(
      context,
      'bin',
    ),
    { recursive: true },
  );
  await Promise.all(targets.map(function copyBinary(target) {
    return runCommand({
      command: 'podman',
      args: [
        'cp',
        `${container.id}:/work/build/x86_64-unknown-linux-gnu/release/${target.name}`,
        join(
          context,
          'bin',
          target.name,
        ),
      ],
    });
  }));
}

/**
 Copy the inputs, build the image, prove the controls and compile the instrumented binaries into `<context>/bin`.

 @param source - this package's directory

 @param context - build context

 @param evidence - evidence directory

 @param compiler - compiler sysroot to mount read-only

 @param base - the resolved base image and the arguments that hand it to the Containerfiles

 @example
 ```ts
 await buildInstrumentedTargets({ source, context, evidence, compiler, base });
 ```
 */
export async function buildInstrumentedTargets({
  source,
  context,
  evidence,
  compiler,
  base,
}: {
  readonly source: string;
  readonly context: string;
  readonly evidence: string;
  readonly compiler: string;
  readonly base: FuzzBaseImage;
}): Promise<void> {
  await copyInputs({
    source,
    context,
  });
  await mkdir(
    join(
      context,
      '.cargo',
    ),
    { recursive: true },
  );
  await writeFile(
    join(
      context,
      '.cargo/config.toml',
    ),
    await vendoredConfig(context),
  );
  await copyFile(
    await executable('cargo-fuzz'),
    join(
      context,
      'cargo-fuzz',
    ),
  );
  await copyNextest({ context });
  await buildImageFrom({
    context,
    base,
  });
  // Compiler files retain their host labels. Do not relabel a shared Rust installation with :Z.
  // Only build containers disable label isolation; fuzz execution has no host mounts and keeps it enabled.
  /**
   `podman run` options that mount the read-only compiler without relabeling it.
   */
  const compilerMount = [
    '--security-opt',
    'label=disable',
    '--volume',
    `${compiler}:/toolchain:ro`,
  ];
  await proveGeneratorControls(compilerMount);
  await compileTargets({
    context,
    evidence,
    compilerMount,
  });
}
