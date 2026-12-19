# Developing Raiz with Docker

The Docker setup gives everyone the same Linux toolchain: Ubuntu 24.04, Rust stable
(with clippy and rustfmt), Node 22, and the WebKitGTK and Tauri system libraries.
You don't need Rust, Node or the `-devel` packages on your machine.

| File                   | Purpose                                                         |
| :--------------------- | :-------------------------------------------------------------- |
| `Dockerfile`           | Multi-stage image: `toolchain` → `dev` / `build` → `artifacts`  |
| `compose.yaml`         | `check`, `shell` and `dev` services for everyday work           |
| `docker/entrypoint.sh` | Runs `npm ci` in the container when `package-lock.json` changes |
| `.dockerignore`        | Keeps `node_modules`, `target` and vault files out of builds    |

> **Your real vault is never mounted.** The containers store vault data in the
> `raiz-dev-data` volume, which is separate from your host `~/.raiz`.

---

## 1. Install Docker on Fedora

These steps use Docker's official repository. They are written for Fedora 41 and
later, which use `dnf5`.

```bash
sudo dnf -y install dnf-plugins-core
sudo dnf config-manager addrepo --from-repofile=https://download.docker.com/linux/fedora/docker-ce.repo
sudo dnf install -y docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
sudo systemctl enable --now docker
sudo usermod -aG docker "$USER"   # then log out and back in
```

Docker's repository can be slow to add packages for a new Fedora release. If it
doesn't have any for your release yet, install Fedora's own packages:
`sudo dnf install -y moby-engine docker-compose docker-buildx`.

Check that it works:

```bash
docker run --rm hello-world
docker compose version
```

## 2. Optional: match your user ID

The `dev` image creates a user with your UID and GID, so the files the container
writes into the repo, such as `src-tauri/gen/`, belong to you. The default is 1000,
the first user on a Fedora install. If `id -u` prints something else, run this
once:

```bash
printf 'UID=%s\nGID=%s\n' "$(id -u)" "$(id -g)" > .env
```

## 3. Everyday commands

Build the dev image. The first build takes a few minutes.

```bash
docker compose build
```

Run the same checks as CI: typecheck, eslint, rustfmt, clippy and cargo test.

```bash
docker compose run --rm check
```

Open a shell with the full toolchain, where `npm`, `cargo` and `npx tauri` work.

```bash
docker compose run --rm shell
```

Run the app with hot reload. The window opens on your desktop:

```bash
docker compose up dev
```

On the first run, `node_modules` is installed into a Docker volume and Rust
compiles from scratch, so startup is slow. Later runs reuse the `cargo-target`
and `cargo-registry` volumes.

### GUI notes (Wayland / SELinux)

- The `dev` service uses your Wayland socket. GNOME and KDE on Fedora use
  Wayland by default. If Wayland doesn't work, it falls back to X11 through
  XWayland. In that case you may need to allow local connections first:
  `xhost +SI:localuser:$USER`.
- The `dev` service runs with `security_opt: label=disable`. Without it, SELinux
  blocks access to the display sockets. The `check` and `shell` services keep
  SELinux on and mount the repo with `:z`.
- `WEBKIT_DISABLE_DMABUF_RENDERER=1` is set because WebKitGTK's DMA-BUF renderer
  often fails inside containers and shows a blank window.
- Your runtime folder (`$XDG_RUNTIME_DIR`, usually `/run/user/1000`) is
  mounted at the same path inside the container. This lets the app reach your
  desktop's accessibility service, so screen readers such as Orca can read it.
  It also means the app inside the container can reach your desktop session
  bus, just as it would when run natively.
- These warnings are harmless and can be ignored:
  `amdgpu: os_same_file_description …` (Docker's security profile blocks a
  system call the graphics driver uses), `Failed to load module
"colorreload-gtk-module"` and similar (KDE add-ons that aren't installed in
  the container), and Compose's `Watch → watch is not yet configured` hint.
- Global shortcuts and the tray icon depend on the host session's D-Bus and
  might not work inside the container. Test those features with a native
  build or the installed package.

## 4. Building release packages

The `build` stage compiles the release binary. The `artifacts` stage exports only
the finished files to your machine:

```bash
docker build --target artifacts --output type=local,dest=dist-docker .
```

The `dist-docker/` folder then contains `raiz` (the binary),
`Raiz-<version>-1.x86_64.rpm` and `Raiz_<version>_amd64.deb`. To install the
package on Fedora:

```bash
sudo dnf install ./dist-docker/Raiz-*.rpm
```

To pick other bundle types, pass a build argument, for example
`--build-arg TAURI_BUNDLES=deb,rpm,appimage`. AppImage bundling downloads extra
tools from GitHub during the build.

## 5. Housekeeping

```bash
docker compose down             # stop the dev container
docker compose down -v          # also delete volumes (node_modules, cargo cache, dev vault)
docker builder prune            # free the BuildKit cache
```

Docker creates an empty, root-owned `node_modules/` or `src-tauri/target/` in the
repo as a mount point for its volumes. If you later want a native `npm install`
on the host, remove them with `sudo rm -rf node_modules src-tauri/target`.

## Podman

Fedora ships Podman by default. `podman compose` and `podman build` read the same
files. With rootless Podman, add `userns_mode: keep-id` to the services so file
ownership in the repo stays correct. This guide covers Docker only.
