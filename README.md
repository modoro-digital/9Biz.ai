# 9BIZ.AI

**Run your business with a team of AI agents.**

9BIZ.AI is a source-available business platform where each AI agent has a job: marketing, sales, customer care or operations. Agents attract customers on social media, answer their messages, move deals forward and report their work on a shared board. Your people assign the work, train the agents and make the decisions.

Run it on your own machine or in the cloud. Manage it from the web or your phone. Built in Rust.

> **Status: early development.** This README describes what we are building. Nothing here is ready for production yet. See the [roadmap](#roadmap) for progress.

## Why 9BIZ.AI

A growing business often runs on separate tools for social posts, chat, sales pages, customer records and tasks. Information gets lost between them, and adding a chatbot only adds one more tool.

9BIZ.AI puts the work in one place:

- **Agents with roles.** Each one has a job, goals, knowledge and limits, like a member of staff.
- **One customer record.** Every message, order and deal belongs to the same customer.
- **Visible work.** Agents and people share one task board, so you can see who did what, and why.
- **Your data, your choice.** Host it yourself or in the cloud.

## Meet the agents

| Agent | What it does |
|---|---|
| **Marketing** | Plans content, drafts and schedules posts, tracks results |
| **Sales** | Qualifies leads, recommends products, follows up, updates the pipeline |
| **Customer care** | Answers questions, handles order requests, passes difficult cases to a person |
| **Operations** | Creates and assigns tasks, sends reminders, prepares reports |
| **Your own** | Built with the SDK for the way your business works |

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

- Customer profiles with full conversation and purchase history
- Products and services catalog, which agents use to answer and recommend
- Sales pipeline with stages you define

### Workspace

- Invite employees, freelancers and partners
- Control what each person and each agent can see and do
- Assign work to agents and train them with documents, examples and feedback

### Tasks and Kanban

- One board for people and agents
- Agents report progress, results and blockers on each task
- People review, comment, approve or send work back

### Mobile app

- Connect to your local or cloud installation
- Chat with agents, assign tasks and approve work
- Get notified when an agent needs you

## How it works

```mermaid
flowchart LR
    C[Customers] --> CH[Social, chat and sales pages]
    CH <--> CORE[9BIZ.AI core]
    CORE <--> A[AI agents]
    CORE <--> DB[(CRM, products, pipeline)]
    CORE <--> T[Tasks and Kanban]
    P[Your team] <--> UI[Web and mobile app]
    UI <--> CORE
    A <--> M[AI models]
```

**An example:**

1. A customer asks about a product on WhatsApp.
2. The Sales agent checks the catalog, answers and creates a lead.
3. The customer asks for a discount above the agent's limit.
4. The agent opens an approval task on the board.
5. You approve it from your phone.
6. The agent replies, updates the pipeline and logs the result on the task.

## People stay in control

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
| **2. First agents** | Customer care and Sales agents, first messaging channel, approval rules | Planned |
| **3. Growth** | Marketing agent, social publishing, sales pages, mobile app | Planned |
| **4. Ecosystem** | SDK, plugins, Operations agent, more channels, local AI models | Planned |

Have an idea or a need we missed? Open a discussion.

## Contributing

We welcome developers, designers, translators and business owners who can tell us how work really gets done. Start with [CONTRIBUTING.md](CONTRIBUTING.md), and please follow the [Code of Conduct](CODE_OF_CONDUCT.md).

Found a security problem? Do not open a public issue. Follow [SECURITY.md](SECURITY.md).

## License

Copyright © 2026 MODORO CORP ("MODORO").

The core is licensed under the [Elastic License 2.0](LICENSE.md). It is source-available. The SDK and templates live in a separate repository under the MIT License.

| You want to | Allowed? |
|---|---|
| Download, run and modify 9BIZ.AI for free | Yes |
| Use it inside your company, on your own machine or cloud server | Yes |
| Build and sell your own plugins with the SDK | Yes |
| Offer 9BIZ.AI to others as a hosted or managed service | Only with a [commercial license](COMMERCIAL.md) |
| Remove or replace the 9BIZ.AI notice and logo | Only with a [commercial license](COMMERCIAL.md) |

This table is a summary. [LICENSE.md](LICENSE.md) is what applies. The 9BIZ.AI name and logo are covered by [TRADEMARK.md](TRADEMARK.md).

## Contact

MODORO CORP · [9bizclaw@modoro.com.vn](mailto:9bizclaw@modoro.com.vn)

WhatsApp, Messenger, Zalo and other product names belong to their owners. 9BIZ.AI is not affiliated with or endorsed by them.
