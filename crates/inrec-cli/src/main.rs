use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version)]
struct Command {
    #[command(subcommand)]
    subcommand: SubCommand,
}

#[derive(Subcommand)]
pub enum SubCommand {
    /// Capture input
    Capture,
    /// Render input
    Render,
}

fn main() {
    let args = Command::parse();
}
