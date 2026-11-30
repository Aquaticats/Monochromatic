# What each log in this folder is

- `mvm-create-*.txt`,
  `mvm-destroy-*.txt`:
  `mvm`'s own lines for one machine,
  with the address and the instance identifier replaced.
- `guest-facts-*.txt`:
  what the machine answered about itself before its prepare.
- `guest-build-*.log.txt`:
  the in-guest build's log,
  with the sampler's peak line and the driver's own `find` beside the fallback this round added.
- `container-build-*.log.txt`:
  the container's whole output,
  with its own `memory.peak` and the path of the executable it built.
- `container-cargo-*.log.txt`:
  the container build's cargo output.
- `container-executables-*.txt`,
  `container-needed-*.txt`:
  the executables cargo reported and the one the round packed.
- `lost-event-arm-*.log`:
  the case log the driver pulls back,
  which its marker check reads.
- `lost-event-judge-*.log`:
  the judge's output.
- `guest-lost-event-arm-step-*.log.txt`:
  the case script's own step log,
  which says where the script stopped when it stopped.
- `listing-counts-*.txt`:
  what a `mvm list` read held,
  as counts.
- `host-load-before-*.txt`:
  this host's load average and available memory when the arm started.
- `image-*.txt`:
  whether the image tag stood,
  or the image build's log.
