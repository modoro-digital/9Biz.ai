# AGENTS.md — Engineering principles & agent guide

> Applies to **every agent** (Codex, Claude, OpenCode, OpenClaw, Orca workers…) and every human contributor working in this repo. Read this file before changing code. When documents conflict: `docs/sad/` and `docs/sad/contracts/` are authoritative for what exists today; `docs/architecture/` and `docs/rd/` describe target architecture and proposals, not shipped code.

## 1. Read before you act

1. `README.md` — product overview, folder structure, license.
2. `docs/architecture/9biz-source-tree.vi.md` — current tree and file placement conventions.
3. `docs/architecture/9biz-source-architecture.vi.md` — current behavior (M01–M07, API/WSS, tests, known limits).
4. `docs/sad/README.md`, `docs/sad/contracts/README.md`, `docs/sad/contracts/openapi.json` — locked contracts.
5. `docs/architecture/9BIZ-Architecture-Full.vi.md` / `docs/rd/9BIZ-RD.vi.md` — target architecture + RD; distinguish **existing** from **proposed/R-01…R-08**.
6. The relevant code and tests before editing; read `scripts/check-structure.mjs` before adding files/folders.

## 2. Project status — never describe designs as shipped

- The project is in **early development: Sprint 0 + day-7 demo slice**. What exists: 4 core Rust crates, `apps/server`, `apps/web`, `apps/desktop` (browser shell), `apps/tunnel` (config validation only), migrations `0001`, agent/plugin manifests, 12 REST operations + WSS, test skeleton.
- **Not implemented yet** (roadmap): embedded web assets, one-command installer/signing/service, `/setup` web wizard, durable queue/worker (`inbound_message`/`work_job`/`outbound_action`), Zalo `zca-js` sidecar, `SecretStore`, migrator/0002, PostgreSQL, CI.
- In reports, say exactly what you changed, what you ran, and the exit codes; never say "done" if untested or still a design.

## 3. Architecture & dependency rules (mandatory)

- Modular monolith in Rust: `crates/domain` → `ports` → `usecases` → `adapters` → `apps/server`. **Reverse/cyclic dependencies are forbidden.**
  - `domain`: pure M01–M07 business rules. **No** SQL, HTTP, filesystem, network or I/O. Only `serde`/`thiserror` and pure logic.
  - `ports`: boundary traits (`Store`, `Channel`, `Model`, `EventSink`, `SecretStore`…), depends only on `domain`.
  - `usecases`: orchestrate flows, authorization, transactions; depends only on `domain` + `ports`.
  - `adapters`: SQLite, security (Argon2id/CSRF/cookie), channels, models, plugins, MCP — the only layer that knows infrastructure details.
  - `apps/server`: wires router/state/worker; the only place that knows every layer.
- `unsafe_code = "forbid"` across the workspace. Do not add `unsafe`, dynamic loaders, or native in-process plugins for third parties.
- Rust edition 2024, MSRV 1.90 (`Cargo.toml`); keep `Cargo.lock` / `package-lock.json` in sync when dependencies change.
- Before adding a folder/file: update `scripts/check-structure.mjs` if it is part of the structure convention.

## 4. SAD invariants — never break

- **Server decides permissions.** Never trust `workspace`, `role`, `agent`, `isLocal` from a payload or query. Derive the workspace from the registered host (do not read `X-Forwarded-Host`). Effective permission = installed plugin ∩ declared capability ∩ workspace grant ∩ allowed agent/connection ∩ grant expiry. Re-check permission at claim and immediately before sending.
- **One database per workspace.** `control.sqlite` is machine-level; `workspaces/<id>/main.sqlite` is per tenant. Never share one SQLite file across tenants; never assume a transaction spans two databases.
- **Business write + audit + `change_log` + outbox/queue in one transaction.** Use `BEGIN IMMEDIATE`, keep write transactions short (< ~50ms), enable `busy_timeout`.
- **Never hold a DB transaction during external calls** (model/LLM/HTTP/Zalo/MCP). Every outbound send goes through a committed `sending` state first.
- **Idempotency + reconciliation.** Deduplicate with stable keys; retries reuse the same `action_id`; results are only `Accepted` / `Failed` / `Unknown`. **An unclear error/timeout is `Unknown`, not `Failed`;** `Unknown` blocks the lane/conversation until reconciled — never retry blindly.
- **Secrets are `secret_ref` only.** Never store or log tokens, cookies, API keys, passwords or PII. Real secrets live in SecretStore (DPAPI/Keychain/file ACL/Vault). Do not echo secrets in errors/audit.
- **Keep the existing 12 `/v1` routes + `/v1/events` WSS.** Every mutation must check Origin + CSRF + rate limit. Never add an anonymous owner-creation endpoint. Add security headers to static web responses as well.
- **Never log customer content/PII** in metrics, alerts or operational logs.
- **Keep the demo safe:** bind loopback by default; never expose `0.0.0.0` with the default demo password; do not let `--bind` turn the demo into a LAN service.

