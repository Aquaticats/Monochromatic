# What Beam keeps of an image it built, and who can remove it

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-23T18:23:19-05:00,
and its report cites no owner acceptance.
What is done:
the page answers whether an image built with `beam image build` can be removed,
whether keeping it is billed,
and whether a build can be made to end by itself,
quoting Beam's documentation,
the installed `beam-client` 0.2.245 with `beta9` 0.1.303,
and a public mirror of the beta9 server source.
What is checked:
Beam's documentation pages and price page read on 2026-12-23,
the installed client's files and `--help` output,
the mirror's source files and generated swagger,
and the repository linter on this page.
What is open:
whether the hosted service runs the beta9 snapshot quoted,
whether the hosted dashboard can remove a built image,
whether an out-of-repo storage lifecycle removes built images,
whether planned storage pricing covers built container images,
and whether the hosted service enforces the build timeouts the snapshot shows.

## Where the answers come from

Beam's pages were read on 2026-12-23 from `https://docs.beam.cloud/` and `https://www.beam.cloud/pricing`.
The installed client is `beam-client` 0.2.245 with `beta9` 0.1.303 under
`~/.local/share/uv/tools/beam-client/lib/python3.13/site-packages/beta9/`;
only `beam --help`,
`beam image --help`,
`beam image build --help` and `beam image get --help` were run against it.

