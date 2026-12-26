use crate::{
    expfile,
    slides::{self, SlideAspect},
};
use slides::{Slide, SlideImage};
use std::{fs, io, path::Path};

pub struct Presentation {
    pub slides: Vec<Slide>,
    pub config: PresentationConfig,
}

impl Presentation {
    pub fn save_file(&self) {
        let export_path = &self.config.file_path;

        match std::fs::write(
            Path::new(export_path),
            &self.render_to_exp_markup().as_bytes(),
        ) {
            Ok(_) => {
                println!("Saved file");
            }
            Err(e) => {
                println!("Could not write file: {}", e);
            }
        }
    }

    fn render_to_exp_markup(&self) -> String {
        let mut render = String::from("");
        for s in 0..self.slides.len() {
            let slide = &self.slides[s];
            render.push_str(&slide.content_markup);
            if s < self.slides.len() - 1 {
                render.push_str("\n---\n");
            }
        }
        render
    }
}

#[derive(Clone)]
pub struct PresentationConfig {
    pub aspect: SlideAspect,
    pub working_directory: String,
    pub file_path: String,
}

/// Loads a markup file
pub fn load_file(filename: &str) -> Result<Presentation, io::Error> {
    let content = fs::read_to_string(filename)?;
    let file_path = fs::canonicalize(filename).unwrap();
    let base_path = file_path.parent().unwrap().to_str().unwrap();

    // TODO extract frontmatter for presentation configuration
    let config = PresentationConfig {
        aspect: SlideAspect { x: 160, y: 90 },
        working_directory: String::from(base_path),
        file_path: String::from(file_path.to_str().unwrap()),
    };

    let slide_markup = content.split("---").map(|a| a.trim());

    let mut slides: Vec<Slide> = Vec::new();
    for slide in slide_markup {
        slides.push(expfile::parse_slide(&slide));
    }

    Ok(Presentation { slides, config })
}

/// Parses a slide from markup
fn parse_slide(text: &str) -> Slide {
    Slide::new(String::from(text))
}
