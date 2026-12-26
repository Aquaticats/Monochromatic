#!/bin/bash
set -euxo pipefail
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq
apt-get install -y -qq --no-install-recommends flatpak ostree nginx gnupg ca-certificates curl rsync >/dev/null
flatpak --version
ostree --version
nginx -v
id publisher 2>/dev/null || useradd --create-home --shell /bin/bash publisher
id consumer 2>/dev/null || useradd --create-home --shell /bin/bash consumer
id other 2>/dev/null || useradd --create-home --shell /bin/bash other
id short 2>/dev/null || useradd --create-home --shell /bin/bash short
mkdir -p /home/publisher/dev /home/publisher/gnupg
chmod 700 /home/publisher/gnupg
chown -R publisher:publisher /home/publisher
mkdir -p /srv/www /srv/publish /log
chown -R publisher:publisher /srv
chmod 755 /srv /srv/www
mkdir -p /root/report
echo stage1-done
