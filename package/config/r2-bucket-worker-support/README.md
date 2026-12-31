# r2-bucket-worker-support

The parts Cloudflare Workers in this repository share:

- `package/config/lfs-r2-worker` serves the repository's Git LFS objects.
- `package/config/flatpak-r2-worker` serves the desktop music player's Flatpak repository.
- `package/cloudflare-worker/rand` serves random values over HTTP.

Nothing here serves requests by itself.
It holds what would otherwise be copied between the Workers:

- `ObjectStore`,
  `StoredObjectHead`,
  `StoredObject`,
  `ObjectStorePutOptions`,
  `R2_BAD_DIGEST_CODE` and `ExecutionContextLike`:
  the structural contract of the R2 binding and the execution context,
  so tests substitute in-memory stand-ins without Cloudflare's runtime types.
- `createMemoryObjectStore`:
  the in-memory store the Workers' unit tests use,
  including R2's `sha256` checksum check and its `10037` BadDigest error shape.
- `parseBasicCredential`,
  `constantTimeEqual`,
  `sharedSecretDecision`,
  `describeMissingCredential`:
  the HTTP Basic credential read and the constant-time write-secret comparison both Workers use.
- `consoleWorkerLogger`,
  `flushOnExit` and `createWorkerFetch`:
  the console-only root logger,
  built lazily so no sink check runs in workerd's global scope,
  and the request wrapper that takes the root logger from its caller,
  schedules the log flush through `waitUntil` and rethrows an unexpected failure.

The source imports workspace packages by their `/ts` subpath,
so the Workers' neutral builds bundle it into their own `dist`.

## Verification

`pants --no-pantsd export-codegen //package/config/r2-bucket-worker-support:test.unit` runs the unit tests.
`pants --no-pantsd export-codegen //package/config/r2-bucket-worker-support:lint` lints and type-checks them.
