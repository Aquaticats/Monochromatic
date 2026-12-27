# Podman 6.2.1 copies the address of a proxy on this computer into every container, where nothing answers

## Symptom

`HTTPS_PROXY` names a proxy that listens on `127.0.0.1` of this computer.
Every container and every `podman build` started from that terminal fails to reach any website:

```text
curl: (7) Failed to connect to example.com:443 over proxy 127.0.0.1 after 0 ms: Could not connect to server
```

`pacman` in a build says the same about every mirror:

```text
error: failed retrieving file 'core.db' from geo.mirror.pkgbuild.com : Failed to connect to geo.mirror.pkgbuild.com:443 over proxy 127.0.0.1 after 0 ms: Could not connect to server
```

`podman pull` still works,
because Podman itself runs on this computer.

Found on 2026-12-26 in a terminal with stand-ins of [`secret`](../../package/secret-store/cli/README.md),
which sets that variable.

## Root cause

Podman passes the variables for a proxy into containers unless it is told not to.
`podman run` copies each one that is set,
in
[`pkg/specgen/generate/container.go:236`](https://github.com/containers/podman/blob/3471162efb28760529d852706c493c29245def6d/pkg/specgen/generate/container.go#L236-L242):

```go
// pkg/specgen/generate/container.go
} else if httpProxy {
	for _, envSpec := range config.ProxyEnv {
		if v, ok := osEnv[envSpec]; ok {
			defaultEnvs[envSpec] = v
		}
	}
}
```

A build does the same for each `RUN`,
in
[`buildah/run_common.go:337`](https://github.com/containers/podman/blob/3471162efb28760529d852706c493c29245def6d/vendor/go.podman.io/buildah/run_common.go#L337-L343):

```go
// vendor/go.podman.io/buildah/run_common.go
if b.CommonBuildOpts.HTTPProxy {
	for _, envSpec := range config.ProxyEnv {
		if envVal, ok := os.LookupEnv(envSpec); ok {
			g.AddProcessEnv(envSpec, envVal)
		}
	}
}
```

The value is copied as it is.
In a container with a network of its own `127.0.0.1` is the container.

`docker` on this computer is `podman-docker`,
which starts Podman,
so it behaves the same.

## Verification

Podman 6.2.1,
rootless,
with netavark and pasta 2026_12_04.
A terminal with `HTTPS_PROXY=http://127.0.0.1:<port>` ran `curl https://example.com` in a container.

```sh
# in a terminal where HTTPS_PROXY names a proxy on 127.0.0.1; any image with curl
podman run --rm IMAGE curl --silent --show-error --output /dev/null --write-out '%{http_code}\n' https://example.com
```

Fails:

- the default network;
- a network made with `podman network create`;
- `RUN` in `podman build`.

Works:

- `--network=host`,
  because `127.0.0.1` is this computer there;
- the same commands from a terminal without the variable.

## Verified workarounds

### Tell Podman not to copy them, for one terminal

```toml
# a file of your own
[containers]
http_proxy = false
```

`CONTAINERS_CONF_OVERRIDE` names that file.
The default network,
a network of its own,
`--network=host`,
`podman build` and `docker` all worked then.
A proxy named with `--env` and the settings in `containers.conf` still counted.
This is what `secret` does in its terminals.

What it costs:

- Containers connect without the proxy.
  Where only the proxy leads outside,
  they reach nothing.
- **Podman does not start at all when the named file is missing**:
  `Failed to obtain podman configuration: parsing containers.conf: open /nowhere/x.conf: no such file or directory`.
  So the variable may only be set while the file is there.
- Podman reads one such file,
  so it takes the place of another one that was named before.

### Tell it for one command

`podman run --http-proxy=false` and `podman build --http-proxy=false` do the same.
It has to be typed each time.

### Lead the container to the proxy

```toml
# a file of your own; 8080 is the port of the proxy
[network]
pasta_options = ["-T", "8080"]
```

The address then works in the default network,
and nothing else on this computer can be reached through it.

What it costs:

- A container on a network made with `podman network create` still reaches nothing.
- A proxy that opens connections needs its certificate in the container as well.
  With `volumes` and `env` in the same file that worked for `podman run` and not for a build,
  because a build takes only the variables for a proxy from `env`.

## What does not work

- `NO_PROXY`:
  it names sites and not the place where a program runs.
- A setting in `/etc/containers/containers.conf.d/` would count for every terminal,
  also for one whose proxy containers need.

## Upstream filing decision

Not filed:
copying the variables is what
[the manual](https://docs.podman.io/en/latest/markdown/podman-run.1.html) says Podman does,
and `--http-proxy=false` is there for a proxy that a container cannot use.
