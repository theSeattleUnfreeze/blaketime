# Blaketime engineering rules

- Product: original Knots chain clock inspired by https://timechaincalendar.com/en. MIT; never copy the reference's code/assets or neop's unlicensed implementation.
- Reuse first: search before adding code. Shared Rust node/metrics logic belongs in packages/core; shared React UI belongs in packages/ui. Web HTTP and Tauri IPC are adapters, not independent implementations.
- No wallet operations, public RPC fallback, analytics, PoW implementation, or modifications to a user's node.
- Secrets stay in the native/server backend. Never read live environment/credential files with agent tools, log config/RPC bodies, expose secret paths in public DTOs, or commit local config.
- Publishing identity: theSeattleUnfreeze only. Verify GitHub identity before writes; never change Git configuration. Local commits must use the confirmed pseudonymous identity. No personal identities/paths in public artifacts.
- Work on topic branches; stacked PRs target their immediate parent. Preserve unrelated local changes. Do not rewrite history or force-push without explicit approval.
- Keep ENGINEERING.md current with assumptions, deviations, evidence, and blocked acceptance gates. No invented test results.
- Node 24 and pinned Rust are build tools; no Node runtime ships in production. Use lockfiles and maintained dependency versions at least seven days old.
- Local web gates: `npm run types:check`, `npm run typecheck`, `npm run lint`, `npm test`, `cargo test --workspace --locked`, `npm run build:ui`, `npm run build:web`, `npm run test:e2e`. E2E uses a temporary loopback fake node, never a public RPC.
- Playwright is pinned to 1.60.0: 1.62.1 cannot initialize this machine's frozen macOS 14 WebKit (`PushAPIEnabled` protocol mismatch). Do not patch browser internals or treat this frozen build as current Safari coverage.
- Code contains no new explanatory comments unless requested. UI English lives in the shared message catalog; preserve approved wording.
- Production never includes test WebDriver hooks, remote Tauri capabilities, arbitrary file/RPC commands, or unsigned update bypasses.
- Native gates: `npm run desktop:build:e2e && npm run test:desktop`, `npm run desktop:build`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `cargo audit`. The native harness uses Node's test runner and Tauri's optional embedded W3C driver, not the vulnerable WebdriverIO JS dependency tree.
- macOS packaging uses Tauri's documented `CI=true` mode to skip Finder-only DMG layout automation. It does not skip signing or notarization. Production is not an E2E build.
- After external formatting, verify edits reached disk with filesystem search/Git diff. IDE buffers can retain unsaved changes; never claim a build tested editor-only code.
- Signing credentials, bundle identity, GitHub publication, and real-node verification are independent release gates. Do not publish unsigned development artifacts as trusted releases.

## Agentic review focus

- Boundaries: shared Rust logic lives in packages/core and shared React UI in packages/ui. Web HTTP and Tauri IPC stay thin adapters with no duplicated node or metrics logic.
- Read-only product: flag any wallet operation, public RPC fallback, analytics, PoW implementation, or write to a user's node.
- Secrets: no credential values, config contents, RPC bodies, or secret paths in logs, errors, DTOs, UI, fixtures, or commits. Secrets stay in the native or server backend.
- Production surface: no test WebDriver hooks, remote Tauri capabilities, arbitrary file or RPC commands, or unsigned update bypasses. Production is never an E2E build.
- Supply chain: lockfiles pinned, dependencies at least seven days old, `npm audit` and `cargo audit` clean, workflow actions pinned to commit SHAs.
- Release integrity: the shared UI artifact stays stamped with version, commit, and digest. Release builds consume it with `BLAKETIME_PREBUILT_UI=1` and never rebuild a different UI.
- Tests: Node-only tooling tests run in Vitest's Node project and React tests in jsdom. E2E uses a temporary loopback fake node. New runtime behavior has tests for every branch it adds.
- Evidence honesty: ENGINEERING.md records assumptions, deviations, evidence, and blocked gates. Flag any claimed result that was not actually run.
- Style: no new explanatory comments, UI English only in the shared message catalog with approved wording preserved, no personal identities or paths in public artifacts.
- Git: stacked PRs target their immediate parent, merges not rebases, no force pushes.
