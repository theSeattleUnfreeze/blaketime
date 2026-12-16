# Pre-commit gate

Run from the repository root before every commit and push. Every step must pass on the current `HEAD`.

## Rules

- A step is skipped only when the script, crate, tool, or inputs it needs do not exist on the branch yet (for example `desktop:build` before `apps/desktop` lands, or `lint`, `test`, `build:ui`, and `test:e2e` while the UI and test files are still scaffolding). State each skipped step in the PR. A skipped step is not a pass.
- Never read live environment, credential, or local config files. Never log config or RPC bodies.
- E2E and native harnesses use a temporary loopback fake node. They never contact a real node or a public RPC.
- Code contains no new explanatory comments. UI English lives in the shared message catalog.
- Use regular pushes only. Merge the parent branch into a child; never rebase or force-push.
- Reviewer fixes that change runtime behavior include tests that execute every branch the fix introduces.
- Do not commit local config, secrets, run logs, or review write-ups.

## Gates

### 1. Release metadata

```bash
npm run release:check
```

### 2. Contracts, types, and lint

```bash
npm run types:check
npm run typecheck
npm run lint
```

### 3. Rust format, lint, and tests

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

### 4. JavaScript tests

```bash
npm test
```

### 5. Dependency audit

```bash
npm audit --registry=https://registry.npmjs.org
cargo audit
```

### 6. Builds

```bash
npm run build:ui
npm run build:web
```

### 7. Browser E2E

```bash
npm run test:e2e
```

### 8. Native desktop

```bash
npm run desktop:build:e2e
npm run test:desktop
npm run desktop:build
```

### 9. Production verification

```bash
node scripts/verify-production.mjs
```
