# Can Beam boot a CachyOS image of our own

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-23T17:45:00-05:00,
and its report cites no owner acceptance.
What is done:
the page answers,
for each of mvm's two Beam backends,
whether a Beam machine can run CachyOS of our own,
what root or image it would start from,
what mvm would have to do,
what it costs,
and what only a real try can show.
What is checked:
Beam's documentation read on 2026-12-23,
the installed `beam-client` 0.2.245 source at the lines named,
the mvm sources at the lines linked,
and the recorded mvm probe of one real Beam sandbox in
[what a Beam container run-commit starts from](what-a-beam-container-run-commit-starts-from.md).
No Beam machine was rented and no image was built in this run.
What is open:
whether a CachyOS Containerfile builds and runs in a Beam sandbox under gVisor,
which x86-64 level each Beam runtime shows to its guest,
and whether a template saved from a Beam VM whose root was replaced from inside boots.

## The answer

- **`beam-container`**:
   not today through mvm,
   but Beam's own CLI allows a container image of our own built first and named by its image ID.
   mvm refuses any named image before calling `beam`,
   with the sentence quoted under "What `beam-container` does today".
   Beam's `beam container create` takes `--image-id` of an image built with `beam image build --dockerfile`,
   not a registry reference directly.
- **`beam`**:
   no for an image or Dockerfile of our own.
   Beam's VM images require Debian or Ubuntu,
   and its VM contract install fails in any other root.
   The only path that could carry a CachyOS root is a saved template made from a
   supported Beam machine whose root was replaced from inside,
   and the kernel stays Beam's microVM kernel;
   only a real try can show that it boots and stays reachable.

## What `beam-container` did when this page was written

Since then `mvm` starts `--image cachyos-plain` on `beam-container`
and refuses both CachyOS names on `beam`
([README](../README.md),
[`cachyos-plain-image.ts`](../src/backend/beam-container/cachyos-plain-image.ts)).
It was tried at Beam on 2026-12-23:
the first create took 44 seconds with the build and the second 3,
the container's `/etc/os-release` said CachyOS,
and `pacman` could refresh its lists.
The linked line numbers in this section and in the `beam` sections are those of the sources this page read.

