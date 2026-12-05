use std::{
    sync::mpsc::{Receiver, Sender, channel},
    thread::Scope,
};

use macroquad::texture::Texture2D;

mod layouts;
mod render;
mod render_text;
use uuid::Uuid;

use crate::expfile::PresentationConfig;
pub struct Slide {
    pub content: SlideContent,
    pub preview: Option<Texture2D>,
    pub rendered: Option<Texture2D>,
    pub preview_tx: Sender<Texture2D>,
    pub preview_rx: Receiver<Texture2D>,
    pub is_drawing_preview: bool,
    pub uuid: Uuid,
}
#[derive(Clone)]
pub struct SlideContent {
    pub title: String,
    pub paragraphs: Vec<String>,
    pub images: Vec<SlideImage>,
}

impl Slide {
    pub fn new(text_blocks: Vec<&str>, images: Vec<SlideImage>) -> Slide {
        // TODO check that uri is valid

        let title: String;
        let mut paragraphs: Vec<String> = Vec::new();
        if text_blocks.len() > 1 {
            title = String::from(text_blocks[0]);
            for i in text_blocks[1..].iter() {
                paragraphs.push(String::from(*i));
            }
        } else {
            title = String::from("");
        }
        let (preview_tx, preview_rx) = channel(); // Create texture receiver and sender
        Slide {
            content: SlideContent {
                title,
                paragraphs,
                images,
            },
            preview: None,
            rendered: None,
            preview_rx,
            preview_tx,
            uuid: Uuid::new_v4(),
            is_drawing_preview: false,
        }
    }

    pub fn render_full(self, config: PresentationConfig, y_resolution: u32) {
        return;
        /*
        let lock_clone = Arc::clone(&self.rendered);
        std::thread::spawn(move || {
            //let mut value = lock_clone.write().unwrap();
            *value = Some(render::render_slide(&self, config, y_resolution));
        });*/
    }
}

pub fn render_preview(
    config: PresentationConfig,
    y_resolution: u32,
    slide_content: SlideContent,
    sender: Sender<Texture2D>,
) {
    std::thread::spawn(move || {
        render::render_slide(slide_content, sender, &config, y_resolution);
    });
}

#[derive(Clone)]
pub struct SlideImage {
    pub uri: String,
}

#[derive(Clone)]
pub struct SlideAspect {
    pub x: u32,
    pub y: u32,
}

impl SlideImage {
    pub fn new(uri: &str) -> SlideImage {
        // TODO check that uri is valid
        SlideImage {
            uri: String::from(uri),
        }
    }
}
