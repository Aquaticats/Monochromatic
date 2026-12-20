# What the Google Cloud probe measured

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-19T19:07:24-05:00,
and its report cites no owner acceptance.
What is done:
the run created one IAP firewall rule,
one Cloud Router and one Cloud NAT gateway in the probe's region,
and probe machines that it destroyed again;
this page records startup,
the guest's cgroup I/O weight support,
the published prices,
and the checks that nothing of the run remains but those three network resources.
What is checked:
the real `gcloud` 596.0.1 calls,
their exit statuses and outputs,
two empty instance listings after each destroy,
the disks listing after each destroy,
the final project inventory,
and the pricing pages read on 2026-12-19.
What is open:
an invoice total was not read through `gcloud`,
the Cloud NAT data-transfer volume was not measured,
the kernel configuration could not be read in the guest,
and the live-label class of the branch needs the merge-time scan.

The project id is masked as `bl...` throughout.
The machine label is not recorded here;
the round's two-letter prefix is `qk`.

## The resources in the project

The signed-in `gcloud` configuration named project `bl...`,
and the active principal was the existing user login.
The project IAM policy held that user as `roles/owner`,
whose included permissions cover `iap.tunnelInstances.accessViaIAP`,
`compute.instances.create`,
`compute.instances.delete`,
`compute.instances.get` and `compute.instances.list`.
No IAM binding was added or changed.

The run created these three resources and left them in the project:

- firewall rule `mvm-iap-ssh`:
  ingress TCP port 22,
  source Google's published IAP TCP forwarding range,
  target tag `mvm-ssh`,
  priority 1000 on the default network,
  enabled;
- Cloud Router `mvm-probe-router`:
  region `northamerica-northeast1`,
  network `default`;
- Cloud NAT `mvm-probe-nat`:
  PUBLIC,
  `AUTO_ONLY` external IP allocation,
  all subnet IP ranges of the default network,
  on router `mvm-probe-router`.

No external address was created;
the project address listing was empty after the run.

## 1. Machine and request

`gcloud version` read on 2026-12-19:

```text
# package/mvm/cli/doc/what-the-google-cloud-probe-measured.md
Google Cloud SDK 596.0.1
core 2026.12.17
```

The owner's region answer is "global,
everywhere,
auto fallback.".
The probe chose zone `northamerica-northeast1-a` in region `northamerica-northeast1`,
the design's default region and its measured cheapest spot zone on 2026-12-19.
No default region was set in `gcloud` or the project.

The successful `gcloud compute instances create` arguments,
without the project id,
with the machine label and the host public key replaced by placeholders:

```sh
# package/mvm/cli/doc/what-the-google-cloud-probe-measured.md
gcloud compute instances create <probe-machine> \
  --zone=northamerica-northeast1-a \
  --machine-type=n4-highcpu-4 \
  --image-family=ubuntu-2404-lts-amd64 \
  --image-project=ubuntu-os-cloud \
  --boot-disk-size=20GB \
  --boot-disk-type=hyperdisk-balanced \
  --no-service-account --no-scopes \
  --network=default \
  --subnet=default \
  --no-address \
  --tags=mvm-ssh \
  --labels=mvm=true \
  --metadata=ssh-keys=ubuntu:<host-public-key> \
  --provisioning-model=SPOT \
  --instance-termination-action=DELETE \
  --format=json(name,zone.basename(),status,machineType.basename(),scheduling.provisioningModel,scheduling.instanceTerminationAction)
```

The design's create request names a 20 GiB `pd-balanced` boot disk.
This run tried that first and Compute Engine refused it with:

```text
ERROR: (gcloud.compute.instances.create) Could not fetch resource:  - pd-balanced disk type cannot be used by n4-highcpu-4 machine type.
```

The N4 machine series supports Hyperdisk rather than Persistent Disk,
so the create was repeated with `--boot-disk-type=hyperdisk-balanced`
and succeeded on the second attempt.
The Hyperdisk Balanced boot disk is 20 GB
and carried no project credential.
[`compute-engine-n4-machines-refuse-a-pd-balanced-boot-disk.md`](../../../../doc/troubleshooting/compute-engine-n4-machines-refuse-a-pd-balanced-boot-disk.md)
records the refusal.