## 5. Contracts, migrations & documentation

- `docs/sad/contracts/control.sql` and `workspace.sql` are **byte-for-byte identical** to `migrations/control/0001_initial.sql` and `migrations/workspace/0001_initial.sql`. **Never edit the 0001 files.**
- New schema = new sequentially numbered migration + migrator + upgrade test. The app currently pins `user_version = 1`, so build the migrator before adding `0002`.
- `docs/sad/contracts/openapi.json` is the source of truth for the existing API; change route/DTO/error code ⇒ update OpenAPI/contracts + tests. Error codes live in `Fault`/`error.rs` and must stay stable.
- **Unresolved decisions — do not silently implement:**
  - HTTP `/setup`: SAD §16/contracts require IPC + SID; the RD/Full docs propose a web wizard. PO must decide and SAD/contracts must be updated before R-03.
  - Zalo: the RD/Full docs choose **personal Zalo via `zca-js` + QR (unofficial, sidecar, no webhook/OA token)**; SAD still says Zalo OA. Do not write Zalo OA code; PO must decide and SAD must be updated (R-08) before R-05.
  - Queue/Zalo designs in `docs/architecture` are proposals; implementation must first fix audit gaps (e.g. `lane_key` includes `connection_id`, `Unknown` actually blocks the lane, digest-conflict quarantine state).
- Update docs when behavior/architecture changes: `README.md`, `AGENTS.md`, `docs/architecture/*`, `docs/sad/*`, contracts, `QA-EVIDENCE`/`SPRINT-0` when relevant. Do not rewrite decision history; record date + reason.

## 6. Language policy (documents in Git)

