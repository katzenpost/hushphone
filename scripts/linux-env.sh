#!/bin/sh
# Prepare the pinned Ubuntu 22.04 image (the container in release.yml) for a Linux release
# build: packages from one Ubuntu snapshot, and rustup. Run as root inside the image.
set -eu
snapshot=20261027T000000Z
# The snapshot server needs https; the certificates do not touch the build.
apt-get update
DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends ca-certificates
cat > /etc/apt/sources.list <<EOF
deb https://snapshot.ubuntu.com/ubuntu/$snapshot jammy main universe
deb https://snapshot.ubuntu.com/ubuntu/$snapshot jammy-updates main universe
deb https://snapshot.ubuntu.com/ubuntu/$snapshot jammy-security main universe
EOF
apt-get -o Acquire::Check-Valid-Until=false update
# The snapshot's versions win, downgrading what the image or the workflow's first step installed
# from today's archive (such as git's libexpat1), which its -dev packages would not match.
cat > /etc/apt/preferences.d/snapshot <<EOF
Package: *
Pin: origin snapshot.ubuntu.com
Pin-Priority: 1001
EOF
DEBIAN_FRONTEND=noninteractive apt-get upgrade -y --allow-downgrades
DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends --allow-downgrades \
    curl git gcc make libc6-dev pkg-config libasound2-dev libfontconfig1-dev
curl -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile minimal
git config --global --add safe.directory '*'
