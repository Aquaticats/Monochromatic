# Windows Server 2025 and virtio-win 0.1.302: VirtIO boot stalls on the logo without a boot-start viostor service

## Symptom

A Windows template bake installs Windows onto a SATA disk and gets a guest-agent answer.
After redefining the machine with the disk on VirtIO,
the agent wait fails:

```text
mvm: guest agent on template-setup did not respond within 300s
```

That text is from the Depot run quoted in [issue 1109](https://github.com/Aquaticats/Monochromatic/issues/1109).
The failing state does not show a blue screen or a shutdown:
the guest stays on the Windows logo and spinner.
On the local libvirt backend a guest whose boot disk is on VirtIO,
with no `HKLM\SYSTEM\CurrentControlSet\Services\viostor` key,
showed the logo and spinner on `virsh screenshot` at 30 seconds and at 75 seconds,
and no `guest-ping` answer arrived in 75 seconds
([depot VM runtime paths](depot-vm-runtime-paths.md) records the Depot boundary that led here).

The next boot after the stuck VirtIO boot enters the Windows Recovery Environment,
whose screen reads `Choose an option`.

Two catalogs on the same Windows Server 2025 evaluation image and virtio-win 0.1.302 ISO:

- Working cleanly:
  a guest whose registry carries `viostor` with `Start` 0
  booted on VirtIO and answered `guest-ping` in 8 to 10 seconds.
  This covers a fresh bake on 2026-12-20
  (wait started `03:06:07.042Z`,
  agent ready `03:06:22.803Z`),
  a guest created from that template (agent ready in about 7 seconds),
  and two experiment controls (about 10 seconds and about 8 seconds).
- Failing:
  the same guest after deleting the `viostor` service key and its
  `Enum\PCI\VEN_1AF4&DEV_1001&SUBSYS_00021AF4&REV_00` device instances,
  keeping the `viostor.inf` package in the DriverStore and as `C:\Windows\INF\oem1.inf`.
  The VirtIO boot left the agent unanswered for 75 seconds;
  the wait was stopped there,
  not carried to the 300-second limit.

## Root cause

`viostor.inf` declares the storage service as boot-start:

```ini
; virtio-win/kvm-guest-drivers-windows/viostor/viostor.inx#L69-L74 at 947897c5cd59e8e78e320929cabb54373185833f
[scsi_inst.Services]
AddService = viostor, 0x00000002 , scsi_Service_Inst, scsi_EventLog_Inst

[scsi_Service_Inst]
StartType      = %SERVICE_BOOT_START%
```

and defines the value as zero:

```ini
; virtio-win/kvm-guest-drivers-windows/viostor/viostor.inx#L121 at 947897c5cd59e8e78e320929cabb54373185833f
SERVICE_BOOT_START     = 0
```

The source links are commit-pinned:
[virtio-win viostor.inx lines 69 to 74](https://github.com/virtio-win/kvm-guest-drivers-windows/blob/947897c5cd59e8e78e320929cabb54373185833f/viostor/viostor.inx#L69-L74)
and [line 121](https://github.com/virtio-win/kvm-guest-drivers-windows/blob/947897c5cd59e8e78e320929cabb54373185833f/viostor/viostor.inx#L121).

Windows loads this boot-start service before reading the boot disk.
With the package in the DriverStore but no `Services\viostor` key,
the VirtIO boot cannot read its system volume,
so Windows never reaches Plug and Play that would bind the driver,
and the guest agent channel never comes up.

The bake's SATA pass leaves that binding to the guest tools installer:
during the fresh bake on 2026-12-20,
`C:\Windows\INF\setupapi.dev.log` records the WinPE-injected driver as
`is boot-critical` at `22:02:42` in `C:\Windows\Panther\setupact.log`,
then records `pnputil.exe /add-driver F:\viostor\w11\amd64\*.inf /install`
at `03:05:29` and the MSI device install at `03:05:53`,
both with `Unable to find any matching devices`.
No VirtIO block device exists during the SATA pass,
so neither install can bind `viostor` to a device there.
A working guest from that bake did carry the service with `Start` 0
(`ImagePath` `System32\DriverStore\FileRepository\viostor.inf_amd64_2fc8a27a8c1b757c\viostor.sys`).

The two-stage recipe is described by PegaProx's ESXi migration doc:

```markdown
<!-- pegaprox/project-pegaprox/docs/esxi-windows-prep.md#L57-L64 at f90e1e77fd47a059460b840e0351bb487d21cdc4 -->
Windows 8 and later do not bind the VirtIO SCSI driver at an early
boot from offline registry changes alone (Server 2025 stopped with
INACCESSIBLE_BOOT_DEVICE). So the first boot runs with the boot disk on SATA (AHCI) and a
VirtIO SCSI device present (the other disks, or a 1 GiB temporary disk): Plug and Play
installs the driver for it.
```

The source link is commit-pinned:
[PegaProx esxi-windows-prep.md lines 57 to 64](https://github.com/pegaprox/project-pegaprox/blob/f90e1e77fd47a059460b840e0351bb487d21cdc4/docs/esxi-windows-prep.md#L57-L64).

### Earlier reading that was wrong

An earlier reading took "Plug and Play installs the driver for it" to mean a stored device
instance under `Enum\PCI\VEN_1AF4&DEV_1001...` had to remain.
Experiment 1 disproved that for this guest:
after removing both device instances while keeping `Services\viostor` with `Start` 0,
the VirtIO boot answered `guest-ping` in about 10 seconds.
Removing the `Services\viostor` key as well was what produced the stuck boot.
A boot-start service is therefore the prerequisite the bake must check.

The original Depot guest disk and registry were not available in this session
(the `logger-vm-evidence` artifact is not on disk).
Attributing that run's timeout to a missing boot-start service is an inference
from the matching symptom,
not a read of that guest's registry.

### The change in mvm

`package/mvm/cli/src/template-definition.ts:132` builds a binding definition
that keeps the installed disk on SATA and adds a throwaway disk on VirtIO:

```ts
// package/mvm/cli/src/template-definition.ts:139-150
  return domainXml({
    diskBus: 'sata',
    diskPath,
    extraDisks: [
      {
        diskBus: 'virtio',
        path: bindDiskPath,
      },
    ],
    name: TEMPLATE_VM_NAME,
    osFamily: 'windows',
  },);
```

`package/mvm/cli/src/template-windows-virtio.ts:89` creates the throwaway disk,
boots that definition,
waits for the guest agent,
then checks that the guest has the boot-start service before the VirtIO boot:

```ts
// package/mvm/cli/src/template-windows-virtio.ts:45
const VIOSTOR_BOOT_START_CHECK_COMMAND: string = String.raw`$s = Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Services\viostor' -ErrorAction SilentlyContinue; if ($s -and ($s.Start -eq 0)) { exit 0 }; exit 1`;
```

```ts
// package/mvm/cli/src/template-windows-virtio.ts:123-133
  const viostorCheck = await runGuestCommand({
    command: VIOSTOR_BOOT_START_CHECK_COMMAND,
    domain: `${VM_PREFIX}${TEMPLATE_VM_NAME}`,
    limits: DEFAULT_GUEST_EXEC_LIMITS,
    osFamily: 'windows',
    shell: 'powershell.exe',
  },);
  if (viostorCheck.exitCode !== 0) {
    throw new Error(
      String.raw`the Windows template guest does not have the viostor storage service set to boot-start after the binding boot, so the VirtIO verification boot would not load its disk. Check that the virtio-win ISO in the image cache has viostor\w11\amd64\viostor.inf and read C:\Windows\INF\setupapi.dev.log inside the guest. The template was not saved.`,
    );
  }
```

A failed check throws instead of starting the VirtIO verification boot that would wait 300 seconds.

## Verification

Versions under test:

- Windows Server 2025 evaluation ISO,
  `windows-server-2025-eval.iso` cached 2026-11-30.
- virtio-win 0.1.302 ISO,
  `virtio-win.iso` cached 2026-11-30;
  the guest reports the driver as `07/22/2026,100.103.104.30200`.
- mvm from this checkout,
  libvirt session backend,
  on the host running 2026-12-19.

The runnable harness for the mvm side is the unit suite on stand-ins:

```sh
# package/mvm/cli, run from the repository root
pants --no-pantsd run //:test -- package/mvm/cli/src/a-windows-bake-binds-its-virtio-storage-driver-before-the-switch.unit.test.ts
```

It covers the binding definition,
the order of definitions,
the throwaway disk creation and
removal,
and the failure that stops the bake before the VirtIO verification definition when
the guest check reports nonzero.

The guest-side observation that fixes the cause is repeatable against a disposable guest
made from a baked Windows template:

1.  Boot it on SATA and wait for the guest agent.
2.  In the guest,
    delete `HKLM\SYSTEM\CurrentControlSet\Services\viostor` and
    `HKLM\SYSTEM\CurrentControlSet\Enum\PCI\VEN_1AF4&DEV_1001&SUBSYS_00021AF4&REV_00`,
    then shut down.
    The DriverStore package and `C:\Windows\INF\oem1.inf` stay.
3.  Define the domain with the disk alone on VirtIO,
    start it,
    and poll `virsh --connect qemu:///session qemu-agent-command mvm-template-setup '{"execute":"guest-ping"}'`.
    Since 2026-12-23 each bake's domain has a name of its own,
    `mvm-template-bake-<image>-pid<process>-<random>`,
    which the bake logs.
    The failing catalog:
    no answer,
    and the display stays on the Windows logo and spinner.
4.  Define the domain with the disk on SATA and a throwaway 1 GiB disk on VirtIO,
    start it,
    and wait for the agent.
    The guest answers;
    `Get-ItemProperty HKLM:\SYSTEM\CurrentControlSet\Services\viostor` shows `Start` 0,
    and `Get-PnpDevice -Class SCSIAdapter` shows `Red Hat VirtIO SCSI controller` with status `OK`.
5.  Shut down,
    remove the throwaway disk,
    boot the disk alone on VirtIO,
    and wait for the agent.
    The working catalog:
    the agent answers in about 8 seconds.

The unit test was also shown to fail before the fix was restored:
reverting the binding boot failed with `expected 1 to equal 2` definitions,
making the binding definition the verification definition failed on the missing throwaway disk,
giving the binding definition `network: 'none'` failed the bake-definition network test,
ignoring `extraDisks` failed the extra-disk tests,
and removing the boot-start check failed the new diagnostic test.

A fresh bake with the fix on 2026-12-20 logged the binding boot's agent wait from
`04:03:52.713Z` to the agent ready at `04:04:05.187Z`,
passed the boot-start check before shutting the guest down,
logged the VirtIO verification wait from `04:04:12.306Z` to the agent ready at
`04:04:21.583Z`,
and saved the template.
The guest `win1109fix` created from that template answered `guest-ping` at
`04:04:57.813Z`.

## Verified workarounds

- The landed mvm bake boot:
  create a throwaway VirtIO disk beside the SATA boot disk,
  wait for the guest agent,
  check `Services\viostor` has `Start` 0,
  shut down,
  remove the throwaway disk,
  then boot the disk on VirtIO.
  Tradeoff:
  one extra Windows boot (about 8 seconds to the agent answer here)
  and a throwaway qcow2 file created and removed during the bake.
  The guest check also stops the bake before the 300-second timeout when the driver package
  or its binding is missing.
- The manual guest recipe in Verification steps 2 to 5 does the same by hand.
  Tradeoff:
  it needs guest access,
  a spare disk,
  and two boots per guest;
  it does not change a template already baked without the service.

## What does not work

- Waiting longer for the guest agent does not make a missing boot-start service load.
  In the failing catalog the guest stayed on the boot logo at 30 and 75 seconds
  and the next boot entered Windows Recovery Environment.
- Installing the drivers on the SATA pass alone.
  `pnputil /add-driver ... /install` and the MSI device install report
  `Unable to find any matching devices` because no VirtIO disk is present then.
- Deleting only the device instances while keeping `Services\viostor` was not a failure:
  that guest still booted on VirtIO and answered the agent.

## Upstream filing decision

No upstream issue or comment is filed.

1.  The behavior is Windows' boot-driver loading and driver-provisioning design;
    the virtio-win INF correctly declares `viostor` as a boot-start service.
    The fault was in the mvm bake's assumption that the SATA pass binds that service.
2.  There is no upstream defect to fix here.
3.  The two-stage SATA boot with a temporary VirtIO device is a supported and documented
    migration use case,
    as the PegaProx doc shows.
4.  Contribution welcome was not assessed because no upstream change is proposed.
5.  No upstream fix is expected because no upstream defect is identified.
6.  The minimal fix is the consumer-side bake change implemented and tested in this repository;
    no upstream prototype is proposed.

`.out-of-scope/` holds no entry for Windows,
virtio-win or libvirt.
