use std::path::PathBuf;

use anyhow::Error;
use clap::{Parser, Subcommand};
use inrec_render::render_png;

#[derive(Parser)]
#[command(version)]
struct Command {
    #[command(subcommand)]
    subcommand: SubCommand,
}

#[derive(Subcommand)]
pub enum Render {
    Png {
        #[arg(short, long)]
        layout: PathBuf,
        #[arg(short, long)]
        style: Option<PathBuf>,

        output: PathBuf,
    },
}

#[derive(Subcommand)]
pub enum SubCommand {
    /// Capture input
    Capture {
        #[arg(short, long)]
        output: PathBuf,
    },
    /// Render input
    #[command(subcommand)]
    Render(Render),
}

fn main() -> Result<(), Error> {
    let args = Command::parse();

    match args.subcommand {
        SubCommand::Capture { output } => inrec_capture::run(&output),
        SubCommand::Render(render) => match render {
            Render::Png {
                layout,
                style,
                output,
            } => render_png(layout, style, output),
        },
        _ => todo!(),
    }
}