- **Repo-level project documents must be written in English** — `README.md`, `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, root guides, PR/issue templates, code comments, commit messages, error strings and API docs.
- **Documents under `docs/` may be split into language subfolders** (`docs/en/…`, `docs/vi/…`) or use an explicit language suffix (existing `*.vi.md`, `*.en.md`). New docs default to English under `docs/en/` unless the task asks for Vietnamese; Vietnamese-only documentation goes under `docs/vi/` (keep existing files/links working until migrated).
- **All source code, comments, logs, error strings, fixtures and UI source strings in Git must be English.** Localization belongs only in dedicated locale catalogs under `apps/web/src/i18n/messages/` (currently `en.ts` and `vi.ts`), never hardcoded in components or server code.

### 6.1 UI internationalization (i18n) — mandatory rules

- Shared module: `apps/web/src/i18n/` (also imported by `apps/desktop/ui`). Do not create a second, divergent i18n layer.
  - `messages/en.ts`: source-of-truth catalog; `MessageKey = keyof typeof en`.
  - `messages/vi.ts`: `Record<MessageKey, string>`; both catalogs must be updated in the same change (typecheck enforces parity).
  - `core.ts`: pure functions (`translate`, `resolveLocale`, `formatDateValue`, `errorKey`, `ROLE_KEYS`) with no React import, safe to test in Node.
  - `index.tsx`: `I18nProvider` + `useI18n()` returning `{ locale, setLocale, t, formatDate }`; sets `<html lang>` and stores the choice in `localStorage["9biz.locale"]`. Detection order: stored value → browser language (`vi*` → `vi`) → English default.
  - `LanguageSwitch.tsx`: the only language switcher component; include it on user-facing screens.
- **Never hardcode UI copy** in TSX/TS: use `const { t, formatDate } = useI18n()` and `t('key', { var })`. Use `formatDate(value)` for dates instead of `toLocaleString('en-US')` / `'vi-VN'` in components.
- **API errors:** server returns stable error codes; map via `friendlyError(error, t)` (which calls `errorKey(code)`) to `error.<CODE>` keys, falling back to `error.unknown`. Never render raw backend messages or arbitrary payload text.
- **Role labels / shared labels:** use `ROLE_KEYS[role]` with `t(...)`; do not keep a separate hardcoded label map.
- **Adding a locale:** extend `Locale` / `SUPPORTED_LOCALES` / `CATALOGS` in `core.ts`, add `messages/<code>.ts` typed `Record<MessageKey, string>`, add a `LanguageSwitch` option, and update `tests/web/i18n.test.ts`.
- **Tests:** `tests/web/i18n.test.ts` must keep passing under `npm run test:ci` (catalog parity, interpolation, locale resolution, error-code fallback, date formatting).

## 7. Code conventions

- **Rust:** explicit types, `Result` + stable `Fault`/error codes; avoid `unwrap()/expect()` on runtime paths (tests or proven invariants only); never `panic!` for user errors. Comments explain **why**, not what. Keep `rustfmt`/`clippy` clean.
- **SQL:** only in `adapters`/`migrations`; parameterized queries only; never concatenate SQL from input; keep table/column names exact; never leak SQL into `domain`/`usecases`.
- **Web/TS:** React + Vite, TypeScript strict; run `npm run typecheck`; never trust client-provided secrets/roles; keep `client.ts` as the single caller for `/v1` + WSS; avoid heavy UI libraries unless needed.
- **Manifests:** `agents/*.json`, `plugins/*.json` must match `AgentSpec`/`PluginSpec` exactly (`deny_unknown_fields`); no URLs, arbitrary paths, secrets or extra fields.
- **New dependencies:** state name + license in the PR; **no GPL/AGPL in the core** (see `CONTRIBUTING.md`); avoid a dependency when a few lines suffice.
- **Errors/logs/audit:** no tokens/cookies/PII; client errors must be terse and must not leak workspace/resource existence; audit records must be filtered.
- **WSS:** re-check session/permission; when a member is locked or loses access, close/stop events; keep cursor/sync correct; never leak another workspace's data.
- **Rate limit:** key by IP + account/session; avoid a shared bucket that lets one client block a whole workspace; do not run unbounded concurrent Argon2 inside async handlers.
- **Never use `output/` as source** — generated deliverables are ignored in Git; canonical sources live under `docs/`.

## 8. Testing & evidence

- Every behavior change needs new/updated tests; security tests should cover negative cases (missing/wrong Origin, missing CSRF, wrong role, other workspace, expiry, revoke, duplicates).
- Python scripts in `docs/sad/contracts` are **design models**, not a substitute for Rust tests; passing them does not prove the Rust service is correct.
- Main checks (run before reporting completion; record exit codes):

```powershell
npm run test:ci                       # typecheck + 147 structure checks + web tests
cargo test --workspace --offline      # Rust tests (drop --offline if deps must be fetched)
node scripts/check-structure.mjs      # structure checks
python -B docs/sad/contracts/check_local.py
python -B docs/sad/contracts/check_day7.py
python -B docs/sad/contracts/check_review.py
python -B docs/architecture/check_invariants.py
```

- `docs/sad/contracts/validate_spec.py` needs `openapi-spec-validator` + `jsonschema`; if missing, report "could not run", never claim it passed.
- On failure: report the root error + exit code; do not weaken/delete tests to hide failures; do not claim pass.

## 9. Git & what not to commit

- Ignored: `/target/`, `/.local/`, `/.9biz/`, `/tmp/`, `/dist/`, `/artifacts/`, `/output/`, `node_modules`, `dist`, `.vite`, coverage, `.env*` (except `.env.example`), `*.sqlite*`, `*.db*`, `*.log`, cert/key files, `.vscode/`, `.idea/`, `__pycache__`, `.venv`, etc. See `.gitignore`.
- **Commit:** `Cargo.lock`, `package-lock.json`, source code, migrations, manifests, tests, source docs (`.md`, contracts, drawio; `.pptx` under `docs/rd/` when an approved deliverable).
- **Do not commit:** build output, `output/`, runtime DBs, `.env`, secrets, PII, temp files; never `git add -A` blindly when unknown files exist.
- No force-push, no rewriting shared branch history, no deleting files outside task scope. If the task is only an audit/review: **read-only**, no edits.

## 10. Agent workflow

1. Read the relevant files + this `AGENTS.md`; decide whether the task touches "existing" or "roadmap" scope.
2. State a short plan (files to change, tests to run). If the request is ambiguous or hits an unresolved decision in §5: ask or state assumptions explicitly instead of deciding unilaterally.
3. Make **small, scoped changes at the right layer**; preserve surrounding formatting/comments/style; no drive-by refactors.
4. Run the checks in §8; fix until green or report the blocker clearly.
5. Report: what changed, files, commands + exit codes + results, what is missing/roadmap, risks. If AI wrote a significant part, disclose it in the PR (per `CONTRIBUTING.md`).
