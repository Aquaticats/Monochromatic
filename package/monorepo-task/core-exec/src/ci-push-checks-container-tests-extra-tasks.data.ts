/**
 The tasks the nightly container tests check runs whose `BUILD` entry alone keeps it out: their name starts the `inspect`
 or `lint` family, or their target declares no `//:podman`.

 The rest of the check is chosen from the `BUILD` files (`ci-push-checks-container-tests-targets.ts`). These are the
 source navigator's tasks that build or use its image, which nothing but Podman needs.

 Imports only sibling files that import only `node:` modules, because the jobs run it with the runner's own Node.

 @module
 */

/**
 One task this check runs although its name or its `BUILD` entry does not name it.
 */
export type ContainerTestExtraTask = {
  /**
   The task's Pants address.
   */
  readonly address: string;
  /**
   What it does with the image, and why its name or `BUILD` entry does not say so.
   */
  readonly reason: string;
};

/**
 The tasks whose names or `BUILD` entries do not choose them, each with what it does in the image.
 */
export const CONTAINER_TEST_EXTRA_TASKS: readonly ContainerTestExtraTask[] = [
  {
    address: '//package/ide/app:inspect.find-regex',
    reason: 'runs the find-reference nextest suite in the source navigator image; its name starts the inspect family and '
      + 'its target declares no podman program',
  },
  {
    address: '//package/ide/app:inspect.language',
    reason: 'builds ide-language-inspect in the source navigator image and runs it against disposable TypeScript and Rust '
      + 'projects; its name starts the inspect family and its target declares no podman program',
  },
  {
    address: '//package/ide/app:inspect.language-confinement',
    reason: 'builds ide-language-inspect and ide-scripted-lsp in the source navigator image and runs the write-confinement '
      + 'checks; its name starts the inspect family and its target declares no podman program',
  },
  {
    address: '//package/ide/app:inspect.language-lifecycle',
    reason: 'builds ide-language-inspect in the source navigator image and runs the language server lifecycle checks; its '
      + 'name starts the inspect family and its target declares no podman program',
  },
  {
    address: '//package/ide/app:inspect.language-toolchain',
    reason: 'builds ide-language-inspect in the source navigator image and runs the toolchain lookup checks; its name '
      + 'starts the inspect family and its target declares no podman program',
  },
  {
    address: '//package/ide/app:inspect.server-watches',
    reason: 'builds ide-language-inspect in the source navigator image and counts the language servers\' inotify watches; '
      + 'its name starts the inspect family and its target declares no podman program',
  },
  {
    address: '//package/ide/app:lint.release',
    reason: 'runs cargo clippy in release profile inside the source navigator image; its name starts the lint family and '
      + 'its target declares no podman program',
  },
  {
    address: '//package/ide/app:test.nextest-config',
    reason: 'runs cargo-nextest in the source navigator image to check that the shipped nextest.toml is read; its target '
      + 'declares no podman program',
  },
];
