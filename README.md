<div align="center">

# Durable Agent

**A Rust prototype for bounded, step-based LLM workflows.**

[![Rust](https://img.shields.io/badge/Rust-2021%20edition-orange?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT%2FApache--2.0-blue?style=flat-square)](LICENSE-MIT)

*Keep workflow control, retry policy, checkpoint writes, and budget accounting in application code—not in the model prompt.*

</div>

## Overview

Durable Agent is a modular Rust workspace exploring the execution layer around LLM workflows. It separates workflow steps, provider calls, budget accounting, and checkpoint storage into small crates.

## Implemented components

| Component | Current implementation |
|---|---|
| Workflow model | Builder API for named LLM steps and configurable retry counts. |
| Provider layer | Async provider abstraction with OpenAI-compatible and mock implementations. |
| Budget engine | Integer micro-USD accounting with a hard per-run ceiling. |
| Retry handling | Bounded retry loop with incremental delay. |
| Checkpoint store | Async local filesystem store that writes JSON checkpoints after successful steps. |
| CLI | Demo command using the workspace runtime. |

## Architecture

```text
durable-agent/
├── crates/
│   ├── durable-agent/       # public API
│   ├── durable-runtime/     # workflow execution
│   ├── durable-budget/      # integer micro-USD accounting
│   ├── durable-checkpoint/  # checkpoint model + local store
│   ├── durable-provider/    # provider abstraction
│   └── durable-cli/         # command-line demo
├── examples/
└── docs/
```

## Quick start

```bash
git clone https://github.com/pratiksolanki8080-commits/durable-agent
cd durable-agent
cargo build --release
cargo run -p durable-cli -- demo --budget-usd 0.25
```

The demo uses the mock provider and does not require an API key.

## Example

```rust
use durable_agent::{Budget, Runtime, Step, Workflow};

let workflow = Workflow::new("research")
    .step(Step::llm("plan").prompt("Break the question into sub-tasks"))
    .step(Step::llm("answer").prompt("Answer each sub-task"))
    .budget(Budget::from_usd(0.50))
    .build();
```

## Important implementation notes

This repository is an actively evolving prototype. The following behavior should not be mistaken for completed guarantees:

- Checkpoints are written after successful steps, but **restart-and-resume is not complete**. The current runtime creates a new run ID inside each invocation, so it does not yet reload the prior invocation's checkpoint.
- Restoring previously spent budget from a checkpoint is not implemented.
- Tool steps currently return a placeholder response; they do not execute external tools.
- The current workflow API focuses on sequential steps; durable scheduling and side-effect idempotency are future work.

These limitations are documented here deliberately so users can evaluate the implementation accurately.

## Development

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets
```

## Roadmap

- Accept a stable run ID and implement explicit resume.
- Restore cumulative budget and workflow state from checkpoints.
- Add idempotency keys for side-effecting operations.
- Implement real tool execution and approval boundaries.
- Add alternate checkpoint backends and tracing.

## Author

**Pratik Solanki** · [GitHub](https://github.com/pratiksolanki8080-commits) · [Email](mailto:pratiksolanki8080@gmail.com)

