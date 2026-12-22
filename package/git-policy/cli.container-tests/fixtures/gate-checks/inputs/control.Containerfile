# What: the image the download step's control runs in: the gate's own base image, which carries the Python the build's
#       step runs, with the step's program and its control beside each other under /control.
# Why:  the control gives each case a name of its own and answers that name with addresses of its own, so it needs a
#       network namespace and a name resolver nothing else uses. A container is that namespace (rootless podman gives a
#       container one of its own, and a run with no network gives it nothing else), and the container's own /etc/hosts and
#       /etc/nsswitch.conf are the files the control writes.
# Build: CONTROL_BASE_IMAGE is the gate base image `bin/native-test-base.ts` builds, which the resolver's CachyOS image
#       and this repository's Containerfile decide (rule BXD, doc/decision/container-base-distro.md). It is never typed
#       here: a CachyOS update, or a change to the gate base, moves it.
# Context: this folder, which holds the step's program and its control.
ARG CONTROL_BASE_IMAGE
FROM ${CONTROL_BASE_IMAGE}
COPY browserslist-data-download.py /control/browserslist-data-download.py
COPY browserslist-data-download-control.py /control/browserslist-data-download-control.py
WORKDIR /control
CMD ["python", "browserslist-data-download-control.py"]
