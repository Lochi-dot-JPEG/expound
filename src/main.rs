mod editor;
mod expfile;
mod slides;

use crate::slides::render::render_file;
use std::{env::args, process::exit};

use crate::expfile::Presentation;

#[derive(Default)]
struct Arguments {
    filename: Option<String>,
}

fn main() {
    // TODO read arguments here for making image sequences instead of opening gui
    let args: Vec<String> = args().collect();

    if args.contains(&String::from("-r")) {
        render_file(&args[args.len() - 1], 1080);
        // TODO allow for adjust resolution or export as svg
        exit(0);
    }

    editor::main();
}
