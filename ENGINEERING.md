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
- Native implementation: Tauri consumes the same UI and Rust collector, with explicit main-window IPC permissions, denied remote/new-window navigation, native config selection, atomic per-user settings, single-instance focus, and prompted updater state. The updater plugin is registered only when its compile-time source is configured; otherwise development builds start normally with updates disabled.
- Native verification: `cargo check -p blaketime-desktop`, 12 workspace Rust tests, 7 UI unit tests, and the native macOS E2E scenario passed. The native test exercises actual WKWebView/Rust IPC, permission denial, persisted preferences, disabled-update copy, and real collector tip changes against the fake RPC server. Native screenshots were reviewed.
- Native test tooling deviation: WebdriverIO's JavaScript dependency graph introduced 16 npm audit findings (including archive extraction issues). Removed that graph; Node's built-in test runner drives the official Rust embedded WebDriver over standard W3C endpoints. The driver is an optional E2E-only Cargo feature and capability; production does not include it. npm audit returned to zero findings.
- Tauri validates even inactive capability files during build. Test-driver capabilities therefore live only inline in the E2E config, outside the production capability scan. This preserves the production deny-by-default boundary rather than granting test permissions to production.
- An IDE buffer/filesystem conflict after external formatting initially hid Rust fixes from Cargo. The maintainer saved the affected Blaketime files; filesystem search and compilation then agreed. Verify disk state when using formatters followed by editor edits.
- The macOS application and arm64 DMG were built locally. Finder's cosmetic DMG AppleScript failed in this environment; the build helper uses Tauri's documented `CI=true` headless packaging behavior to skip only Finder layout, not signing/security checks. Public signing/notarization remains unconfigured.
- `cargo audit` returned no blocking advisories and seven unsuppressed warnings: proc-macro-error and UNIC crates are unmaintained; glib has an unsoundness warning. Target-filtered Cargo trees show glib absent from macOS/Windows desktop and the Linux web server. Track upstream maintenance; no audit-ignore policy was added.
- Configuration files are trusted operator inputs: they authorize the endpoint and credential-file references they contain. Do not import third-party configurations without reviewing them; use dedicated read-only RPC credentials where supported.
- Advisories published after that run (vite, vitest, eslint, typescript-eslint and the transitive zod, ws, semver, source-map-js, brace-expansion, cross-spawn, minimatch) failed the CI `npm audit` step. Direct dependencies were bumped to patched releases (vite 8.4.2, vitest 4.1.12, eslint 10.16.0, typescript-eslint 8.75.0) and the lockfile was refreshed with `--before=2026-12-09`. Every changed package was checked to be at least seven days old on 2026-12-16. `npm audit` then reported zero vulnerabilities.
- `cargo audit` reported 17 vulnerabilities in quinn-proto, quinn-udp, rustls, rustls-webpki, serde_json, url, and webpki-root-certs. Cargo.lock now pins the patched releases quinn-proto 0.11.19, quinn-udp 0.5.16, rustls 0.23.46, rustls-webpki 0.103.17, serde_json 1.0.157, url 2.5.9, and webpki-root-certs 1.0.10, each published at least seven days before 2026-12-16 per the crates.io index. `cargo audit` reports no vulnerabilities. Six allowed warnings remain (unsound rustix and tokio; yanked pin-project-lite, serde, serde_core, serde_derive) and are tracked for a follow-up.
- On the desktop slice `cargo audit` additionally reported `zip` 4.6.1 (six advisories, pulled by `tauri-plugin-updater` for Windows update extraction) and `cookie` 0.18.2. The fix required the Tauri 2.12 line: `tauri` 2.12.7, `tauri-build` 2.7.6, `tauri-plugin-updater` 2.14.1 (zip 9), `@tauri-apps/cli` 2.12.6, and `cookie` 0.18.3. All new or changed crates were checked against the crates.io publication dates; four resolver picks published within seven days of 2026-12-16 (brotli, ctor, link-section, minisign-verify) were pinned back to older releases. `cargo audit` reports no vulnerabilities; 13 allowed warnings (unmaintained, unsound, or yanked transitive crates) remain and are tracked for a follow-up. Windows and Intel Mac updater behavior on the Tauri 2.12 line is unverified.
- Still unverified: Windows and Intel Mac execution/installation, real signed N-to-N+1 installation, production signing, and live Knots RPC. The local native E2E does not automate the OS file-picker selection itself; config loading and persistence have separate Rust tests.
- A planned gate is not a passing result.

## Planned stack

1. Bootstrap (license, project rules, engineering record).
2. Shared core, generated contracts, web HTTP boundary.
3. Shared circular dashboard and browser verification.
4. Native Tauri configuration, lifecycle, updates, and packaging.
5. Version/build/release automation and final validation.
