set -eu
# package/git-policy/cli: this round's measurement inside its rented machine: both arms' release binaries, the page's
# two shapes, four passes each, alternating which arm goes first, and native Git's own commit as the third arm.
export HOME=~
export PATH=/opt/git/bin:~/.cargo/bin:/usr/local/bin:/usr/bin:/bin
mkdir --parents ~/rt
mkdir --parents ~/rt/monochromatic-git-policy-cli
echo "MEASURE: $(date --iso-8601=seconds) starts"
python3 /mnt/shared/carried-stat-measure.py \
  --binary ~/bins/carried \
  --other ~/bins/base-11cdf582ad \
  --root ~/git-policy-cli-rented/measure \
  --runtime ~/rt \
  --shape a,b \
  --passes 4 \
  --label rented
echo "MEASURE: $(date --iso-8601=seconds) ends"
