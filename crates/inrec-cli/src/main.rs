use std::path::PathBuf;

use anyhow::Error;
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
    Capture {
        #[arg(short, long)]
        output: PathBuf,
    },
    /// Render input
    Render {
        input: PathBuf,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(short, long)]
        layout: PathBuf,
        #[arg(short, long)]
        style: Option<PathBuf>,
        #[arg(short, long)]
        fps: Option<u32>,
    },
}

fn main() -> Result<(), Error> {
    let args = Command::parse();

    match args.subcommand {
        SubCommand::Capture { output } => inrec_capture::run(&output),
        SubCommand::Render {
            input,
            output,
            layout,
            style,
            fps,
        } => inrec_render::run(input, output, layout, style, fps),
        _ => todo!(),
    }
}