The upstream server source `github.com/beam-cloud/beta9` answered 404 on 2026-12-23 through the GitHub API,
`gh repo view` and `curl`,
the same 404 that
[the troubleshooting record](../../../../doc/troubleshooting/mvm-run-commit-leaves-beam-machines-in-state-error-or-paused.md)
noted on 2026-12-18.
The beta9 server lines quoted on this page come from
[the public mirror `dovel-pr17-validation/pr17r34-go-beta9`](https://github.com/dovel-pr17-validation/pr17r34-go-beta9)
at commit `c228931412cccf91f50a7403664fc09ecf6d959b`,
whose commit message says "Isolated testing snapshot of beam-cloud/beta9 at 98c3846a7fdfa1a4fb5353bdd75595e050eed40c;
exact upstream source tree."
It is a third-party mirror,
not an upstream tag or release.
That snapshot's `sdk/pyproject.toml` says version 0.1.293,
and the installed `beta9` is 0.1.303.
The installed `beta9/clients/image/__init__.py` and `beta9/cli/image.py` are byte-identical to the snapshot's copies,
while the installed `beta9/abstractions/image.py` differs from the snapshot's copy.

Beam's documentation names no beta9 server,
gateway or worker version;
it names only client minimums such as "Requires `beam-client >= 0.2.236` or `@beamcloud/beam-js >= 1.1.7`."
([Pricing and Billing](https://docs.beam.cloud/v2/resources/pricing-and-billing)).
Therefore none of the following beta9 findings is known to run on the hosted service:
the `ImageService` proto and its HTTP routes,
the gateway's registration of `ImageService`,
the registry's `ObjectStore` and `ImageRegistry` methods,
the backend repository's image record methods,
the worker's push to the registry,
and the build timeout,
cancellation and build-container TTL paths.
Each is read only from the mirror snapshot.

## Whether an image built with `beam image build` can be removed

### Client

[CLI Reference](https://docs.beam.cloud/v2/reference/cli#image) describes the `image` group as
"Build and inspect container images without running anything."
and gives only "Build an Image" and "Get an Image".
It says of `beam image get`:
"Checks whether an image ID is available to run."
The installed `beam image --help` lists only `build` and `get`:

```text
# beam image --help, installed beam-client 0.2.245 (beta9 0.1.303)
Commands:
  build  Build an Image from a Python handler or a Dockerfile.
  get    Check whether an image is available.
```

The installed `beta9/cli/image.py` defines only `@management.command("build", ...)` at line 15 and
`@management.command("get", ...)` at line 53,
and the file ends after `get_image` at line 60.
No delete or remove command exists in the client.

### gRPC and HTTP API

The beta9 snapshot's `image.proto` defines `service ImageService` with only two RPCs and their HTTP mappings
([image.proto](https://github.com/dovel-pr17-validation/pr17r34-go-beta9/blob/c228931412cccf91f50a7403664fc09ecf6d959b/pkg/abstractions/image/image.proto#L9-L24)):

```protobuf
// pkg/abstractions/image/image.proto:9-24, mirror commit c228931412cccf91f50a7403664fc09ecf6d959b
service ImageService {
  rpc VerifyImageBuild(VerifyImageBuildRequest)
      returns (VerifyImageBuildResponse) {
    option (google.api.http) = {
      post: "/images/verify-build"
      body: "*"
    };
  }
  rpc BuildImage(BuildImageRequest)
      returns (stream BuildImageResponse) {
    option (google.api.http) = {
      post: "/images/build"
      body: "*"
    };
  }
}
```

The installed client generated from that proto
(`beta9/clients/image/__init__.py:109` to line 127)
exposes only `verify_image_build` for `/image.ImageService/VerifyImageBuild` and
`build_image` for `/image.ImageService/BuildImage`.
The snapshot's gateway registers the HTTP handler and the gRPC server for `ImageService`
(`pkg/gateway/gateway.go:401` and `pkg/gateway/gateway.go:502`),
and its `docs/openapi/image.swagger.json` lists only the paths `/images/build` and `/images/verify-build`.

[API Overview](https://docs.beam.cloud/v2/reference/api) says Gateway HTTP covers "Low-level gateway,
sandbox,
image,
volume,
and disk operations".
However the published `gateway.swagger.json` linked from the documentation index contains no `/images` path,
and `https://docs.beam.cloud/v2/reference/api-docs/image.swagger.json` answers 404.
The only image HTTP routes found anywhere are the two routes in the beta9 snapshot.
No delete or remove RPC or HTTP route appears in the documentation or the snapshot;
whether the hosted gateway serves the two snapshot routes is not known.

### Dashboard

[Using the Dashboard](https://docs.beam.cloud/v2/getting-started/dashboard#find-resources) lists the dashboard areas:
Apps,
Virtual Machines,
Compute,
Endpoints,
Tasks,
Containers,
Logs,
Storage,
Usage and Settings.
It describes the Containers area as "Running containers and their lifecycle" and the Storage area as
"Volumes and durable storage".
It names no Images area and no built-image removal control.
The dashboard itself was not opened because it needs a sign-in,
so whether the hosted dashboard can remove a built image is unanswered.

### By itself after some time

The beta9 snapshot's image registry has no delete method.
Its `ObjectStore` interface lists only these methods
([registry.go](https://github.com/dovel-pr17-validation/pr17r34-go-beta9/blob/c228931412cccf91f50a7403664fc09ecf6d959b/pkg/registry/registry.go#L96-L103)):

```go
// pkg/registry/registry.go:96-103, mirror commit c228931412cccf91f50a7403664fc09ecf6d959b
type ObjectStore interface {
	Put(ctx context.Context, localPath string, key string) error
	Get(ctx context.Context, key string, localPath string) error
	Exists(ctx context.Context, key string) (bool, error)
	Size(ctx context.Context, key string) (int64, error)
	GetReader(ctx context.Context, key string) (io.ReadCloser, error)
	PutReader(ctx context.Context, reader io.Reader, key string) error
}
```

The snapshot's `ImageRegistry` methods are `Exists`,
`Push`,
`Pull`,
`GetReader`,
`Size` and `CopyImageFromRegistry` (`pkg/registry/registry.go:67` to line 94).
The backend repository interface lists only `GetImageClipVersion`,
`CreateImage`,
`SetImageCredentialSecretNames` and `GetImageCredentials`
(`pkg/repository/base.go:315` to line 318);
the snapshot contains no `DeleteImage` or `RemoveImage`.
A successful build records the image with `backendRepo.CreateImage`
(`pkg/abstractions/image/image.go:167`),
the worker uploads the archive with `c.registry.Push`
(`pkg/worker/image.go:3461`),
and the `image` table migration adds `created_at` and `updated_at`
(`pkg/repository/backend_postgres_migrations/029_extend_image_table.go:14` to line 22) with no expiry column.
The documentation describes no automatic expiry for built images.
No code path in the snapshot removes the stored image object or its `image` record by itself after a time;
whether the hosted service's storage bucket has a lifecycle rule or other cleanup outside the repository is unanswered.
The worker also trims its local buildah layer store after builds,
removing local images older than one hour when the store is over its disk cap
(`pkg/worker/image_build_cache.go:18` to line 58);
that is a worker-local cache,
not the stored registry object or the `image` record.

## Whether keeping it is billed

[Pricing and Billing](https://docs.beam.cloud/v2/resources/pricing-and-billing#what-about-storage) says:

> Storage is not billed yet.
> Planned pricing is **\$0.0001 per GB-hour of data stored**,
> with no free allowance.

The same notice says the planned charge will "cover retained VM disk,
volume,
and snapshot data,
including while compute is stopped" and that "Empty disk capacity,
shared base images,
and internal copies are excluded."
The [pricing page](https://www.beam.cloud/pricing#storage) says "Storage is not billed yet.
Planned pricing is based on data stored,
with no free allowance."
and repeats the same covered data and exclusions.
So an image kept at Beam now sits under a charge that is "not billed yet".
Whether the planned storage charge would cover a built container image is unanswered:
the notice names retained VM disk,
volume and snapshot data,
excludes shared base images and internal copies,
and does not name built container images.

The price page FAQ also says "We don't charge for the time to spin up a server or load your container image"
([pricing FAQ](https://www.beam.cloud/pricing#faq)),
which is loading time,
not stored data.

## Whether a build can be made to end by itself

[CLI Reference](https://docs.beam.cloud/v2/reference/cli#build-an-image) shows `beam image build [FILE:IMAGE]` and
`beam image build --dockerfile [PATH] [--context-dir DIR]`,
says
"When the build finishes,
the command prints the image ID.
If the build fails,
it exits with status 1."
and documents no timeout or cancel option.
The installed `beam image build --help` lists `[HANDLER]`,
`--dockerfile`,
`--context-dir`,
`--format`,
`-c/--context` and `-h/--help`,
with no timeout or cancel option.
The installed client `Image.build()` loops over `self.stub.build_image(...)` until a response has `r.done`,
with no timeout or deadline argument
(`beta9/abstractions/image.py:767` to line 791).
`BuildImageRequest` in the snapshot has no timeout or deadline field
(`pkg/abstractions/image/image.proto:54` to line 73).

The beta9 snapshot's server does end a build by itself on three paths.
The first is a wait timeout:
`defaultContainerSpinupTimeout = 600 * time.Second` and `dockerfileContainerSpinupTimeout = 1 * time.Hour`
(`pkg/abstractions/image/builder.go:27` and line 28).
`waitForBuildContainer` starts `timeoutTicker := time.NewTicker(containerSpinupTimeout)`
(`pkg/abstractions/image/builder.go:168`),
and on that ticker it calls `b.stopBuild(build.containerID)` and returns
`Timeout: build did not complete after %s.\n` for V2 builds
(`pkg/abstractions/image/builder.go:230` to line 240);
for V1 builds the message is `Timeout: container not running after %s.\n`.
`calculateContainerSpinupTimeout` returns the one-hour constant for a request with a Dockerfile,
a size-derived duration for an existing image URI,
and 600 seconds otherwise
(`pkg/abstractions/image/builder.go:720` to line 744).

The second is stream cancellation:
`BuildImage` uses `ctx := stream.Context()` for the build
(`pkg/abstractions/image/image.go:148` to line 153),
and `handleBuildCancellation` waits for `<-ctx.Done()`,
calls `b.stopBuild` and kills the build container unless the build succeeded
(`pkg/abstractions/image/builder.go:693` to line 718).

The third is the build-container lease:
`buildContainerKeepAliveIntervalS = 10` and `imageContainerTtlS = 60`
(`pkg/abstractions/image/image.go:48` and line 49),
`refreshBuildContainerTTL` refreshes the TTL every 10 seconds
(`pkg/abstractions/image/builder.go:598` to line 617),
and the `ContainerLeaseManager` stops a build container whose lease expired with reason TTL
(`pkg/abstractions/image/image.go:73` to line 83 and `pkg/abstractions/common/container_leases.go:69` to line 85).
If the gateway stops refreshing the lease,
the build container is stopped within 60 seconds.

So a V2 build in the snapshot's server ends by itself after the computed wait timeout,
and a V1 build's wait for a running build container ends at that timeout;
the snapshot also stops a build when its stream context ends or its build-container lease expires.
The caller has no documented or client-exposed setting to choose the timeout,
and whether the hosted service runs this snapshot or enforces these timeouts is not known.
Whether an interrupt sent to the local `beam image build` process cleanly ends the server build was not tested.

## What neither the documentation nor the source answers

- Whether the hosted dashboard can remove a built image.
- Whether the hosted service deletes a built image automatically after some time,
  by a storage lifecycle rule or cleanup outside the beta9 snapshot.
- Whether the planned storage charge covers a container image built with `beam image build`.
- Which beta9 server,
  gateway or worker version the hosted service runs.
- Whether the hosted service enforces the snapshot's build timeout,
  stream cancellation
  and build-container lease TTL.
- Whether interrupting the local `beam image build` process cleanly ends the server build.
