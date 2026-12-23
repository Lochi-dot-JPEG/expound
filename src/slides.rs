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
    pub content_markup: String,
    pub uuid: Uuid,

    pub preview: Option<Texture2D>,
    pub preview_tx: Sender<RenderResult>,
    pub preview_rx: Receiver<RenderResult>,
    pub is_drawing_preview: bool,
    pub needs_preview_redraw: bool,
    pub needs_render_redraw: bool,

    pub rendered: Option<Texture2D>,
    pub render_tx: Sender<RenderResult>,
    pub render_rx: Receiver<RenderResult>,
    pub render_render_index: u64,
    pub preview_render_index: u64,
    pub is_drawing_render: bool,
}
#[derive(Clone)]
pub struct SlideContent {
    pub title: String,
    pub paragraphs: Vec<String>,
    pub images: Vec<SlideImage>,
}

impl SlideContent {
    pub fn empty() -> SlideContent {
        SlideContent {
            title: String::from(""),
            paragraphs: Vec::new(),
            images: Vec::new(),
        }
    }
}

pub struct RenderResult {
    pub width: u32,
    pub height: u32,
    pub pixels: Arc<Pixmap>,
    pub counter_index: u64,
}

impl Slide {
    pub fn render_from_markup(&mut self) {
        let mut text_slices: Vec<&str> = vec![];
        let mut images: Vec<SlideImage> = Vec::new();
        for line in self.content_markup.split("\n").map(|a| a.trim()) {
            if line.is_empty() {
                continue;
            }
            let first = line.chars().next().unwrap();
            let last = line.chars().last().unwrap();
            if first == '[' && last == ']' {
                let new_image = SlideImage::new(&line[1..line.len() - 1]);
                images.push(new_image);
            } else {
                text_slices.push(line);
            }
        }

        let title: String;
        let mut paragraphs: Vec<String> = Vec::new();

        for i in text_slices.iter() {
            paragraphs.push(String::from(*i));
        }
        // TODO read titles using another syntax
        title = String::from("");

        self.content = SlideContent {
            title,
            paragraphs,
            images,
        };
    }
    pub fn new(content_markup: String) -> Slide {
        // TODO check that uri is valid

        let (preview_tx, preview_rx) = channel(); // Create texture receiver and sender
        let (render_tx, render_rx) = channel(); // Create texture receiver and sender
        let mut new_slide = Slide {
            content_markup,
            content: SlideContent::empty(),
            preview: None,
            rendered: None,
            preview_rx,
            preview_tx,
            render_rx,
            render_tx,
            uuid: Uuid::new_v4(),
            is_drawing_preview: false,
            is_drawing_render: false,
            needs_preview_redraw: true,
            needs_render_redraw: false,
            render_render_index: 0,
            preview_render_index: 0,
        };
        new_slide.render_from_markup();
        new_slide
    }
}

pub fn render_slide_threaded(
    config: PresentationConfig,
    y_resolution: u32,
    slide_content: SlideContent,
    sender: Sender<RenderResult>,
    render_counter: &mut u64,
) {
    *render_counter += 1;
    let counter = *render_counter;
    std::thread::spawn(move || {
        render::render_slide(slide_content, sender, &config, y_resolution, counter);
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