- mvm refuses an image name before anything is created
   ([`create.ts:145`](../src/backend/beam-container/create.ts#L145-L150)).
   Its message is "Beam's container CLI takes no image reference,
   so the `${image}` image cannot be chosen there;
   run the job on Podman or Cloud Run,
   or omit the image" (`create.ts:149`,
   with the requested name in place of `${image}`).
   The refusal is thrown before any `beam` call,
   so `mvm --backend beam-container create --image cachyos-plain` builds nothing
   and rents nothing.
- The same condition leaves Beam's container sandbox out of the virtual provider's
   offers when a container request names an image:
   see the [Beam exclusion notes](../src/backend/asks-each-place-in-turn/beam-container-exclusion-notes.ts#L35-L41)
   and [`create-offers.ts:395`](../src/backend/asks-each-place-in-turn/create-offers.ts#L395-L400).
- When no image is named,
   mvm runs `beam container create` with only `--name`,
   `--cpu`,
   `--memory`,
   `--ttl` and `--format json`
   ([`create.ts:184`](../src/backend/beam-container/create.ts#L184-L202)),
   never `--image-id`.
   The installed `beam-client` 0.2.245 therefore starts Beam's default sandbox image
   `Image(python_version="python3.11")`
   (`beta9/cli/container.py:56-57`,
   installed `beam-client`).
   One real mvm sandbox probe measured that default as Ubuntu 22.04.5 LTS under gVisor's `runsc` on x86_64
   ([what a Beam container run-commit starts from](what-a-beam-container-run-commit-starts-from.md)).

## Can a Beam container start from CachyOS

- **A built Containerfile**:
   yes,
   by image ID.
   `beam container create --image-id ID` takes "an existing image built with image build" (`beta9/cli/container.py:46`,
   installed `beam-client`),
   and the installed CLI passes it as `Image.from_id(image_id)`
   (`beta9/cli/container.py:56-57`,
   installed `beam-client`).
   `beam image build --dockerfile PATH` builds an `Image.from_dockerfile(...)` and prints the result's `image_id`
   (`beta9/cli/image.py:26-50`,
   installed `beam-client`),
   and `Image.from_dockerfile` reads the Dockerfile into the image spec
   (`beta9/abstractions/image.py:442-482`,
   installed `beam-client`).
   So a Containerfile whose `FROM` is `docker.io/cachyos/cachyos` could be built with `beam image build --dockerfile`
   and the returned ID passed to `beam container create --image-id`.
   Whether that build and that sandbox work is what only a real try can show.
- **`docker.io/cachyos/cachyos` directly**:
   no CLI option.
   `beam container create` lists no `--image` and no `--dockerfile`,
   only `--image-id`,
   `--name`,
   `--cpu`,
   `--memory`,
   `--ttl`,
   `--pool` and `--format`
   (`beta9/cli/container.py:45-52`,
   installed `beam-client`;
   `beam container create --help` of the same installed version).
   The registry reference can be the `FROM` of a built Containerfile,
   or the base of an `Image.from_registry(...)` built through the SDK
   (`beta9/abstractions/image.py:559-571`,
   installed `beam-client`),
   and then only its returned image ID reaches the sandbox.
- **The installed CLI's `beam image` group offers `build` and `get` only**
   (`beam image --help` of installed `beam-client` 0.2.245),
   so removing a built image ID is not a CLI operation either.
- **The CLI build asks for Python by default.**
   `Image.__init__` defaults `python_version` to `PythonVersion.Python3`
   and `ignore_python` to `False`
   (`beta9/abstractions/image.py:156, 381`,
   installed `beam-client`),
   while Beam's VM CLI sets `image.ignore_python = True`
   (`beta9/cli/vm.py:96`,
   installed `beam-client`) because "Serverless Python injection replaces `/usr/bin/python3`"
   (`beta9/abstractions/vm/__init__.py:140-143`,
   installed `beam-client`).
   `beam image build` sends that default to the server-side builder
   (`beta9/cli/image.py:30-39`,
   installed `beam-client`).
   Whether the builder's Python step works in a CachyOS image is not in the client,
   and the SDK path can set `ignore_python = True` before `build()`
   (`beta9/abstractions/image.py:381`,
   installed `beam-client`).

## Which x86-64 CachyOS image Beam's processors run

- CachyOS publishes the container image per x86-64 level at `docker.io/cachyos/cachyos-v4:latest`,
   `docker.io/cachyos/cachyos-v3:latest` and `docker.io/cachyos/cachyos:latest`
   ([`cachyos-image.ts:70`](../../../../package/cachyos-image/core/src/cachyos-image.ts#L70-L74)).
   `-v3` needs x86-64-v3 (AVX2),
   `-v4` needs x86-64-v4 (AVX-512),
   and the plain image runs on every x86-64 CPU
   ([the container base distro decision](../../../../doc/decision/container-base-distro.md)).
- **Beam names one processor and no microarchitecture level.**
   Its price list names `AMD Ryzen 9 9950X hosts` for the performance tier only
   ([Beam's pricing page](https://www.beam.cloud/pricing),
   section "CPU pricing tiers",
   read 2026-12-23),
   and names no processor for the shared and spot tiers.
   Its VM and sandbox configuration pages state no CPU level for either backend
   ([Beam's VM configuration page][beam-vm-configuration],
   [Beam's sandbox configuration page][beam-sandbox-configuration]).
   So Beam's pages certify x86-64 only;
   no image above the plain one is certified by them for either backend,
   and a probe inside the guest decides.
- **A `beam-container` create chooses no tier.**
   `beam container create` has no `--cpu-tier` option
   (`beta9/cli/container.py:45-52`,
   installed `beam-client`),
   so the sandbox takes the account's default tier,
   and new accounts default to Performance
   ([Beam's VM configuration page][beam-vm-configuration],
   section "CPU capacity tier").
   A `beam` VM create asks for spot first,
   then shared,
   then performance
   ([`create.ts:255`](../src/backend/beam/create.ts#L255),
   [`size.ts:114`](../src/backend/beam/size.ts#L114-L118)),
   so its tier depends on what Beam accepts.
- **The sandbox sees gVisor's CPU features**:
   not the host's.
   A container sandbox runs under gVisor's `runsc`
   (probe result in [what a Beam container run-commit starts from](what-a-beam-container-run-commit-starts-from.md);
   Beam's own note that beta9's default worker runtime uses gVisor is at
   `https://www.beam.cloud/blog/sandbox-ai-generated-code`,
   section "Containers,
   gVisor or microVMs for untrusted code").
   gVisor filters the CPU features it exposes to a sandbox
   ([gVisor checkpoint and restore](https://gvisor.dev/docs/user_guide/checkpoint_restore/),
   section "Checkpoint and Restore with different CPU features"),
   and its compatibility page says "The only real way to know if it will work is to try"
   ([gVisor compatibility](https://gvisor.dev/docs/user_guide/compatibility/)).
   So the host's processor is not evidence for the guest's level.
- **A `beam` VM runs in a microVM with its own kernel**
   ([Beam's VM overview][beam-vm-overview]),
   so its guest CPU is the virtual CPU the microVM gives it,
   not the host's raw CPU.
- **A level must be probed inside the Beam machine.**
   The repository already has the probe:
   glibc's loader report,
   `/lib64/ld-linux-x86-64.so.2 --help`,
   matched on `x86-64-v4 (supported, searched)` and so on
   ([`cachyos-image.ts:201-348`](../../../../package/cachyos-image/core/src/cachyos-image.ts#L201-L348)).
   mvm's resolver reads that report from the host it runs on
   ([`cachyos-image.ts:424-505`](../../../../package/cachyos-image/core/src/cachyos-image.ts#L424-L505)),
   so on Beam it has to read it inside the guest,
   because a level chosen on this workstation's CPU can be too high for a rented CPU,
   as recorded in [a gate image built on this workstation cannot run on a rented machine][gate-image-on-rented-cpu].
- **The safe choice before a probe is the plain image.**
   `docker.io/cachyos/cachyos` runs on every x86-64 CPU,
   while `-v3` and `-v4` fail on a CPU without AVX2 or AVX-512
   ([the container base distro decision](../../../../doc/decision/container-base-distro.md)).

## What mvm needs in the container, and where it comes from

- **The shell `mvm` runs every command through comes from the image.**
   `beamContainerExec` calls `beam container exec <id> -- /bin/sh -c <line>`
   ([`exec.ts:133`](../src/backend/beam-container/exec.ts#L133-L144)),
   and the streaming path does the same
   ([`stream-exec.ts:109`](../src/backend/beam-container/stream-exec.ts#L109-L123)).
   On Beam's default image that `/bin/sh` is Ubuntu's;
   a CachyOS Containerfile must provide `/bin/sh` itself,
   which is what only a real try or the image config shows.
- **`tail` comes from the image.**
   Beam's `Sandbox` sets the sandbox entrypoint to `["tail", "-f", "/dev/null"]`
   (`beta9/abstractions/sandbox.py:100, 307`,
   installed `beam-client`),
   so the image must provide `tail`,
   from coreutils on Ubuntu or CachyOS.
- **`mkdir` comes from the image.**
   `beamContainerPush` runs `beam container exec <id> -- mkdir -p <folder>`
   ([`exec.ts:225`](../src/backend/beam-container/exec.ts#L225-L239)).
- **The `run-commit` checkout runs before the recipe and needs the image's `git`.**
   The guest script runs `mkdir`,
   `flock`,
   `git init`,
   `git fetch`,
   `git checkout`,
   `git reset` and `git clean` before `...preparation`
   ([`commit-checkout.ts:104-146`](../src/backend/run-commit/commit-checkout.ts#L104-L146)).
   On the measured Beam sandbox `git` and `flock` were present,
   while `make` was missing
   ([what a Beam container run-commit starts from](what-a-beam-container-run-commit-starts-from.md)).
   A CachyOS image must carry `git` and `flock` before `run-commit` starts,
   or `run-commit` must move its recipe before the checkout.
- **The recipe's own tools come from the image before its package manager runs.**
   The recipe script starts with `#!/bin/sh` and `set -eu`,
   uses `head`,
   `mkdir` and `rm`,
   then the package manager,
   then `curl`,
   `sha256sum` and `tar`
   ([`dev-tools-recipe-shell-lines.ts:172`](../src/dev-tools-recipe-shell-lines.ts#L172-L200)),
   and `chmod` in the same script
   ([`dev-tools-recipe-shell-lines.ts:237`](../src/dev-tools-recipe-shell-lines.ts#L237)).
   On Ubuntu those are Ubuntu packages;
   the CachyOS recipe installs its list through `pacman`
   ([`dev-tools-recipe-systems.ts:121-134`](../src/dev-tools-recipe-systems.ts#L121-L134)),
   whose package list includes `bash`,
   `dash`,
   `curl`,
   `git` and `base-devel`
   ([`dev-tools-recipe-pins.ts:196`](../src/dev-tools-recipe-pins.ts#L196-L239)).
- **The recipe mvm sends today is the Ubuntu one.**
   `devToolsRecipeOf` defaults `system` to `'ubuntu'`
   ([`dev-tools-recipe.ts:79-85`](../src/dev-tools-recipe.ts#L79-L85)),
   `run-commit` builds it with no `system`
   ([`run-commit-toolchain.ts:113`](../src/backend/run-commit/run-commit-toolchain.ts#L113-L126)),
   and the Beam template bake builds it with no `system`
   ([`stored-image-bake.ts:376`](../src/backend/beam/stored-image-bake.ts#L376-L380)).
   Against a CachyOS guest that script calls `dpkg-query` and `apt-get`
   ([`dev-tools-recipe-systems.ts:79-99`](../src/dev-tools-recipe-systems.ts#L79-L99)) and would fail,
   unless mvm picks `system: 'cachyos'`
   ([`dev-tools-recipe-systems.ts:35-38`](../src/dev-tools-recipe-systems.ts#L35-L38)).
   Both recipes have their own digest,
   so a CachyOS dev-tools image's marker does not match the Ubuntu recipe either
   ([`dev-tools-recipe.unit.test.ts:248`](../src/dev-tools-recipe.unit.test.ts#L248-L263)).
- **The user and `/root` come from the image.**
   `run-commit` exports `HOME=/root` and `CARGO_HOME=/root/.cargo`,
   and writes `/root/mvm-dev-tools-recipe.sh`
   ([`run-commit-toolchain.ts:115`](../src/backend/run-commit/run-commit-toolchain.ts#L115-L126)).
   On the measured Beam sandbox `id` answered `uid=0(root)` and `/root` was writable
   ([what a Beam container run-commit starts from](what-a-beam-container-run-commit-starts-from.md)).
   The CachyOS image's default user and `/root` permissions are properties of that image,
   so a real try shows them.
- **Beam's sandbox agent is not an Ubuntu package in the image.**
   The client sends the image ID and the entrypoint `tail -f /dev/null`
   (`beta9/abstractions/sandbox.py:287-308`,
   installed `beam-client`),
   then connects through Beam's own sandbox RPCs
   (`beta9/abstractions/sandbox.py:360-380`,
   installed `beam-client`).
   The client's `Image` starts with no build steps and adds only the user's commands and packages
   (`beta9/abstractions/image.py:368-381`,
   installed `beam-client`),
   then sends them to the server-side builder
   (`beta9/abstractions/image.py:712-806`,
   installed `beam-client`).
   Beam's documentation advertises custom sandbox images and Dockerfiles
   ([Beam's sandbox overview][beam-sandbox-overview],
   [Beam's container images page][beam-container-images]),
   so a CachyOS image needs no Ubuntu agent package,
   and a real try shows whether Beam's runtime attaches its process manager.

## What `beam-container` would need from mvm, and what it costs

- **Build each image once and keep its image ID.**
   mvm would build a plain CachyOS Containerfile and a dev-tools CachyOS Containerfile
   with `beam image build --dockerfile ... --format json`,
   read the returned `image_id`
   (`beta9/cli/image.py:43-50`,
   installed `beam-client`),
   store it beside the container route records,
   and pass it as `--image-id` to `beam container create`
   ([`create.ts:184`](../src/backend/beam-container/create.ts#L184-L202)).
   The build can be done through the CLI's Python injection or the SDK's `Image.from_dockerfile(...).build()`;
   only a try shows which injection state works on CachyOS.
- **Choose the level inside the sandbox.**
   mvm would create or probe a plain-image sandbox,
   run the glibc loader report inside it,
   and resolve `docker.io/cachyos/cachyos` for the probe's level,
   never for this workstation's level
   ([`cachyos-image.ts:201-348`](../../../../package/cachyos-image/core/src/cachyos-image.ts#L201-L348)).
   Whether one Image build serves levels,
   and which levels Beam's sandboxes show,
   only a probe tells.
- **Select the CachyOS dev-tools recipe.**
   `run-commit` and the container offers would pass `system: 'cachyos'` when the
   selected image is the CachyOS dev-tools image,
   and otherwise install through `pacman` in the guest
   ([`run-commit-plan.ts:133`](../src/backend/run-commit/run-commit-plan.ts#L133-L150)).
   If the image is already baked with the dev-tools digest,
   the recipe exits at its manifest check
   ([`dev-tools-recipe-shell-lines.ts:179`](../src/dev-tools-recipe-shell-lines.ts#L179-L181)).
- **Cost.**
   The sandbox's compute is billed at Beam's tier rates:
   the smallest VM or sandbox is 0.06 USD per hour at the Performance rates
   ([Beam's pricing page](https://www.beam.cloud/pricing),
   sections "CPU pricing tiers" and "Virtual Machines",
   read 2026-12-23),
   and the recorded 1 vCPU,
   1 GiB sandbox create printed 0.0600 USD per hour
   ([what a Beam container run-commit starts from](what-a-beam-container-run-commit-starts-from.md)).
   The stored image is storage,
   which Beam says is not billed yet and planned at 0.0001 USD per GB-hour
   ([Beam's storage page][beam-vm-storage],
   section "The root filesystem is durable",
   read 2026-12-23).
   Image build time,
   how long a CachyOS image takes to start,
   and whether the build itself costs anything are not stated in Beam's pages
   or the installed client.
- **What only a real try shows.**
   Whether `beam image build --dockerfile` accepts a `FROM docker.io/cachyos/cachyos`
   Containerfile under its default Python step,
   whether `beam container create --image-id` accepts the ID,
   whether the CachyOS image carries `tail`,
   `/bin/sh`,
   `git`,
   `flock`,
   `/root` and the recipe's first tools,
   whether `beam container exec` and Beam's process manager reach it,
   whether `pacman` can write its database and network in gVisor's sandbox,
   which x86-64 level the sandbox's glibc loader reports,
   and whether `beam image get` is the only check on an image ID,
   with no command that lists or removes a built image.

## What a `beam` VM boots, and whether that may be another root

- **The machine boots Beam's pinned Ubuntu 24.04 by default.**
   `DEFAULT_VM_BASE_IMAGE` is `ubuntu:24.04@sha256:534baea6a22c03a63003dbc8dbe78fe34bc0d7e595d9a9dc9834884ff530eb55`
   (`beta9/abstractions/vm/__init__.py:47-49`,
   installed `beam-client`),
   and `beam vm new --help` says "Base registry image;
   defaults to Ubuntu 24.04".
   mvm leaves the image out for no name,
   `ubuntu` and `ubuntu-plain`
   ([`create-setup.ts:149`](../src/backend/beam/create-setup.ts#L149-L156)),
   and passes every other word as `--image`
   ([`create-failure.ts:408`](../src/backend/beam/create-failure.ts#L408-L411)).
   When a stored dev-tools template stands,
   mvm passes `--template` instead
   ([`create.ts:279`](../src/backend/beam/create.ts#L279),
   [what a baked dev-tools template on Beam is](what-a-baked-dev-tools-template-on-beam-is.md)).
- **`beam vm new` takes one image source**:
   `--image`,
   `--image-id`,
   `--dockerfile` or `--template`.
   The installed CLI refuses more than one of them
   (`beta9/cli/vm.py:381-382`,
   installed `beam-client`),
   and [Beam's VM CLI reference][beam-vm-cli] says the same under "Create".
- **The VM is a microVM with its own kernel.**
   [Beam's VM overview][beam-vm-overview] says "Each VM runs in a microVM with its own kernel,
   systemd,
   a durable root filesystem,
   and stable service URLs",
   and [Beam's VM configuration page][beam-vm-configuration] says
   "VMs boot systemd and do not run the Dockerfile's `CMD` as an application service".
   The kernel measured on Beam's stock Ubuntu 24.04.5 image was `6.18.64`
   ([the ZFS guest recipe record][zfs-guest-recipe-record],
   section "Verification").
- **Another root filesystem may be a registry image or Dockerfile only from Debian or Ubuntu.**
   [Beam's VM configuration page][beam-vm-configuration],
   section "Base images",
   says "VM images require **Debian or Ubuntu**",
   "Alpine and other distributions without the supported apt/systemd setup are not supported VM bases",
   and the CLI reference describes `--image URI` as "Debian/Ubuntu registry base"
   ([Beam's VM CLI reference][beam-vm-cli],
   section "Create").
   The installed client enforces it in `prepare_image`:
   every registry image and every Dockerfile final stage gets an added build command
   that extracts `assets.tar.gz` and runs `bash /tmp/beam-vm-assets/install false`
   (`beta9/abstractions/vm/__init__.py:132-165`,
   installed `beam-client`).
   That install script exits before installing anything when `apt-get` is absent:

   ```text
   # beta9/abstractions/vm/assets/install:30-32 (installed beam-client 0.2.245)
   if ! command -v apt-get >/dev/null; then
     echo 'Beam VM images require Debian/Ubuntu and systemd' >&2
     exit 1
   fi
   ```

   and again when `/etc/os-release` does not say `ubuntu` or `debian`:

   ```text
   # beta9/abstractions/vm/assets/install:50-54 (installed beam-client 0.2.245)
   . /etc/os-release
   case "$ID" in
     ubuntu|debian) ;;
     *) echo 'Beam VM images require Debian/Ubuntu' >&2; exit 1 ;;
   esac
   ```

   The same install then installs systemd,
   OpenSSH,
   git,
   Docker,
   Node.js,
   `ttyd`,
   `/opt/beam-vm/*` assets and the SSH drop-in for port 2222
   (`beta9/abstractions/vm/assets/install:38-79, 91-99`,
   installed `beam-client`),
   and the desktop branch requires Ubuntu jammy or noble
   (`beta9/abstractions/vm/assets/install:101-105`,
   installed `beam-client`).
   So a CachyOS root through `--image` or `--dockerfile` fails during the image build,
   before any machine is made.
- **`--image-id` must already carry Beam's VM services.**
   The client returns an explicit image ID unchanged from `prepare_image`
   (`beta9/abstractions/vm/__init__.py:148-151`,
   installed `beam-client`),
   and [Beam's VM configuration page][beam-vm-configuration],
   section "Build a custom image",
   says "An `--image-id` must already include the VM services;
   Beam cannot append packages to an existing immutable image ID,
   including an arbitrary sandbox image ID."
   `beam vm image build` also runs `prepare_image` on its Dockerfile
   (`beta9/cli/vm.py:84-97, 481-495`,
   installed `beam-client`),
   so a Beam-built VM image gets the same apt-only contract.
- **There is no raw root filesystem option.**
   `--image`,
   `--image-id`,
   `--dockerfile` and `--template` are the four sources
   ([Beam's VM CLI reference][beam-vm-cli],
   section "Create"),
   and `--disk-size` adds writable capacity over the base image
   ([Beam's VM storage page][beam-vm-storage],
   section "Disk capacity").
- **So mvm's current behaviour cannot boot CachyOS there.**
   `mvm --backend beam create --image cachyos-plain` passes `--image cachyos-plain`
   as a registry reference
   ([`create-setup.ts:153`](../src/backend/beam/create-setup.ts#L153-L156)),
   which Beam would either fail to pull or refuse with the Debian/Ubuntu message,
   and nothing CachyOS boots.
   A refusal in mvm that names this before any call is what the answer asks for,
   and mvm has none on this backend today.

## A stored template made from a replaced root, and the kernel

- **Beam's template API saves the VM root and configuration without inspecting the OS.**
   `VM.create_template` is documented "Save an immutable root" (`beta9/abstractions/vm/__init__.py:764-778`,
   installed `beam-client`),
   the installed CLI calls the template endpoint and prints the result
   (`beta9/cli/vm.py:1450-1456`,
   installed `beam-client`),
   and [Beam's VM storage page][beam-vm-storage],
   section "Reusable templates",
   says "Templates save a root and configuration for launching multiple environments".
   The same page says "Existing VMs,
   snapshots,
   templates,
   and prebuilt images keep their OS and packages".
   So a root replaced from inside a supported Ubuntu Beam machine with CachyOS would be saved as the template's root,
   because the client checks only that the VM exists.
- **Replacing the root must also re-create Beam's VM services.**
   The apt install writes `/opt/beam-vm/boot`,
   the `.service` units and `/etc/ssh/sshd_config.d/beam-vm.conf` into the root
   (`beta9/abstractions/vm/assets/install:75-99`,
   installed `beam-client`),
   and disables the stock SSH and network units because "These are managed by Beam at boot,
   not by image build-time enablement" (`beta9/abstractions/vm/assets/install:81-87`,
   installed `beam-client`).
   `mvm` runs guest commands through `beam vm exec --cwd /root <name> -- sh -c <line>`
   ([`exec.ts:79`](../src/backend/beam/exec.ts#L79-L90)),
   so the replaced root must provide `/bin/sh`,
   `/root` and whatever Beam's runtime needs to connect.
   Which parts Beam injects at boot and which must live in the root is not in
   Beam's documentation or the installed client,
   so only a real try shows whether `beam vm exec` and a template made from that root stay reachable.
- **The kernel stays Beam's microVM kernel.**
   [Beam's VM overview][beam-vm-overview] gives each VM "a microVM with its own kernel",
   and [Beam's VM storage page][beam-vm-storage],
   section "What a snapshot includes",
   says a snapshot "captures the **root disk** and the VM's configuration".
   A template saves that root and configuration,
   so a CachyOS root installed from inside runs on Beam's kernel `6.18.64`,
   not on a CachyOS kernel package's `vmlinuz`.
   The one documented way for an image to bring a different guest kernel is `/boot/beam/vmlinux` for a GPU driver
   (`beta9/abstractions/vm/__init__.py:195-198`,
   installed `beam-client`;
   [Beam's VM configuration page][beam-vm-configuration],
   section "GPUs").
   A template captures the root including that file if present,
   and Beam does not document whether a non-GPU template boots it;
   only a real try shows that too.
- **Beam's kernel has no module files and some features unset.**
   On the stock Beam machine the running kernel had `CONFIG_BTRFS_FS` unset and no module files for its release
   ([Beam's kernel without btrfs modules](../../../../doc/troubleshooting/beam-kernel-without-btrfs-modules.md)),
   and it exposed no `/sys/kernel/btf` and no matching Ubuntu headers package
   ([the ZFS guest recipe record][zfs-guest-recipe-record]).
   A CachyOS userspace would have to work on that kernel,
   and CachyOS kernel modules would not load on it.
- **What mvm would have to do for the template route.**
   Boot a supported Beam machine and replace its root from inside,
   re-create Beam's VM services in the new root,
   choose `system: 'cachyos'` for the recipe instead of the Ubuntu default
   ([`stored-image-bake.ts:376`](../src/backend/beam/stored-image-bake.ts#L376-L380)),
   run the recipe and trace removal as the bake does now,
   and save the template with `beam vm template create`
   ([`stored-image-bake.ts:399-426`](../src/backend/beam/stored-image-bake.ts#L399-L426)).
   mvm's 24-hour expiry and one-bake lock would apply as they do for the Ubuntu template
   ([what a baked dev-tools template on Beam is](what-a-baked-dev-tools-template-on-beam-is.md)).
- **Cost of that route.**
   One small spot bake machine for the minutes the recipe and the root replacement take:
   mvm's existing bake uses a 2 vCPU,
   4 GiB spot machine
   ([what a baked dev-tools template on Beam is](what-a-baked-dev-tools-template-on-beam-is.md)).
   The stored template is storage,
   not billed yet and planned at 0.0001 USD per GB-hour
   ([Beam's VM storage page][beam-vm-storage]).
   There is also the engineering cost of reproducing Beam's VM services in CachyOS,
   which no Beam page documents.
- **What only a real try shows for `beam`.**
   Whether a CachyOS root installed from inside a Beam VM boots under the microVM,
   keeps `beam vm exec` and `beam vm template create` working,
   and produces a template whose new machines boot and answer,
   whether `/boot/beam/vmlinux` from CachyOS changes the kernel Beam boots,
   and which x86-64 level the VM's virtual CPU shows to CachyOS's glibc loader.

## What I would build first for each backend

- **Building `beam-container` first means the image-ID path.**
   One Containerfile taking `ARG CACHYOS_IMAGE` and starting `FROM ${CACHYOS_IMAGE}`,
   with coreutils,
   a shell,
   `git`,
   `curl`,
   `tar` and the package manager in it,
   plus the code that runs `beam image build --dockerfile ... --format json`,
   records the returned ID and passes it as `--image-id` to `beam container create`
   ([`create.ts:184`](../src/backend/beam-container/create.ts#L184-L202)).
   That is likely about five files:
   the Containerfile,
   a module that resolves mvm's image names to Beam image IDs and probes the guest level,
   `create.ts`,
   the argument path that carries the image ID from the CLI and offers,
   and one unit test file.
   The count is an estimate of the change's shape,
   not a measurement.
- **Building `beam` first means the refusal.**
   Since Beam documents no supported non-Debian VM base,
   the first thing to build is one refusal in [`create-setup.ts`](../src/backend/beam/create-setup.ts)
   or beside the rented-machine refusals,
   answering `cachyos`,
   `cachyos-plain` and a CachyOS registry reference with a
   sentence that names Beam's Debian/Ubuntu VM requirement and builds nothing.
   That is likely one source file and its unit test file,
   about two files.
   If the owner wants the inside-replaced template route pursued,
   the first step there is a disposable probe on one rented Beam machine,
   not mvm code.

[beam-vm-configuration]: https://docs.beam.cloud/v2/vm/configuration.md
[beam-vm-storage]: https://docs.beam.cloud/v2/vm/storage.md
[beam-vm-cli]: https://docs.beam.cloud/v2/vm/cli.md
[beam-vm-overview]: https://docs.beam.cloud/v2/vm/overview.md
[beam-sandbox-configuration]: https://docs.beam.cloud/v2/sandbox/configuration.md
[beam-sandbox-overview]: https://docs.beam.cloud/v2/sandbox/overview.md
[beam-container-images]: https://docs.beam.cloud/v2/environment/custom-images.md
[gate-image-on-rented-cpu]: ../../../../doc/troubleshooting/a-gate-image-built-on-this-workstation-cannot-run-on-a-rented-machine.md
[zfs-guest-recipe-record]: ../../../../doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md
