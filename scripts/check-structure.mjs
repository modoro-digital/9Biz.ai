#!/usr/bin/env node
// Architecture guardrails for the 9BIZ.AI source slice. No dependencies.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const failures = [];
let checks = 0;

function check(condition, message) {
  checks += 1;
  if (!condition) failures.push(message);
}

function read(relative, encoding = 'utf8') {
  return fs.readFileSync(path.join(root, relative), encoding);
}

const requiredFiles = [
  'crates/domain/src/lib.rs',
  'crates/domain/src/identity.rs',
  'crates/domain/src/crm.rs',
  'crates/domain/src/agent.rs',
  'crates/domain/src/care.rs',
  'crates/domain/src/tools.rs',
  'crates/domain/src/team.rs',
  'crates/domain/src/knowledge.rs',
  'crates/ports/src/lib.rs',
  'crates/ports/src/store.rs',
  'crates/ports/src/integrations.rs',
  'crates/usecases/src/lib.rs',
  'crates/usecases/src/workspace.rs',
  'crates/usecases/src/inbox.rs',
  'crates/adapters/src/lib.rs',
  'crates/adapters/src/security.rs',
  'crates/adapters/src/channels.rs',
  'crates/adapters/src/models.rs',
  'crates/adapters/src/mcp.rs',
  'crates/adapters/src/plugins.rs',
  'crates/adapters/src/sqlite/mod.rs',
  'crates/adapters/src/sqlite/identity.rs',
  'crates/adapters/src/sqlite/invitation.rs',
  'crates/adapters/src/sqlite/crm.rs',
  'crates/adapters/src/sqlite/demo.rs',
  'apps/server/src/main.rs',
  'apps/server/src/lib.rs',
  'apps/server/src/http.rs',
  'apps/server/src/error.rs',
  'apps/server/src/state.rs',
  'apps/server/src/agent_demo.rs',
  'apps/web/index.html',
  'apps/web/src/main.tsx',
  'apps/web/src/App.tsx',
  'apps/web/src/client.ts',
  'agents/sales.agent.json',
  'agents/care.agent.json',
  'plugins/fake-model.json',
  'plugins/fake-channel.json',
  'plugins/catalog-mcp.json',
  'docs/architecture/9biz-source-architecture.vi.md',
];
for (const file of requiredFiles) {
  check(fs.existsSync(path.join(root, file)), `missing required file: ${file}`);
}

// The DB bootstrap must stay byte-identical to the SAD artifacts reviewed by
// the team. Changing one without the other is an architecture drift.
for (const pair of [
  ['migrations/control/0001_initial.sql', 'docs/sad/contracts/control.sql'],
  ['migrations/workspace/0001_initial.sql', 'docs/sad/contracts/workspace.sql'],
]) {
  const [left, right] = pair;
  const same = fs.existsSync(path.join(root, left)) && fs.existsSync(path.join(root, right))
    && Buffer.compare(read(left, null), read(right, null)) === 0;
  check(same, `migration drift: ${left} differs from ${right}`);
}

