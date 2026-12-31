use resvg::{
    tiny_skia::{self},
    usvg::{self},
};
use svgcompose::{
    File, Measure, Rect,
    elements::{Color, Element, Image, Rectangle, Text},
    units::Font,
};

use crate::{
    expfile::{self, PresentationConfig},
    font,
    slides::*,
};
use std::{iter::zip, process::exit, thread::sleep, time::Duration};

enum SlideElement {
    Paragraph(String),
    Image(String),
}

const DEFAULT_FONT: Font = Font {
    data: Some(font::FONT_DATA),
    family: Some("Noto Serif"),
    size: Some(5.),
    weight: None,
    style: None,
};

pub fn render_slide(
    slide_content: SlideContent,
    slide_sender: Sender<RenderResult>,
    config: &PresentationConfig,
    y_resolution: u32,
    counter_index: u64,
) {
    let svg_data = draw_to_svg(&slide_content, &config.aspect).into_bytes();
    let mut texture = load_svg_to_image(
        &svg_data,
        y_resolution / config.aspect.y * config.aspect.x,
        y_resolution,
        &config,
    );
    texture.counter_index = counter_index;
    let _ = slide_sender.send(texture); // TODO handle errors
}

pub fn render_file(path: &str, y_resolution: u32) {
    let file = expfile::load_file(path).expect("File load failure {msg}");

    let mut done = 0;
    let mut total = 0;

    let mut ordered_slides = Vec::new();
    for slide in &file.slides {
        let content = slide.content.clone();
        let preview_sender = slide.preview_tx.clone();
        let config = file.config.clone();
        std::thread::spawn(move || {
            render::render_slide(content, preview_sender, &config, y_resolution, 1);
        });
        total += 1;
        ordered_slides.push(slide);
    }
    loop {
        sleep(Duration::from_millis(10));
        for i in 0..ordered_slides.len() {
            let slide = &ordered_slides[i];
            if let Ok(result) = slide.preview_rx.try_recv() {
                let path = format!("{i}.png");
                result
                    .pixels
                    .save_png(&path)
                    .expect(&format!("Could not save the rendered image at {path}"));
                done += 1;
                render_progress_bar(done, total);
            }
        }
        if done == total {
            exit(0);
        }
    }
}

fn render_progress_bar(done: i32, total: i32) {
    println!("Rendering slides: {}/{} completed", done, total)
}

pub fn load_svg_to_image(
    svg_data: &[u8],
    width: u32,
    height: u32,
    config: &PresentationConfig,
) -> RenderResult {
    let tree = {
        let mut opt = usvg::Options {
            // TODO set to the temporary folder of the loaded file
            resources_dir: std::fs::canonicalize(&config.working_directory).ok(),
            ..usvg::Options::default()
        };
        opt.fontdb_mut().load_font_data(font::FONT_DATA.to_vec());
        #[cfg(debug_assertions)]
        {
            for face in opt.fontdb_mut().faces() {
                for f in &face.families {
                    println!("{}", f.0);
                }
            }
        }

        usvg::Tree::from_data(svg_data, &opt).unwrap()
    };

    let pixmap_size = tree.size().to_int_size();
    let p_width = pixmap_size.width() as f32;
    let p_height = pixmap_size.height() as f32;
    let s_w = width as f32 / p_width;
    let s_h = height as f32 / p_height;
    let mut pixmap = tiny_skia::Pixmap::new(width, height).unwrap();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(s_w, s_h),
        &mut pixmap.as_mut(),
    );

    let pixmap_arc = Arc::new(pixmap);

    return RenderResult {
        width,
        height,
        pixels: pixmap_arc,
        counter_index: 0,
    };
}

pub fn draw_to_svg(slide: &SlideContent, aspect: &SlideAspect) -> String {
    // Parse elements from slide
    let mut element_count = 0;
    let mut elements: Vec<SlideElement> = Vec::new();
    for p in &slide.paragraphs {
        element_count += 1;
        elements.push(SlideElement::Paragraph(String::from(p)));
    }
    for i in &slide.images {
        element_count += 1;
        elements.push(SlideElement::Image(String::from(&i.uri)));
    }

    // Calculate layout
    let layout_rects = layouts::get_element_rects(element_count, None, &aspect);

    // TODO draw title separately from other arranged elements

    // Create svg file
    let mut file = File::new(aspect.x, aspect.y);

    // Add background
    let full_rect = Rect::new(
        Measure::px(0.),
        Measure::px(0.),
        Measure::px(aspect.x as f32),
        Measure::px(aspect.y as f32),
    );
    let background = Rectangle::new(full_rect).fill(Color::new(196, 196, 196));
    file.append_element(Element::new(background));

    // Loop through pairs of each element and its respective rect and add it to the svg file
    for (element, rect) in zip(elements, layout_rects) {
        match element {
            SlideElement::Image(uri) => {
                let rectangle = Rectangle::new(rect);
                let img = Image::new(rect, uri);
                file.append_element(Element::new(rectangle));
                file.append_element(Element::new(img));
            }
            SlideElement::Paragraph(text) => {
                let rectangle = Rectangle::new(rect.clone()).fill(Color::new(255, 255, 255));
                file.append_element(Element::new(rectangle));

                let text = Element::new(Text::new(rect, text.clone(), &DEFAULT_FONT));
                file.append_element(text);
            }
        }
    }

    let render = file.render();
    #[cfg(debug_assertions)]
    {
        println!("\n{render}\n");
    }
    render
}
