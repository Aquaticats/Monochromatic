set -eu
# package/git-policy/cli: this round's measurement inside its rented machine: both arms' release binaries, the page's
# two shapes, four passes each, alternating which arm goes first, and native Git's own commit as the third arm.
export HOME=/home/ubuntu
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
mkdir --parents /home/ubuntu/rt
mkdir --parents /home/ubuntu/rt/monochromatic-git-policy-cli
echo "MEASURE: $(date --iso-8601=seconds) starts"
python3 /mnt/shared/carried-stat-measure.py \
  --binary /home/ubuntu/bins/carried \
  --other /home/ubuntu/bins/base-11cdf582ad \
  --root /home/ubuntu/git-policy-cli-rented/measure \
  --runtime /home/ubuntu/rt \
  --shape a,b \
  --passes 4 \
  --label rented
echo "MEASURE: $(date --iso-8601=seconds) ends"
