<div align="center">

# Durable Agent

**Crash-resilient + hard-budget agent runtime in pure Rust**

[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](LICENSE-MIT)
[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-v0.1%20active-brightgreen.svg)]()

*The parts of an agent that must never be left to the LLM: control flow, money, and recovery.*

</div>

---

### The problem (real, measured, expensive)

In 2025–2026 almost every team that moved agents past demos hit the same failures:

| Failure | What actually happens | Real cost |
|---------|-----------------------|-----------|
| Process dies / OOM / deploy | All in-memory progress lost | Full restart + wasted tokens |
| Infinite tool retry | Agent loops on 422 / timeout | Documented $40 → $50k bills |
| Soft budget in the prompt | LLM ignores it under pressure | Unpredictable spend |
| Control flow inside the model | Impossible to debug or audit | Engineering time |

Existing frameworks make agents *smarter*.  
**Durable Agent** makes them *survivable and financially bounded*.

---

### What Durable Agent gives you

| Guarantee | Implementation |
|-----------|----------------|
| **Crash recovery** | Checkpoint after every successful step. Resume exactly where you left off. |
| **Hard budget ceiling** | Integer micro-USD arithmetic. Runtime kills the run — the LLM never sees the decision. |
| **Bounded retries** | Explicit max attempts + exponential backoff. No infinite loops. |
| **Deterministic control flow** | Workflow graph owned by Rust. LLM only fills step content. |
| **Single static binary** | No Python runtime, no GIL, no dependency hell. |
| **Observability** | Structured event log + per-step cost accounting. |

---

### Quick Start

```bash
git clone https://github.com/pratiksolanki8080-commits/durable-agent
cd durable-agent
cargo build --release

# Demo with mock provider (no API key needed)
cargo run -p durable-cli -- demo --budget-usd 0.25
```

#### Minimal code

```rust
use durable_agent::{Budget, Runtime, Step, Workflow};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let runtime = Runtime::local_mock("./checkpoints")?;

    let workflow = Workflow::new("research")
        .step(Step::llm("plan").prompt("Break the question into 3 sub-tasks"))
        .step(Step::llm("answer").prompt("Answer each sub-task"))
        .step(Step::llm("synthesize").prompt("Write the final answer"))
        .budget(Budget::from_usd(0.50))   // hard ceiling
        .build();

    let result = runtime.run(workflow).await?;
    println!("{}", result.output);
    println!("Cost: ${:.4}", result.cost_usd());
    Ok(())
}
```

Kill the process after any step. Re-run the same binary. It continues from the last successful checkpoint.

---

### Architecture

```
┌─────────────────────────────────────────────────────────┐
│                 Durable Agent Runtime                   │
├─────────────────────────────────────────────────────────┤
│  Workflow Definition (deterministic step graph)         │
│     Step 1 ──► Step 2 ──► ... ──► Step N                │
├─────────────────────────────────────────────────────────┤
│  Checkpoint Store   (local fs / planned: S3, sqlite)    │
│  Budget Engine      (integer micro-USD, exact)          │
│  Retry Controller   (bounded + backoff)                 │
│  Provider Layer     (OpenAI-compatible + mock)          │
│  Event Log          (structured, cost-aware)            │
└─────────────────────────────────────────────────────────┘
```

The LLM is only allowed to produce the *content* of a step.  
It never decides whether to continue, how many times to retry, or whether the budget is exhausted.

---

### Honest positioning (is this novel?)

**Short answer:** The individual ideas are not brand-new. The focused combination is still rare and useful.

| Project | Focus | Overlap with us |
|---------|-------|-----------------|
| **Allen 1.0** | Durable harness, FSM policy, micro-USD | Closest — stronger on leases & side-effect fencing |
| **Everruns** | Full agent platform + Raft shards | Much larger scope, multi-agent scale |
| **Troupekit** | Crash-resilient resume | Resume only, lighter on budget |
| **Zart / Restate / Temporal** | General durable execution | Heavier infrastructure, not agent-first |
| **LangGraph** | Python graph + checkpoints | Different language & softness of guarantees |

**Where Durable Agent sits:**

- Lightweight, embeddable Rust library (not a platform you operate)
- **Hard integer budget** as a first-class, non-bypassable primitive
- Simple local-first checkpointing that works with zero infra
- Explicit design goal: stop the $50k surprise bill and the “I lost 3 hours of work” crash

It is not trying to replace Temporal or Everruns.  
It is the small, sharp tool you drop into a binary when you need “this agent must not lose progress and must not exceed $X”.

That niche is still under-served.

---

### Current status (v0.1)

**Done**
- Core runtime + step graph
- Local filesystem checkpoints
- Exact micro-USD budget engine
- OpenAI-compatible + mock providers
- CLI demo
- Basic retry policy

**Next (high priority)**
- [ ] Proper resume of spent budget from checkpoint
- [ ] Idempotency keys for tool side-effects
- [ ] Human-in-the-loop approval step
- [ ] SQLite / S3 checkpoint backends
- [ ] Structured output validation per step
- [ ] OpenTelemetry traces

---

### Project layout

```
durable-agent/
├── crates/
│   ├── durable-agent/        # public API
│   ├── durable-runtime/      # workflow engine
│   ├── durable-budget/       # integer money
│   ├── durable-checkpoint/   # storage backends
│   ├── durable-provider/     # LLM providers
│   └── durable-cli/          # command line
├── examples/
├── docs/DESIGN.md
└── README.md
```

---

### License

MIT OR Apache-2.0

---

<div align="center">

**Built by Pratik Solanki**  
AI systems • Agent infrastructure • Looking for internships / new-grad roles

If you have ever lost a long agent run to a crash or woken up to a surprise bill, star the repo and tell me the failure mode you want solved next.

</div>
