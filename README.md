# Durable Agent

**Crash-resilient, budget-aware agent runtime written in Rust.**

The #1 reason AI agents fail in production is not model quality.

It is this:

- Process dies mid-run → all progress lost
- Agent retries the same broken tool call forever
- Token bill explodes overnight
- No way to resume exactly where it left off

**Durable Agent** fixes that.

It gives you:

- **Durable execution** — every step is checkpointed. Crash? Resume.
- **Hard budget guards** — integer micro-dollar limits that the runtime enforces, not the prompt
- **Deterministic control flow** — the runtime owns retries, timeouts, and state transitions. The LLM only fills slots.
- **Single static binary** — no Python runtime, no GIL, no dependency hell
- **Observability first** — structured traces, cost per step, resume points

---

## Why this exists

In 2025–2026 thousands of teams shipped ReAct-style agents.

Most of them hit the same wall:

| Failure mode | What happens | Cost |
|--------------|--------------|------|
| Crash / OOM / deploy | Progress lost, full restart | High token waste |
| Infinite tool retry | Agent loops on 422 / timeout | $50–$50k surprise bills |
| Soft budget in prompt | LLM ignores it under pressure | Unpredictable spend |
| Non-deterministic flow | Impossible to debug or audit | Engineering time |

Existing frameworks focus on making agents *smarter*.  
Durable Agent focuses on making them *survivable*.

---

## Core Guarantees

1. **At-least-once step execution with idempotency keys**
2. **Exact resume from last successful checkpoint**
3. **Hard budget ceiling** (runtime kills the run when hit)
4. **Bounded retries** with exponential backoff + jitter
5. **Full event log** for every state transition

---

## Quick Start

```bash
# Requires Rust 1.75+
cargo install durable-agent --locked

# or build from source
git clone https://github.com/pratiksolanki8080-commits/durable-agent
cd durable-agent
cargo build --release
```

### Minimal example

```rust
use durable_agent::{
    Runtime, Workflow, Step, Budget, RetryPolicy,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let budget = Budget::from_usd(0.50); // hard limit

    let workflow = Workflow::new("research-task")
        .step(Step::llm("plan").prompt("Break the question into sub-tasks"))
        .step(Step::tool("search").max_retries(3))
        .step(Step::llm("synthesize").prompt("Write the final answer"))
        .budget(budget)
        .retry(RetryPolicy::exponential(3));

    let mut runtime = Runtime::local("./checkpoints")?;
    let result = runtime.run(workflow).await?;

    println!("{}", result.output);
    println!("Cost: ${:.4}", result.cost_usd());
    Ok(())
}
```

If the process dies after the search step, the next `runtime.run(...)` resumes from the synthesize step automatically.

---

## Architecture

```
┌──────────────────────────────────────────────────────┐
│                      Durable Agent Runtime                       │
├──────────────────────────────────────────────────────┤
│  Workflow Definition (deterministic graph)                       │
│     ┌────────┐    ┌────────┐    ┌────────┐                   │
│     │  Step 1 │────│  Step 2 │────│  Step N │                   │
│     └────────┘    └────────┘    └────────┘                   │
├──────────────────────────────────────────────────────┤
│  Checkpoint Store (local / S3 / sqlite)                           │
│  Budget Engine (integer micro-USD)                                │
│  Retry & Timeout Controller                                       │
│  Event Log + OpenTelemetry                                        │
└──────────────────────────────────────────────────────┘
```

The LLM is only allowed to produce structured outputs inside a step.  
It never controls the loop, the budget, or the retry policy.

---

## Key Features

### 1. Durable Checkpoints
Every completed step writes a snapshot. On restart the runtime loads the latest snapshot and continues.

### 2. Hard Budget Enforcement
```rust
Budget::from_usd(1.25)           // $1.25 hard ceiling
Budget::from_micro_usd(250_000)  // exact integer arithmetic
```
When the ceiling is hit the run is marked `BudgetExceeded` and stops cleanly.

### 3. Bounded Retries
```rust
RetryPolicy::exponential(max_attempts: 4)
    .with_jitter(0.2)
    .on_status_codes(vec![429, 502, 503])
```

### 4. Pluggable Model Providers
OpenAI, Anthropic, local OpenAI-compatible endpoints, and a mock provider for tests.

### 5. Observability
- Structured JSON event log
- Per-step token + cost accounting
- OpenTelemetry hooks (optional feature)

---

## Project Structure

```
durable-agent/
├── crates/
│   ├── durable-agent/          # main library + re-exports
│   ├── durable-runtime/        # core engine
│   ├── durable-checkpoint/     # storage backends
│   ├── durable-budget/         # integer budget engine
│   ├── durable-provider/       # LLM providers
│   └── durable-cli/            # command line tool
├── examples/
│   ├── simple_research.rs
│   └── resume_after_crash.rs
├── docs/
│   ├── DESIGN.md
│   └── BUDGET.md
└── tests/
```

---

## Real-World Problem This Solves

Teams running agents in production report:

- Overnight jobs that die at 80% and must be restarted from scratch
- Agents that spend $40–$50k in retry loops (real Mandiant / Google Cloud incidents)
- Inability to give finance a predictable cost envelope
- Debugging black boxes because control flow lived inside the prompt

Durable Agent moves the dangerous parts (loop, money, retries) into deterministic Rust code that can be tested, audited, and reasoned about.

---

## Status

**v0.1** — Core runtime, local checkpoint store, budget engine, OpenAI-compatible provider, CLI, examples.

Roadmap:
- [ ] S3 / Redis checkpoint backends
- [ ] Human-in-the-loop approval steps
- [ ] Multi-agent handoff primitives
- [ ] Web dashboard for live runs
- [ ] WASM step sandboxing

---

## License

MIT OR Apache-2.0

---

**Built by Pratik Solanki**  
Looking for AI infrastructure / agent runtime / systems roles.

If you have been burned by a runaway agent bill or a crashed overnight job, this is for you. Star the repo and open an issue with the failure mode you want solved next.
