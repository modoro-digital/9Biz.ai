# 9BIZ.AI - The first business platform with agents

## Find a great product. Let 9BIZ.AI handle the business.

9BIZ.AI is a source-available business platform run by a team of AI agents. You bring a good product and set the goals. The agents find customers, talk to them, sell, provide support and report back on a shared board.

Start with the built-in agents, add more from the Agent Store, or build your own and sell it.

Run it on your own machine or in the cloud. Manage it from the web or your phone. Built in Rust.

> **Status: early development.** This README describes what we are building. Nothing here is ready for production yet. See the [roadmap](#roadmap) for progress.

## Why 9BIZ.AI

Many people can make a good product. Far fewer can also run marketing, sales, support and operations at the same time. The usual answer is to hire a team or piece together separate tools, and information gets lost between them.

9BIZ.AI puts that work in one place:

- **Agents with roles.** Each one has a job, goals, knowledge and limits, like a member of staff.
- **One customer record.** Every message, order and deal belongs to the same customer.
- **Visible work.** Agents and people share one task board, so you can see who did what, and why.
- **An open store.** When you need a new skill, install an agent that has it.
- **Your data, your choice.** Host it yourself or in the cloud.

## Built-in agents

Every workspace starts with a basic team:

| Agent | What it does |
|---|---|
| **Marketing** | Plans content, drafts and schedules posts, tracks results |
| **Sales** | Qualifies leads, recommends products, follows up, updates the pipeline |
| **Customer care** | Answers questions, handles order requests, passes difficult cases to a person |
| **Operations** | Creates and assigns tasks, sends reminders, prepares reports |

Train them with your own products, policies and examples.

## Agent Store

Need a real estate sales agent, a restaurant booking agent or a specialist in your language? Find one in the store and add it to your team.

**For businesses:** see what an agent does, what it costs and which permissions it needs before you install it.

**For developers:** package your expertise as an agent, publish it, and offer it free or for a price.

### What is inside an agent

| Part | What it is | Example |
|---|---|---|
| **Role** | The job, goals and limits | Book tables; never confirm more than 20 guests |
| **Skills** | How to do specific work | Handle a booking change |
| **Knowledge** | What it needs to know | Menu, opening hours, house rules |
| **Tools** | What it can use to act | Calendar, messaging, payment link |
| **Permissions** | What it may access | Read bookings; send messages |

An early sketch of an agent package. The format will change:

```yaml
name: restaurant-booking
version: 0.1.0
role: Manage table bookings for a restaurant
skills:
  - skills/new-booking.md
  - skills/change-booking.md
knowledge:
  - knowledge/booking-policy.md
tools:
  - calendar
  - messaging
permissions:
  - bookings:read
  - bookings:write
  - messages:send
requires_approval:
  - bookings.large_group
```

### Trust in the store

- Agents declare their permissions, and you approve them before installation.
- Agents are reviewed before they are listed.
- Each agent runs in isolation and cannot read another agent's private data.
- Your business data is not shared with the agent's developer unless you allow it.

Store terms, fees and payouts will be published before the store opens.

## Features

### Channels

- Publish to social media and manage replies
- Bring customer messages from WhatsApp, Messenger, Zalo and other channels into one inbox
- Hand a conversation from an agent to a person, and back, without losing the history

Each channel works through its official API and follows that platform's rules.

### Sales

- Build sales pages and landing pages
- Capture leads from external landing page builders
- Turn a visitor into a lead, a conversation and an order in one flow

### CRM

- Customer profiles with conversations, orders, activity and preferences in one place
- Products and services catalog, which agents use to answer and recommend
- Sales pipeline with stages you define

### Workspace

- Invite employees, freelancers and partners
- Control what each person and each agent can see and do
- Assign work to agents and train them with documents, examples and feedback

### Analytics

- Results by agent, channel and mission
- Which conversations and content led to sales
- Agent quality: response time, handovers and customer feedback

### Tasks and Kanban

- One board for people and agents
- Agents report progress, results and blockers on each task
- People review, comment, approve or send work back

### Mobile app

- Connect to your local or cloud installation
- Chat with agents, assign tasks and approve work
- Get notified when an agent needs you

## How it works

You set a goal. 9BIZ.AI turns it into work, does the work, and learns from the result.

```mermaid
flowchart LR
    D[Your data<br/>products, company, customers] --> G[Goal<br/>what you want to achieve]
    G --> M[Missions<br/>who to reach, and why]
    M --> A[Agents<br/>choose and take the next step]
    A --> T[Tools<br/>CRM, orders, content]
    A --> C[Channels<br/>chat, social, sales pages]
    C --> R[Results<br/>replies, orders, revenue]
    T --> R
    R --> D
    P[Your team] -.->|approve, train, correct| A
```

| Step | What happens | Example |
|---|---|---|
| **1. Goal** | You say what you want | Get more first-time coffee buyers to order again this quarter |
| **2. Insight** | 9BIZ.AI looks for patterns in your data | Most repeat orders come about four weeks after the first bag |
| **3. Mission** | The goal becomes work for specific customers | Reach first-time buyers in week four |
| **4. Action** | Agents write, reply, recommend and follow up | Send a message to customers who agreed to receive one |
| **5. Result** | You see what worked and what it earned | Replies, orders and revenue for each mission |

**Inside one conversation:**

1. A customer asks about a product on WhatsApp.
2. The Sales agent checks the catalog, answers and creates a lead.
3. The customer asks for a discount above the agent's limit.
4. The agent opens an approval task on the board.
5. You approve it from your phone.
6. The agent replies, updates the pipeline and logs the result on the task.

## You stay in control

9BIZ.AI handles the daily work. You own the product, the promises made to customers and the final decisions.

- **Approval rules.** Choose which actions need a person, such as discounts, refunds or public posts.
- **Limits.** Each agent gets only the data and tools its job needs.
- **Activity log.** See what each agent did and what information it used.
- **Pause.** Stop one agent, or all of them, at any time.

## Why Rust

- **Handles many conversations at once** with low overhead
- **Uses little memory**, which matters on a local machine or a small server
- **Catches many memory and concurrency errors** before the software runs
- **Simple to deploy**, with few runtime dependencies

AI response time still depends mostly on the model you choose. Rust keeps everything around the model fast.

## Project structure

The repository is a Rust modular monolith with a React/Vite web app. The source tree is under active construction; see [docs/architecture/9biz-source-tree.vi.md](docs/architecture/9biz-source-tree.vi.md) for the annotated tree and [docs/architecture/9BIZ-Architecture-Full.vi.md](docs/architecture/9BIZ-Architecture-Full.vi.md) for the architecture + RD overview.

```text
crates/
  domain/       Pure business rules for M01–M07 (no SQL, HTTP or IO)
  ports/        Boundary traits: Store, Channel, Model, EventSink, tools...
  usecases/     Application workflows (workspace, inbox, ...)
  adapters/     SQLite stores, security, channels, models, plugins, MCP
apps/
  server/       9bizd: HTTP API (/v1), WebSocket (/v1/events), host routing
  web/          React + Vite web app, including the shared i18n module in src/i18n/
  desktop/      Optional shell that opens the web app
  tunnel/       Optional remote-access tunnel configuration
agents/         Built-in agent manifests (sales, care)
plugins/        Built-in plugin manifests (fake-channel, fake-model, catalog-mcp)
migrations/     SQLite migrations: control/ (machine) and workspace/ (tenant)
scripts/        Structure checks and developer tooling
tests/          Web/client tests
docs/
  sad/          SAD Local, contracts, QA evidence, sprint notes
  architecture/ Architecture, source tree, integration and analysis docs
  rd/           Research & Design deliverables (Markdown + slides)
output/         Exported PDF/DOCX/ZIP deliverables
```

- `Cargo.toml` at the root is the Rust workspace; `Cargo.lock` is committed for reproducible builds.
- `package.json` / `package-lock.json` manage the web toolchain (Vite, TypeScript, tests).
- `migrations/control/0001_initial.sql` and `migrations/workspace/0001_initial.sql` are kept byte-identical to the contracts in `docs/sad/contracts/`.
- Dependencies point one way: `apps/server → adapters → usecases → ports → domain`. `domain` stays free of SQL, HTTP and IO; `unsafe_code = "forbid"` applies across the Rust workspace.

## Internationalization (i18n)

The shared UI i18n module lives in `apps/web/src/i18n/` and is used by the web app (`apps/web`) and the optional desktop shell (`apps/desktop/ui`).

| Path | Purpose |
|---|---|
| `apps/web/src/i18n/messages/en.ts` | Source-of-truth message catalogue (English). `MessageKey` is derived from it; source code and default UI copy stay English. |
| `apps/web/src/i18n/messages/vi.ts` | Vietnamese catalogue typed as `Record<MessageKey, string>`, so a missing key fails the TypeScript build. |
| `apps/web/src/i18n/core.ts` | Pure helpers with no React dependency: `translate`, `resolveLocale`, `formatDateValue`, `errorKey`, `ROLE_KEYS`, `LOCALE_STORAGE_KEY`. |
| `apps/web/src/i18n/index.tsx` | `I18nProvider`, `useI18n()` (`locale`, `setLocale`, `t`, `formatDate`); sets `<html lang>` and persists the choice in `localStorage["9biz.locale"]`. |
| `apps/web/src/i18n/LanguageSwitch.tsx` | Compact EN / VI switcher shown on login, join, dashboard and the desktop shell. |

- **Detection order:** stored choice in `localStorage["9biz.locale"]` → browser language (`vi*` → `vi`) → English (`en`, default).
- **Usage:** components call `const { t, formatDate } = useI18n()` and render `t('some.key', { name })`; never hardcode UI copy in TSX. API error codes are mapped by `friendlyError(error, t)` / `errorKey(code)` to `error.<CODE>` and fall back to `error.unknown`; dates use `formatDate(value)` instead of `toLocaleString` with a hardcoded locale.
- **Adding a language:** add its code to `Locale` / `SUPPORTED_LOCALES` and `CATALOGS` in `core.ts`, create `messages/<code>.ts` implementing `Record<MessageKey, string>`, add its label to `LanguageSwitch.tsx`, and cover it in `tests/web/i18n.test.ts` (run by `npm run test:ci`).
- **Adding a string:** add the key to `messages/en.ts` (English source) and `messages/vi.ts` in the same change; TypeScript enforces catalog parity.
- **Language policy:** all source code, comments, logs, errors, fixtures and default UI strings in Git are English; non-English copy belongs only in dedicated locale catalogs such as `messages/vi.ts`. Documentation under `docs/` may be split into `docs/en/` and `docs/vi/` (or use explicit `*.en.md` / `*.vi.md` suffixes).

## Deployment

| | Local | Cloud |
|---|---|---|
| **Runs on** | Your computer or office server | Your cloud server |
| **Best for** | Keeping business data on your own hardware | Teams in several places, always-on channels |
| **Mobile app** | Yes, through a secure connection | Yes |

**A note on local data:** messages pass through the channels you connect. If you use a cloud AI model, the content sent to it leaves your machine. Support for locally run models is planned.

## Getting started

Installation packages are not available yet. Watch this repository to hear about the first release.

## Roadmap

| Phase | Focus | Status |
|---|---|---|
| **1. Foundation** | Rust core, workspace, roles, CRM, task board | In design |
| **2. First agents** | Built-in Customer care and Sales agents, first messaging channel, approval rules | Planned |
| **3. Growth** | Built-in Marketing and Operations agents, social publishing, sales pages, analytics, mobile app | Planned |
| **4. Ecosystem** | Agent SDK, Agent Store, more channels, local AI models | Planned |

Have an idea or a need we missed? Open a discussion.

## Contributing

We welcome developers, designers, translators and business owners who can tell us how work really gets done. Start with [CONTRIBUTING.md](CONTRIBUTING.md), and please follow the [Code of Conduct](CODE-OF-CONDUCT.md).

Working with an AI coding agent? Point it at [AGENTS.md](AGENTS.md) first — it documents the architecture rules, SAD invariants, testing commands, and the English-only policy for project documents in Git (docs may be split into `docs/en/` and `docs/vi/`).

Found a security problem? Do not open a public issue. Follow [SECURITY.md](SECURITY.md).

## License

Copyright © 2026 MODORO CORP ("MODORO").

The core is licensed under the [Elastic License 2.0](LICENSE.md). It is source-available. The SDK and templates live in a separate repository under the MIT License.

| You want to | Allowed? |
|---|---|
| Download, run and modify 9BIZ.AI for free | Yes |
| Use it inside your company, on your own machine or cloud server | Yes |
| Build and sell your own agents and plugins with the SDK | Yes |
| Offer 9BIZ.AI to others as a hosted or managed service | Only with a [commercial license](COMMERCIAL.md) |
| Remove or replace the 9BIZ.AI notice and logo | Only with a [commercial license](COMMERCIAL.md) |

This table is a summary. [LICENSE.md](LICENSE.md) is what applies. The 9BIZ.AI name and logo are covered by [TRADEMARK.md](TRADEMARK.md).

## Contact

MODORO CORP · [9bizclaw@modoro.com.vn](mailto:9bizclaw@modoro.com.vn)

WhatsApp, Messenger, Zalo and other product names belong to their owners. 9BIZ.AI is not affiliated with or endorsed by them.
