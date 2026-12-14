//! Example: simple multi-step research workflow with hard budget.

use durable_agent::{Budget, Runtime, Step, Workflow};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let runtime = Runtime::local_mock("./tmp_checkpoints")?;

    let workflow = Workflow::new("simple-research")
        .step(
            Step::llm("decompose")
                .prompt("Break the topic 'durable AI agents' into 3 sub-questions")
                .max_retries(2),
        )
        .step(
            Step::llm("answer")
                .prompt("Answer each sub-question briefly")
                .max_retries(2),
        )
        .step(Step::llm("synthesize").prompt("Synthesize a short final answer"))
        .budget(Budget::from_usd(0.10))
        .build();

    let result = runtime.run(workflow).await?;
    println!("{}", result.output);
    println!("Cost: ${:.4}", result.cost_usd());
    Ok(())
}
