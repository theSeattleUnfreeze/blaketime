# Living engineering record

## Scope and design source

The approved product is an original circular Knots chain dashboard for web and standalone Tauri desktop, following https://timechaincalendar.com/en and the supplied screenshot as the visual reference. Shared React UI and shared Rust node logic prevent divergent releases. macOS arm64/x64 and Windows x64 are desktop targets; web ships as a self-hosted container. Original code is MIT.

## Decisions and assumptions

| Decision | Rationale / review point |
| --- | --- |
| Direct Knots RPC, not neopd | Inspected neop commit 03f6ceddf55063d32c2324829f74f1cce9072f3f lacks dashboard block/mempool/mining methods. No neop edits. |
| Knots compatibility baseline | v29.4.1.knots20260508, commit 8c85b1585dac23f964e2dd32045624de7f02aa58; verify runtime capabilities, not just version text. |
| Main/testnet4 activation | 961640 / 150308, with 600-second target and 210000-block halvings; regtest is configurable, halving interval 150. |
| No fiat, pool attribution, global node count, or supply claim | A private node alone does not authoritatively supply the reference's external metrics. |
| Recent-block ring | Up to 145 headers (144 block intervals), not a claim about a complete 24-hour period. |
| Rust core + Axum + Tauri | One collector/metrics implementation without bundling a Node sidecar. |
| Config-file-first desktop | Native file selection; secret files are read only by the backend. |
| One release version | Shared UI build, native app builds, and web images must identify the same source commit. User installations upgrade independently. |
| Original assets | System fonts, original SVG geometry/icons. No downloaded reference artwork or tracking code. |

## Execution and acceptance evidence

- Repository started without product files. Existing local tool configuration is preserved and ignored.
- Available: Node 24.13.0, Rust/Cargo 1.94.1, macOS Command Line Tools.
- Docker daemon is stopped; no container build/start has been attempted.
- GitHub currently lacks authentication for the intended pseudonymous publishing account. Public repository creation, pushes, and stacked PRs are blocked pending maintainer authentication.
- Apple/Windows signing and production updater identity/key/source are not configured. Public signed releases remain blocked.
- No real Knots node has been contacted; live-node acceptance is pending.
- Foundation: `cargo test --workspace` passed 9 tests; `cargo clippy --workspace --all-targets -- -D warnings` passed. Coverage currently includes config rejection/relative paths, monetary conversions, epoch boundaries, PoW sample boundaries, rollback/pre-activation RPC snapshots, request-ID/network mismatch, and HTTP host/origin/method boundaries.
- `npm audit` against the HTTPS public registry reported zero vulnerabilities after installation. jsdom 30 required a newer Node minor; selected compatible jsdom 27.4.0 instead. Direct dependency release dates were checked before installation. Transitive dependencies remain lockfile-pinned and need ongoing audit.
- Shared dashboard: original responsive SVG rings, live block/date display, node metrics, accessible native HTML settings dialog, preferences, safe errors, and HTTP/Tauri transport adapters are implemented. Mock data is confined to test fixtures.
- UI verification: TypeScript, ESLint, 5 Vitest tests, Vite production build, and Rust release web build passed. Chromium and WebKit E2E each passed all 4 scenarios (8 total) against the real Rust host and a fake RPC server. Final per-slice reruns are recorded through commits.
- Browser tooling correction: Playwright 1.62.1 failed before app navigation because its PushAPIEnabled protocol setting is unsupported by macOS 14's frozen WebKit. Verified that 1.60.0 lacks that unsupported setting, pinned it, and reran both engines successfully. This is frozen WebKit coverage, not a claim about latest Safari.
- Visual captures were reviewed at desktop and 390px mobile width. The clock uses container-relative typography; desktop height is bounded while mobile panels stack. Screenshots are generated test artifacts, not committed reference artwork.
- Corrected the hashrate caption to show its own RPC sample count (up to 120), distinct from the average-interval sample (up to 144). Target interval now comes from the Rust profile rather than separate UI constants.
- Advisories published after that run (vite, vitest, eslint, typescript-eslint and the transitive zod, ws, semver, source-map-js, brace-expansion, cross-spawn, minimatch) failed the CI `npm audit` step. Direct dependencies were bumped to patched releases (vite 8.4.2, vitest 4.1.12, eslint 10.16.0, typescript-eslint 8.75.0) and the lockfile was refreshed with `--before=2026-12-09`. Every changed package was checked to be at least seven days old on 2026-12-16. `npm audit` then reported zero vulnerabilities.
- `cargo audit` reported 17 vulnerabilities in quinn-proto, quinn-udp, rustls, rustls-webpki, serde_json, url, and webpki-root-certs. Cargo.lock now pins the patched releases quinn-proto 0.11.19, quinn-udp 0.5.16, rustls 0.23.46, rustls-webpki 0.103.17, serde_json 1.0.157, url 2.5.9, and webpki-root-certs 1.0.10, each published at least seven days before 2026-12-16 per the crates.io index. `cargo audit` reports no vulnerabilities. Six allowed warnings remain (unsound rustix and tokio; yanked pin-project-lite, serde, serde_core, serde_derive) and are tracked for a follow-up.
- A planned gate is not a passing result.

## Planned stack

1. Bootstrap (license, project rules, engineering record).
2. Shared core, generated contracts, web HTTP boundary.
3. Shared circular dashboard and browser verification.
4. Native Tauri configuration, lifecycle, updates, and packaging.
5. Version/build/release automation and final validation.
