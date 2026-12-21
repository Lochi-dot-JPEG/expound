use std::sync::{
    Arc,
    mpsc::{Receiver, Sender, channel},
};

use macroquad::texture::Texture2D;

mod layouts;
pub mod render;
use resvg::tiny_skia::Pixmap;
use uuid::Uuid;

use crate::expfile::PresentationConfig;
pub struct Slide {
    pub content: SlideContent,
    pub uuid: Uuid,

    pub preview: Option<Texture2D>,
    pub preview_tx: Sender<RenderResult>,
    pub preview_rx: Receiver<RenderResult>,
    pub is_drawing_preview: bool,

    pub rendered: Option<Texture2D>,
    pub render_tx: Sender<RenderResult>,
    pub render_rx: Receiver<RenderResult>,
    pub is_drawing_render: bool,
}
#[derive(Clone)]
pub struct SlideContent {
    pub title: String,
    pub paragraphs: Vec<String>,
    pub images: Vec<SlideImage>,
}

pub struct RenderResult {
    pub width: u32,
    pub height: u32,
    pub pixels: Arc<Pixmap>,
}

impl Slide {
    pub fn new(text_blocks: Vec<&str>, images: Vec<SlideImage>) -> Slide {
        // TODO check that uri is valid

        let title: String;
        let mut paragraphs: Vec<String> = Vec::new();

        for i in text_blocks.iter() {
            paragraphs.push(String::from(*i));
        }
        /*if text_blocks.len() > 1 {
            title = String::from(text_blocks[0]);
        } else {
        } TODO readd titles using another syntax */
        title = String::from("");
        let (preview_tx, preview_rx) = channel(); // Create texture receiver and sender
        let (render_tx, render_rx) = channel(); // Create texture receiver and sender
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
            render_rx,
            render_tx,
            uuid: Uuid::new_v4(),
            is_drawing_preview: false,
            is_drawing_render: false,
        }
    }
}

pub fn render_slide_threaded(
    config: PresentationConfig,
    y_resolution: u32,
    slide_content: SlideContent,
    sender: Sender<RenderResult>,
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