The private key stayed on the host;
only its public half went into the instance metadata under the `ubuntu` account.
The run's first ssh-keygen attempt under its scratch folder was refused by the
`ssh-keygen` AppArmor profile,
so the probe used the host's existing managed keypair for `gcloud compute ssh`.
[`apparmor-ssh-keygen-refuses-a-key-in-a-runs-scratch-folder.md`](../../../../doc/troubleshooting/apparmor-ssh-keygen-refuses-a-key-in-a-runs-scratch-folder.md)
records that refusal.

The `gcloud compute instances describe` fields read while the machine ran:

- machine type:
  `n4-highcpu-4`;
- provisioning model:
  `SPOT`;
- termination action:
  `DELETE`;
- boot disk size:
  `20` GB;
- boot disk type from `gcloud compute disks list`:
  `hyperdisk-balanced` (the instance describe reports disk mode `PERSISTENT`);
- boot disk auto-delete:
  `true`;
- network interfaces:
  `nic0`,
  with no `accessConfigs`;
- labels:
  `mvm=true`;
- service accounts:
  none attached (`--no-service-account --no-scopes`;
  the metadata token endpoint returned HTTP 404 in section `3. Disk weight`).

The machine was created and destroyed three times in total across the probe
attempts,
and every one was deleted before that attempt ended:

- attempt 1:
  startup could not be reached because the workstation's OpenSSH
  refused `/etc/ssh/ssh_config.d/20-systemd-ssh-proxy.conf` with
  `Bad owner or permissions`;
- attempt 2:
  startup succeeded,
  and the guest scope command failed;
- attempt 3:
  the complete set of readings on this page.

The OpenSSH refusal and its `-F /dev/null` workaround are recorded in
[`openssh-refuses-this-machines-ssh-config-symlink-owned-by-nobody.md`](../../../../doc/troubleshooting/openssh-refuses-this-machines-ssh-config-symlink-owned-by-nobody.md).

## 2. Startup

Timestamps are ISO 8601 with `-05:00` offset;
monotonic values are seconds from the host's monotonic clock.

- `t0`,
  just before the successful create starts:
  `2026-12-19T19:01:27.386-05:00`,
  monotonic `388802.145988901`;
- `t1`,
  when the create returned successfully with status `RUNNING`:
  `2026-12-19T19:01:37.278-05:00`,
  monotonic `388812.038535459`;
- `t2`,
  when the first `gcloud compute ssh ... --command true`
  answered successfully through the IAP tunnel:
  `2026-12-19T19:02:08.613-05:00`,
  monotonic `388843.373474174`;
- `t3`,
  when `cloud-init status --wait` inside the guest exited 0:
  `2026-12-19T19:02:12.983-05:00`,
  monotonic `388847.74302681`.

The reported figures:

- `t1 - t0`:
  9.892 s;
- `t2 - t1`:
  31.335 s;
- `t3 - t0`:
  45.597 s;
- `t3 - t2`:
  4.370 s.

The guest's `uname -r` was `7.0.0-1021-gcp`,
and `/etc/os-release` `PRETTY_NAME` was `"Ubuntu 24.04.5 LTS"`.

Attempt 2,
which failed later at the guest scope command,
read the startup figures too:
`t1 - t0` 9.333 s,
`t2 - t1` 31.649 s and
`t3 - t0` 43.804 s,
with the same kernel and Ubuntu release.
That was a failed run of the same probe rather than a second deliberate boot.

## 3. Disk weight

Inside the guest the run recorded these command answers and exit statuses:

- `uname -r`:
  exit 0,
  `7.0.0-1021-gcp`;
- `grep -E '^PRETTY_NAME=' /etc/os-release`:
  exit 0,
  `PRETTY_NAME="Ubuntu 24.04.5 LTS"`;
- `grep -w io /proc/cgroups`:
  exit 1,
  no output;
- `cat /proc/cgroups`:
  exit 0,
  it lists `blkio` with enabled column `1`
  and has no line whose name is `io`;
- `cat /sys/fs/cgroup/cgroup.controllers`:
  exit 0,
  `cpuset cpu io memory hugetlb pids rdma misc dmem`;
- `cat /sys/fs/cgroup/cgroup.subtree_control`:
  exit 0,
  `cpu memory pids`;
