use clap::{Parser, Subcommand};
use durable_agent::{Budget, Runtime, Step, Workflow};
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "durable-agent", about = "Crash-resilient budget-aware agent runtime")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Run a simple demo workflow with the mock provider
    Demo {
        #[arg(long, default_value = "./checkpoints")]
        checkpoint_dir: String,
        #[arg(long, default_value = "0.25")]
        budget_usd: f64,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Demo {
            checkpoint_dir,
            budget_usd,
        } => {
            let runtime = Runtime::local_mock(&checkpoint_dir)?;
            let workflow = Workflow::new("demo-research")
                .step(Step::llm("plan").prompt("List 3 research sub-questions about durable agents"))
                .step(Step::llm("expand").prompt("Expand each sub-question into a short paragraph"))
                .step(Step::llm("summarize").prompt("Write a concise executive summary"))
                .budget(Budget::from_usd(budget_usd))
                .build();

            let result = runtime.run(workflow).await?;
            println!("\n=== Result ===\n{}", result.output);
            println!("Run ID     : {}", result.run_id);
            println!("Steps     : {}", result.steps_completed);
            println!("Cost      : ${:.6}", result.cost_usd());
        }
    }

    Ok(())
}
