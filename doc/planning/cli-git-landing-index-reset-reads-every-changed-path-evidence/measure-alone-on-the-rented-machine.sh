set -eu
# package/git-policy/cli: the measurement alone, run after `run-on-the-rented-machine.sh` has built both trees and run
# the control against each. The socket path rule is what this file exists for: the runtime directory must be short.

export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
ulimit -n "$(ulimit -Hn)"

mkdir --parents /home/ubuntu/rt
# The repositories and services of the run that came before this one are made again from the fixture.
echo "MEASURE: $(date --iso-8601=seconds) starts the measurement alone"
python3 /mnt/shared/walk-once-measure.py \
  --binary /home/ubuntu/git-policy-cli-rented/mended-target/release/monochromatic-git-policy-cli \
  --other /home/ubuntu/git-policy-cli-rented/unmended-target/release/monochromatic-git-policy-cli \
  --root /home/ubuntu/git-policy-cli-rented/measure \
  --runtime /home/ubuntu/rt \
  --shape a,b,c \
  --passes 4 \
  --label rented
echo "MEASURE: $(date --iso-8601=seconds) ends the measurement alone"