- `cat /proc/mounts | grep cgroup2`:
  exit 0,
  `cgroup2 /sys/fs/cgroup cgroup2 rw,nosuid,nodev,noexec,relatime,nsdelegate,memory_recursiveprot 0 0`;
- `systemd-run --scope --slice=workload.slice --property=IOWeight=100 -- sh -c 'cat /proc/self/cgroup; cat /sys/fs/cgroup$(cut -d: -f3 /proc/self/cgroup)/io.weight'`
  as `ubuntu` with no `sudo`:
  exit 1,
  stderr:
  `Scope command line contains environment variable, which is not expanded by default for now, but will be expanded by default in the future. Use --expand-environment=yes/no to explicitly control it as needed.`
  followed by
  `Failed to start transient scope unit: Interactive authentication required.`;
- the same command with `--expand-environment=no` only:
  exit 1 with
  `Failed to start transient scope unit: Interactive authentication required.`;
- the same command prefixed by `sudo --non-interactive --`
  with `--expand-environment=no`:
  exit 0,
  stdout:
  `0::/workload.slice/run-<id>.scope`
  and `default 100`;
- an in-scope presence check under the same root scope:
  exit 0,
  cgroup `/workload.slice/run-<id>.scope`,
  `controllers=io memory pids`,
  files `io.max`,
  `io.pressure`,
  `io.prio.class`,
  `io.stat` and `io.weight`,
  `io.weight` present and reading `default 100`;
- `cat /sys/fs/cgroup/workload.slice/cgroup.subtree_control` after the scope ended:
  exit 0,
  empty;
- `cat /sys/fs/cgroup/workload.slice/cgroup.controllers` after the scope ended:
  exit 0,
  `cpu memory pids`;
- `systemctl --version | head -n 1`:
  exit 0,
  `systemd 255 (255.4-1ubuntu8.19)`;
- a `/proc/config.gz` read:
  exit 0,
  `no-proc-config-gz`,
  so the guest's kernel configuration options
  were not read.

`io.weight` exists in a fresh Compute Engine Ubuntu 24.04.5 guest inside a
root-started `systemd-run --scope` under `workload.slice`,
and the scope's `IOWeight=100` sets it to `default 100`.
The design's exact scope command as written,
without `sudo` and without `--expand-environment=no`,
does not work from the `ubuntu` account over non-interactive SSH.
[`systemd-run-in-a-compute-engine-ubuntu-guest-needs-root-and-expand-environment-no.md`](../../../../doc/troubleshooting/systemd-run-in-a-compute-engine-ubuntu-guest-needs-root-and-expand-environment-no.md)
records the failure and the root-started form.

The guest's credential checks:

- `curl` to the metadata service-accounts directory:
  HTTP 200 with an empty body;
- `curl` to the metadata default token path:
  HTTP 404;
- `/root/.config/gcloud`:
  absent;
- `/home/ubuntu/.config/gcloud`:
  absent;
- files named `*.json`,
  `*.pem` or `*gcloud*` under `/root` and `/home/ubuntu`
  to depth 3:
  none found;
- `gcloud` binary:
  `/snap/bin/gcloud`,
  present in the Ubuntu image with no configuration or credential.

## 4. Price

The probe machine was:

- machine type `n4-highcpu-4`,
  region `northamerica-northeast1`,
  zone `northamerica-northeast1-a`;
- provisioning model `SPOT`;
- boot disk `hyperdisk-balanced`,
  20 GB;
- network route IAP tunnel with no external address.

Published prices read on 2026-12-19:

- spot rate for `n4-highcpu-4` in `northamerica-northeast1`:
  `$0.02964` per hour,
  quoted from `https://cloud.google.com/spot-vms/pricing?hl=en`
  (N4 high-CPU machine types,
  Montreal row:
  `n4-highcpu-4 | 4 | 8 GiB | $0.02964 / 1 hour`);
- standard on-demand rate for the same type and region:
  `$0.168556392` per hour,
  quoted from `https://cloud.google.com/products/compute/pricing/general-purpose?hl=en`
  (N4 high-CPU machine types,
  Montreal row:
  `Default* (USD) $0.168556392 / 1 hour`);
