# Reproducing the concurrent image reference cases

The capture ran from the repository root at source commit `9d78fe0a37abd263bfef4b5f7e7d4f8239f4a0fb`.
A scratch Node program copied the captured TypeScript modules byte for byte into a disposable
mirror with a small synthetic repository-shaped package tree.
It then ran the live `package/git-policy/cli/bin/e2e-native-container.ts` through `/usr/bin/node`
in a separate disposable folder per case.

Every case ran twice in separate disposable folders.
The two output folders were compared byte for byte and were identical.
The capture helper stayed in scratch and is not committed.

The child environment fixed `CONTAINER_LIMIT_DISK_WEIGHT=off` and put native stand-in `node`,
`podman` and `cargo` executables first on `PATH`.
The stand-ins recorded their arguments,
working directory,
`TMPDIR`,
the disk-weight switch value and the build context tree or generated files,
and answered from the case's scripted status,
standard output and standard error.
The `node` stand-in answered the CachyOS image resolver.
The `cargo` stand-in answered `cargo vendor` with an offline mapping for its vendor argument.
No network,
real Podman,
container,
image pull or image build ran.

The replay test materializes the committed `inputs/` files and the `workspace/`
`.fixture` tree into a disposable mirror without touching the source bytes.

The normalizations applied to the committed corpus are:

- the disposable case root becomes `<root>`;
- generated build context paths become `<base-context>` or `<native-context>`;
- elapsed seconds become `<seconds>`;
- indented stack frame lines are omitted from `stderr`;
- JSON object keys are sorted recursively.

Verify the committed corpus with the Rust port:

```sh
# package/git-policy/cli.container-tests/fixtures/concurrent-image/REPRODUCE.md
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- concurrent_image
```
