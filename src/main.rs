mod editor;
mod expfile;
mod font;
mod slides;
use macroquad::conf::Conf;
use macroquad::miniquad::conf::Platform;
use macroquad::{input, prelude::*};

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
    #[command(subcommand)]
    command: Option<Commands>,

    file: Option<PathBuf>,
}

const APP_NAME: &str = "Expound";

#[derive(Subcommand)]
enum Commands {
    /// Open the gui editor
    Gui {
        /// Your presentation file .exp format
        file: Option<String>,
    },
    /// Render the presentation to png files
    Render {
        /// Your presentation file .exp format
        file: String,
        /// Vertical resolution of the output. Defaults to 1920x1080.
        resolution: Option<u32>,
    },
}

fn window_conf() -> Conf {
    Conf {
        miniquad_conf: miniquad::conf::Conf {
            window_title: String::from(APP_NAME),
            platform: Platform {
                //linux_backend: WaylandWithX11Fallback, // Required to be disabled to fix drag and
                //drop functionality
                ..Default::default()
            },
            ..Default::default()
        },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
pub async fn main() {
    let cli = Cli::parse();

    if let Some(f) = cli.file {
        match editor::run(&Some(f.into_string().unwrap())) {
            Ok(()) => (),
            Err(e) => {
                println!("Iced error: {e}");
            }
        };
    }
    match &cli.command {
        Some(Commands::Gui { file }) => {
            match editor::run(&file) {
                Ok(()) => (),
                Err(e) => {
                    println!("Iced error: {e}");
                }
            };
        }
        Some(Commands::Render { resolution, file }) => {
            let res = resolution.unwrap_or_else(|| 1080);
            render_file(file, res);
            // TODO allow for export as svg/pdf
        }
        None => {
            match editor::run(&None) {
                Ok(()) => (),
                Err(e) => {
                    println!("Iced error: {e}");
                }
            };
        }
    }
}