function dependencyBlock(toml, section) {
  const start = toml.indexOf(`[${section}]`);
  if (start < 0) return '';
  const rest = toml.slice(start + section.length + 2);
  const next = rest.search(/\n\[/);
  return next < 0 ? rest : rest.slice(0, next);
}

const domainToml = read('crates/domain/Cargo.toml');
const portsToml = read('crates/ports/Cargo.toml');
const usecasesToml = read('crates/usecases/Cargo.toml');
const adaptersToml = read('crates/adapters/Cargo.toml');
const workspaceToml = read('Cargo.toml');

check(workspaceToml.includes('unsafe_code = "forbid"'), 'workspace must forbid unsafe code');
for (const forbidden of ['rusqlite', 'axum', 'tokio', 'ninebiz-adapters', 'ninebiz-usecases']) {
  check(!dependencyBlock(domainToml, 'dependencies').includes(forbidden), `domain must not depend on ${forbidden}`);
}
for (const forbidden of ['rusqlite', 'axum', 'tokio', 'ninebiz-adapters', 'ninebiz-usecases']) {
  check(!dependencyBlock(portsToml, 'dependencies').includes(forbidden), `ports must not depend on ${forbidden}`);
}
for (const forbidden of ['rusqlite', 'axum', 'ninebiz-adapters', 'ninebiz-adapter', 'std::fs']) {
  check(!dependencyBlock(usecasesToml, 'dependencies').includes(forbidden), `usecases must not depend on ${forbidden}`);
}
check(!dependencyBlock(adaptersToml, 'dependencies').includes('ninebiz-usecases'), 'adapters must not depend on usecases (dev-dependencies only)');

const coreFiles = ['crates/domain/src', 'crates/ports/src', 'crates/usecases/src'];
for (const dir of coreFiles) {
  for (const name of fs.readdirSync(path.join(root, dir))) {
    if (!name.endsWith('.rs')) continue;
    const content = read(`${dir}/${name}`);
    check(!/\brusqlite\b/.test(content), `${dir}/${name} leaks SQLite into the core`);
    check(!/\baxum::|std::fs\b/.test(content), `${dir}/${name} leaks transport/filesystem into the core`);
    check(!/\bunsafe\s*\{/.test(content), `${dir}/${name} contains unsafe block`);
  }
}

// Agent and plugin manifests are data, never executable code or credentials.
const agentFiles = fs.readdirSync(path.join(root, 'agents')).filter((name) => name.endsWith('.json'));
check(agentFiles.length >= 2, 'expected sales and care agent manifests');
const agentIds = new Set();
for (const file of agentFiles) {
  const data = JSON.parse(read(`agents/${file}`));
  const allowed = ['id', 'revision', 'title', 'role', 'skills', 'knowledge', 'model', 'tools', 'requiresApproval'];
  const keys = Object.keys(data);
  check(keys.every((key) => allowed.includes(key)), `agent manifest has an unexpected field: ${file}`);
  for (const key of allowed) check(key in data, `agent manifest missing ${key}: ${file}`);
  check(typeof data.id === 'string' && !agentIds.has(data.id), `duplicate/invalid agent id: ${file}`);
  agentIds.add(data.id);
  check(Array.isArray(data.tools) && data.tools.includes('channel.send'), `agent ${file} must still need channel.send`);
}

const pluginFiles = fs.readdirSync(path.join(root, 'plugins')).filter((name) => name.endsWith('.json'));
const pluginIds = new Set();
const kinds = new Set(['model', 'channel', 'mcp']);
for (const file of pluginFiles) {
  const data = JSON.parse(read(`plugins/${file}`));
  const allowed = ['id', 'kind', 'revision', 'capabilities'];
  check(Object.keys(data).every((key) => allowed.includes(key)), `plugin manifest has an unexpected field: ${file}`);
  check(kinds.has(data.kind), `unknown plugin kind: ${file}`);
  check(Array.isArray(data.capabilities) && data.capabilities.length > 0, `plugin has no capabilities: ${file}`);
  check(!pluginIds.has(data.id), `duplicate plugin id: ${file}`);
  pluginIds.add(data.id);
  check(!JSON.stringify(data).toLowerCase().includes('token'), `secret-like field in plugin manifest: ${file}`);
}

const packageJson = JSON.parse(read('package.json'));
for (const script of ['test:ci', 'typecheck', 'build:web', 'build:desktop-ui', 'check:structure']) {
  check(typeof packageJson.scripts?.[script] === 'string', `package.json missing script ${script}`);
}

if (failures.length) {
  console.error(`Structure check failed (${failures.length}/${checks}):`);
  for (const failure of failures) console.error(` - ${failure}`);
  process.exit(1);
}
console.log(`Structure check passed (${checks} checks).`);
