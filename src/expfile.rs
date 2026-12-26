use crate::{
    expfile,
    slides::{self, SlideAspect},
};
use slides::{Slide, SlideImage};
use std::{fs, io};

pub struct Presentation {
    pub slides: Vec<Slide>,
    pub config: PresentationConfig,
}

#[derive(Clone)]
pub struct PresentationConfig {
    pub aspect: SlideAspect,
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
        file_path: String::from(base_path),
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
