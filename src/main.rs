mod editor;
mod expfile;
mod font;
mod slides;

use crate::slides::render::render_file;

use crate::expfile::Presentation;

use std::path::PathBuf;

use clap::{Parser, Subcommand};
#[derive(Default)]
struct Arguments {
    filename: Option<String>,
}

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Your presentation file .exp format
    file: String,

    /// Sets a custom config file
    #[arg(short, long, value_name = "FILE")]
    config: Option<PathBuf>,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Open the gui editor
    Gui {},
    /// Render the presentation to png files
    Render {
        /// Vertical resolution of the output. Defaults to 1920x1080.
        resolution: Option<u32>,
    },
}

fn main() {
    let cli = Cli::parse();
    match &cli.command {
        Some(Commands::Gui {}) => {
            editor::main();
        }
        Some(Commands::Render { resolution }) => {
            let res = resolution.unwrap_or_else(|| 1080);
            render_file(&cli.file, res);
            // TODO allow for export as svg/pdf
        }
        None => {
            editor::main();
        }
    }
}