- Hyperdisk Balanced provisioned space:
  `$0.088` per gibibyte month,
  `$0.000120548` per gibibyte hour,
  quoted from `https://cloud.google.com/compute/disks-image-pricing?hl=en`
  (Montreal row:
  `$0.088 / 1 gibibyte month`);
- `pd-balanced` provisioned space,
  the design's requested type and refused by N4:
  `$0.11` per gibibyte month,
  `$0.000150685` per gibibyte hour,
  from the same Disks and images pricing page for Montreal;
- Cloud NAT Public NAT prices from `https://cloud.google.com/nat/pricing?hl=en`:
  `$0.0014` per hour per VM assigned to the gateway up to 32 VMs,
  `$0.045` per GiB processed,
  and `$0.005` per hour for a static or ephemeral external IP used by a NAT gateway;
- the billing model from `https://cloud.google.com/compute/vm-instance-pricing?hl=en`:
  a minimum of 1 minute,
  then 1-second increments;
- the disk pricing basis from `https://cloud.google.com/compute/disks-image-pricing?hl=en`:
  `All disk-related charges in this section are prorated based on a granularity of seconds.`.

Billed life:

- `t_start`:
  `2026-12-19T19:01:27.386-05:00`;
- `t_end`:
  `2026-12-19T19:04:01.110-05:00`,
  when `gcloud compute instances delete` returned 0;
- elapsed:
  153.724 s (2 min 33.724 s);
- the destroy command itself took 52.171 s;
- billed seconds at the 1-minute minimum then 1-second increments:
  154 s rounded up.

Computed published-price estimate,
excluding tax:

- machine-hour charge at the spot rate:
  `$0.00126566` for 153.724 s
  (`$0.00126793` when rounded to 154 billed seconds);
- boot disk charge:
  `20 * $0.000120548 * 153.724 / 3600 = $0.00010295`;
- NAT gateway and one NAT external IP for the probe's life:
  `($0.0014 + $0.005) * 153.724 / 3600 = $0.00027329`;
- total identified estimate:
  `$0.00164190` for the elapsed time,
  plus NAT data processing at `$0.045` per GiB.

The NAT data volume and any invoice total were not read,
so the data charge and the final bill stay open.
The standard rate was read and is now measured for the pinned table:
`$0.168556392` per hour for `n4-highcpu-4` in `northamerica-northeast1` on 2026-12-19.
No standard machine was billed.

The router,
NAT gateway and firewall rule stay in the project by the owner's choice.
The Cloud NAT pricing page prices the gateway per VM assigned at `$0.0014` per hour
and each external IP used by it at `$0.005` per hour,
so its standing cost continues while a machine uses it.

## 5. Probe cleanup and checks

The destroy command was
`gcloud compute instances delete <probe-machine> --zone=northamerica-northeast1-a --quiet`.
Its exit status was 0 and its answer was masked to
`Deleted [<instance-url with project id masked>]`.
Two instance listing reads an interval apart returned `[]`
at `2026-12-19T19:04:01.111-05:00` and `2026-12-19T19:04:07.643-05:00`.
`gcloud compute disks list` returned `[]` after the destroy.
The final inventory at `2026-12-19T19:04:30-05:00` was:

- instances:
  `[]`;
- disks:
  `[]`;
- snapshots:
  `[]`;
- addresses:
  `[]`;
- routers:
  `mvm-probe-router`;
- Cloud NAT:
  `mvm-probe-nat`;
- firewall rules:
  the four default rules and `mvm-iap-ssh`.

The machine count is three created and three destroyed across the three probe
attempts,
with the reasons given under section `1. Machine and request`.
Each attempt confirmed the machine gone and the disks listing empty.
No machine label was written into this record or the branch;
the live-label class of the branch is unverified here,
and the merge-time scan before merging is the step that decides it.

The exit statuses of every recorded command were collected in the run's log;
the full attempt logs,
the failed attempts' outputs and the final inventory
are named in the run's report.

`pants --no-pantsd export-codegen //:check.files` passed before the last push
and printed `check: every generated file is up to date`.
An earlier run in this worktree named drift in `.cache/path.bash` and
`.cache/path.fish`;
`pants --no-pantsd export-codegen //:sync.files` regenerated those two ignored
files before the passing run.
