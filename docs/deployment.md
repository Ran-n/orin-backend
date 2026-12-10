<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/29 22:38:41.796381
+ Revised: 	2026/12/10 14:11:32.012592
-->

# Deploying the account service

The service runs as a systemd unit on a small Linux server, behind a tunnel, beside PostgreSQL 17. This guide holds
no host names or addresses: the deploying person knows their own.

## Releases

A `v<version>` tag runs `.github/workflows/release.yml`: the checks, then static binaries for `aarch64` and `x86_64`
(musl, so they don't depend on the server's C library), named `orin-backend-<version>-linux-<arch>-portable`, each
with a BLAKE3 `.b3`, in a draft release. The maintainer signs each binary with Orin's release key, from Orin's
checkout: `gpg --batch -q -d <key>.gpg | cargo run --bin orin-sign -- sign-other - <binary>...` writes each `.minisig`
(its trusted comment starts `orin-file-v1`, which Orin's own updater never accepts), checks it with
`minisign -Vm <binary> -p packaging/linux/release-key.pub`, then publishes the draft with the `.minisig` files and copies
the release to GitLab and Codeberg (Codeberg's notes point to the others while its space is full).
`packaging/linux/release-key.pub` is that key's public half.

A server has no window, so there is no installer and no in-app updater (a departure from the build matrix every Orin
app follows; ADR-006): `deploy.sh` does both jobs.

## First set-up on the server

As root, once:

```sh
apt-get install --yes minisign b3sum curl
useradd --system --home-dir /nonexistent --shell /usr/sbin/nologin orin_backend
install -d -o orin_backend -g orin_backend -m 0700 /var/backups/orin-backend
install -d -m 0750 -g orin_backend /etc/orin-backend
sudo -u postgres createuser orin_backend
sudo -u postgres createdb --owner orin_backend orin_backend
cat > /etc/orin-backend/env <<'EOF'
ORIN_BACKEND_DATABASE_URL=postgres:///orin_backend?host=/var/run/postgresql
ORIN_BACKEND_LISTEN=127.0.0.1:8090
EOF
chmod 0640 /etc/orin-backend/env && chgrp orin_backend /etc/orin-backend/env
```

The service and its backups connect over the local socket with peer authentication, as the `orin_backend` system user,
so no password is stored. Pick a free loopback port (`ss -ltnp`) if 8090 is taken, and put the same port in
`ORIN_DEPLOY_HEALTH` when deploying.

## Deploying a release

From your computer, with the binary, its `.b3` and `.minisig` side by side:

```sh
packaging/linux/deploy.sh --host <ssh host> --binary orin-backend-<version>-linux-aarch64-portable
```

On the server it checks the BLAKE3 sum and the signature, installs the binary as
`/opt/orin-backend/releases/<version>/orin-backend`, installs the units and `backup.sh`, points
`/opt/orin-backend/current` at the new release, restarts the service and waits up to 30 s for `/healthz`. If that
doesn't answer, it points `current` back at the previous release and restarts it. The previous release is kept; older
ones are deleted. Then enable the units the first time:

```sh
systemctl enable --now orin-backend orin-backend-backup.timer
```

## Limits

`MemoryHigh=64M` and `MemoryMax=96M`: a leak ends this service, never its neighbours. The unit also runs with
`ProtectSystem=strict`, `ProtectHome`, `PrivateTmp`, no capabilities and only IPv4 and Unix sockets.

## Backups

`orin-backend-backup.timer` runs `backup.sh` nightly: a `pg_dump -Fc` of the service's own database into
`/var/backups/orin-backend`, mode 0600, the newest 14 kept. A failed dump fails the unit, so `systemctl --failed`
shows it. To restore into a scratch database:

```sh
sudo -u postgres createdb orin_backend_restore
sudo -u postgres pg_restore --dbname orin_backend_restore /var/backups/orin-backend/orin-backend-<stamp>.dump
```

## Public name

Production is `https://api.orin.breren.com`; development is a local server (`cargo run`, `127.0.0.1:8090`).

The tunnel publishes the service under a one-level name (`orin-api.breren.com`), which Cloudflare's free certificate
covers. A two-level name such as `api.orin.breren.com` isn't covered by that certificate, so it is a Workers custom
domain: Cloudflare issues a certificate for it at no charge, and the Worker in `packaging/cloudflare/worker.js`
(`orin-api-forward`) forwards every request to the tunnel's name unchanged. The client's address still reaches the
service in `CF-Connecting-IP`, so the rate limits stay per client.

To publish it: add an ingress rule for the tunnel name, above the tunnel's catch-all, pointing at
`http://127.0.0.1:<port>`; validate and restart the tunnel; check that the other services still answer. Deploy the
Worker and attach the custom domain. At the edge, rate-limit `/v1/sessions` and `/v1/accounts*` and turn off caching
for `/v1/*`, on both names.

## Checking a server

Run these after setting up a server, and again after changing its database, tunnel or edge rules:

- **Rollback:** deploy a signed release whose binary prints a version (`orin-backend <version>-rollback-check` for
  `--version`) and exits otherwise. `deploy.sh` exits 1, says that release didn't answer and names the one it went
  back to, and `/healthz` keeps answering. Then delete `releases/<version>-rollback-check` on the server.
- **Database down:** stop PostgreSQL (`systemctl stop postgresql@17-main` on Debian 13). `/healthz` answers 503 locally
  and through the public name. Start it again: `/healthz` answers 200 within a few seconds, and the service doesn't restart.
- **Reboot:** after `systemctl reboot`, `orin-backend`, its backup timer, PostgreSQL and the tunnel are all active, and
  `systemctl --failed` lists nothing.
- **Edge rules:** 15 quick `POST /v1/sessions` calls through the public name get 429 once past the limit (10 in 10 s per
  client), and a request 10 s later is answered again. A `/v1/` answer carries `CF-Cache-Status: DYNAMIC` (not cached).

The first server passed all four on 2026-12-10 (back from a reboot in 88 s).

The production server is a choice per deployment: `deploy.sh --host` takes any server set up as above.
