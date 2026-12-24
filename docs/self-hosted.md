# Self-hosted Blaketime

Operator guide for running the web server or desktop app against your own Knots node. For build commands and the development gate list, see [README.md](../README.md).

## What you need

| Requirement | Notes |
| --- | --- |
| Knots JSON-RPC | Direct HTTP or HTTPS to the node — not Electrum, not `neopd`. |
| Authentication | Cookie file, or username plus a **password file** (never put the password in the URL or JSON). |
| Network profile | `main`, `testnet4`, or `regtest` (`activationHeight` required for regtest). |
| Transport | Prefer HTTPS with a trusted certificate, or HTTP on loopback, or a private tunnel. |

Blaketime calls only read-only RPC methods: `getblockchaininfo`, `getblockhash`, `getdeploymentinfo`, `getblockheader`, `getblock`, `getblockstats`, `getnetworkinfo`, `getmempoolinfo`, `estimatesmartfee`, and `getnetworkhashps`.

## Getting the product sources

`main` carries the MIT baseline and engineering rules. The runnable dashboard and native app live on the feature stack until that stack merges; choose the branch you intend to deploy (for example `feat/coordinated-releases` or a topic branch based on it) rather than assuming `main` is runnable.

```sh
git clone https://github.com/theSeattleUnfreeze/blaketime.git
cd blaketime
git fetch origin
git checkout <branch-you-intend-to-run>
```

Install Node per `.node-version` and the pinned Rust toolchain from `rust-toolchain.toml`.

## Node configuration file

Copy [blaketime.example.json](../blaketime.example.json) to a private path (for example `blaketime.local.json`, which is gitignored via `*.local.json`).

| Field | Purpose |
| --- | --- |
| `node.url` | RPC endpoint. No credentials in the URL. |
| `node.network` | Expected chain name; must match the node. |
| `node.auth` | Cookie or password-file reference. Relative paths resolve from the config file directory. |
| `node.allowInsecureRpc` | Opt-in for **non-loopback HTTP** on a network you trust. Does not disable TLS verification. |
| `node.allowInsecureTls` | Opt-in to skip TLS certificate verification for **HTTPS** (for example some LAN `.local` nodes where the OS verifier fails). Use only on networks you control. |
| `node.activationHeight` | Required only for `regtest`: the Blake2b activation height that matches the node profile. Omit on `main` and `testnet4`. |
| `server.bind` | Loopback address and port for the web server (default `127.0.0.1:3000`). Container images listen on `0.0.0.0:3000`; see Docker below. |
| `server.allowedHosts` | Host headers allowed through the HTTP boundary (for example `127.0.0.1:3000`, `localhost:3000`). Set explicitly when using a reverse proxy. |

Restart Blaketime after editing the file outside the desktop settings UI.

### Remote / LAN nodes

- Bind the node RPC to an address reachable from the machine running Blaketime, with read-only credentials where supported.
- mDNS hostnames such as `*.local` may publish IPv6 addresses that do not serve RPC; Blaketime pins the first IPv4 address when resolution provides one, while still using the hostname for TLS.
- Docker: the app's `localhost` is inside the container. Point `node.url` at the host gateway or a compose service name. Mount cookie or password files read-only; see [compose.yaml](../compose.yaml).

### Blake2b header fields

Recent Knots builds may return `difficulty_blake2b` on v2 block headers. Blaketime accepts that alias alongside `difficulty`.

## Web (self-hosted)

```sh
npm ci
npm run build:ui
npm run build:web
BLAKETIME_CONFIG=./blaketime.local.json npm start
```

Open http://127.0.0.1:3000 (default bind). `http://localhost:3000` works when that host is listed under `server.allowedHosts` (the default). Without `BLAKETIME_CONFIG`, the server stays unconfigured and does not contact any node.

Optional environment overrides (applied after the JSON file loads):

| Variable | Purpose |
| --- | --- |
| `BLAKETIME_BIND` | Override `server.bind` (for example `0.0.0.0:3000` in the container image). |
| `BLAKETIME_ALLOWED_HOSTS` | Comma-separated override for `server.allowedHosts`. |
| `BLAKETIME_ASSETS` | Path to the built UI directory (default `dist/ui`; `/app/ui` in the container). |

Container workflow: set host paths in `compose.yaml`, then `docker compose up --build`. The example Compose file publishes port `3000` on the host loopback only; configure `BLAKETIME_CONFIG_PATH` and `BLAKETIME_SECRETS_DIR` when your config or credentials are not at the default `./blaketime.local.json` and `./secrets` paths. Set `BLAKETIME_UID` / `BLAKETIME_GID` when the container user must match credential ownership. `/healthz` is process liveness only — not proof the node is reachable or synced.

## Desktop (self-hosted node, no web server)

Install a release build when signing is available, or build locally with `npm run desktop:build`. Choose the same JSON configuration file in Settings. The desktop app talks to Knots directly over RPC; it does not require Docker or the web binary.

## Connection behavior

The Rust collector polls on an interval with exponential backoff after errors (capped at 60 seconds). Manual refresh triggers an immediate poll when not rate-limited. If the dashboard snapshot ages beyond 30 seconds without a successful update, the API reports `stale`; the browser UI also marks data stale after 45 seconds without receiving a new snapshot. Transient RPC failures keep the last good chain read when available; hard configuration or network mismatches clear unsafe data.

## Security reminders

Keep RPC private. Do not expose the web UI beyond loopback without an authenticated reverse proxy. Review configuration files before loading them — they are trusted input. Blaketime never falls back to a public node or third-party block explorer.