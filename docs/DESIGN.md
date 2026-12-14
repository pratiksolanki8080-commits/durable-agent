# Design Notes

## Problem

Production agents fail for boring systems reasons:

1. Process death loses all in-memory progress
2. Unbounded retries turn transient errors into $10k bills
3. Soft budget instructions inside prompts are ignored under pressure
4. Control flow living inside the LLM makes debugging and auditing nearly impossible

## Approach

Move the dangerous parts out of the model:

- **Control flow** → deterministic workflow graph in Rust
- **Money** → integer micro-USD budget enforced by the runtime
- **Retries** → explicit policy with ceilings
- **Progress** → checkpoints after every successful step

The LLM is only allowed to produce the content of a single step. It never decides whether to continue, how many times to retry, or whether the budget has been exceeded.

## Checkpoint Model

After each step the runtime writes a `Checkpoint` containing:

- `run_id`
- `step_index` + `step_name`
- opaque `state` blob (usually the step output)
- cumulative cost
- timestamp

On startup the runtime loads the latest checkpoint for the run (or starts from zero). This gives at-least-once execution with clear resume semantics.

## Budget Model

All costs are tracked as `u64` micro-USD (1 dollar = 1_000_000).  
No floating point in the enforcement path.  
A charge that would cross the ceiling fails the run with `BudgetExceeded`.

## What this is not

- Not a full multi-agent orchestration framework
- Not a prompt library
- Not a replacement for LangGraph / Temporal / Inngest

It is a focused runtime primitive: durable steps + hard budgets + bounded retries.
