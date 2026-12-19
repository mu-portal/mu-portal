# TinyMUX built from upstream source, telnet on port 4201.
FROM debian:trixie-slim@sha256:353279db7fe205451ab3aaf24621c31ce51c344b72fc8a1e9e8003dc03833747 AS build

# A commit of the master branch. The tags up to Build-2.14.0.11 cannot read UTF-8 input on a
# host where char is unsigned, such as an arm64 image. The fix is upstream commit 5d1c811d. When
# a Build tag holds that commit, go back to the tag and a renovate comment. Until then, the custom
# manager for TinyMUX in renovate.json reads this SHA and follows master.
ARG TINYMUX_VERSION=e6db10bb8c920137f1d7287db3d49bd6d7409ae9

# Toolchain plus the libraries configure requires: OpenSSL and PCRE2.
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      ca-certificates curl build-essential pkg-config libssl-dev libpcre2-dev \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /src
RUN curl -fsSL "https://github.com/brazilofmux/tinymux/archive/${TINYMUX_VERSION}.tar.gz" \
      | tar -xz --strip-components=1

# The repository ships the generated autotools files. An unpacked archive gives every file the
# time of the commit, so nothing orders a generated file after its sources. So each file gets an
# old fixed time, and the generated files one second later. Both times are in the past, so the
# files that configure writes are newer than all of them, however fast configure runs.
#
# Default configure options. `make install` puts netmux in game/bin and symlinks
# libmux.so and engine.so there from the build tree.
WORKDIR /src/mux
RUN find /src -exec touch -h -d @1000000000 {} + \
 && find . \( -name aclocal.m4 -o -name configure -o -name Makefile.in -o -name autoconf.h.in \) -exec touch -d @1000000001 {} + \
 && ./configure \
 && make -j"$(nproc)" \
 && make install

# Copy the game directory with the symlinks resolved, so it runs without the build tree.
# The port edit fails the build if netmux.conf has no `port 2860` line.
RUN cp -rL game /game \
 && grep -q '^port 2860$' /game/netmux.conf \
 && sed -i 's/^port 2860$/port 4201/' /game/netmux.conf

FROM debian:trixie-slim@sha256:353279db7fe205451ab3aaf24621c31ce51c344b72fc8a1e9e8003dc03833747

RUN apt-get update \
 && apt-get install -y --no-install-recommends libssl3t64 libpcre2-8-0 \
 && rm -rf /var/lib/apt/lists/*

RUN useradd --create-home --home-dir /mux mux
COPY --from=build --chown=mux:mux /game /mux/game
COPY --chmod=755 start.sh /usr/local/bin/start-tinymux

USER mux
WORKDIR /mux/game
EXPOSE 4201
ENTRYPOINT ["/usr/local/bin/start-tinymux"]
