# syntax=docker/dockerfile:1
#
# Raiz – containerised Tauri toolchain.
#
# Stages:
#   toolchain  Ubuntu + Rust + Node + Tauri system libraries
#   dev        toolchain + unprivileged user matching your host UID (used by compose)
#   build      compiles the release binary and Linux bundles (.deb / .rpm)
#   artifacts  only the bundles, for `docker build --output`
#
# See docs/DOCKER.md for usage.

ARG NODE_VERSION=22
ARG UBUNTU_VERSION=24.04

FROM node:${NODE_VERSION}-bookworm-slim AS node

FROM ubuntu:${UBUNTU_VERSION} AS toolchain

ARG RUST_TOOLCHAIN=stable
ENV DEBIAN_FRONTEND=noninteractive \
    RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH

# Tauri v2 Linux prerequisites + runtime libs needed to actually open a window
# (mesa, fonts, dbus) when running `tauri dev` with the host display.
RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential \
        ca-certificates \
        curl \
        file \
        git \
        pkg-config \
        patchelf \
        libssl-dev \
        libxdo-dev \
        libwebkit2gtk-4.1-dev \
        libayatana-appindicator3-dev \
        librsvg2-dev \
        libgl1-mesa-dri \
        dbus-x11 \
        fonts-dejavu-core \
        xdg-utils \
    && rm -rf /var/lib/apt/lists/*

# Node.js (copied from the official image so we don't need a third-party apt repo)
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx \
    && node --version && npm --version

# Rust (rustup from the official static host, arch-aware for x86_64 / aarch64)
RUN arch="$(uname -m)" \
    && curl -fsSL "https://static.rust-lang.org/rustup/dist/${arch}-unknown-linux-gnu/rustup-init" -o /tmp/rustup-init \
    && chmod +x /tmp/rustup-init \
    && /tmp/rustup-init -y --no-modify-path --profile minimal \
         --default-toolchain "${RUST_TOOLCHAIN}" --component clippy,rustfmt \
    && rm /tmp/rustup-init \
    && mkdir -p "$CARGO_HOME/registry" "$CARGO_HOME/git" \
    && chmod -R a+rwX "$CARGO_HOME" "$RUSTUP_HOME" \
    && rustc --version && cargo --version

WORKDIR /app

# ---------------------------------------------------------------------------
FROM toolchain AS dev

# Match your host user so files written to the bind-mounted repo stay yours.
ARG USER_UID=1000
ARG USER_GID=1000
RUN set -eux; \
    # ubuntu:24.04 ships a default "ubuntu" user on 1000:1000 – remove it
    if id ubuntu >/dev/null 2>&1; then userdel -r ubuntu; fi; \
    groupadd --gid "${USER_GID}" raiz 2>/dev/null || true; \
    useradd --uid "${USER_UID}" --gid "${USER_GID}" --create-home --shell /bin/bash raiz; \
    mkdir -p /app/node_modules /app/src-tauri/target /home/raiz/.raiz; \
    chown -R "${USER_UID}:${USER_GID}" /app /home/raiz

COPY --chmod=755 docker/entrypoint.sh /usr/local/bin/raiz-entrypoint

USER raiz
ENV CARGO_TARGET_DIR=/app/src-tauri/target
ENTRYPOINT ["raiz-entrypoint"]
CMD ["bash"]

# ---------------------------------------------------------------------------
FROM toolchain AS build

ARG TAURI_BUNDLES=deb,rpm

COPY package.json package-lock.json ./
RUN --mount=type=cache,target=/root/.npm \
    npm ci --ignore-scripts

COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/src-tauri/target \
    git config --global --add safe.directory /app \
    && npm run tauri build -- --bundles "${TAURI_BUNDLES}" \
    && mkdir -p /out \
    && find src-tauri/target/release/bundle -maxdepth 2 -type f \
         \( -name '*.deb' -o -name '*.rpm' -o -name '*.AppImage' \) -exec cp {} /out/ \; \
    && cp src-tauri/target/release/raiz /out/

# ---------------------------------------------------------------------------
FROM scratch AS artifacts
COPY --from=build /out/ /
