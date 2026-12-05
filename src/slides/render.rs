use macroquad::{camera::set_default_camera, texture::Texture2D};
use resvg::{
    tiny_skia::{self},
    usvg::{self},
};
use svgcompose::{
    File, Pc, Px, Rect,
    elements::{Color, Rectangle, Text},
    units::Font,
};

use crate::slides::render_text;
use crate::{expfile::PresentationConfig, slides::*};
use std::{iter::zip, println};

const FONT_DATA: &[u8] = include_bytes!("../NotoSerif-VariableFont_wdth,wght.ttf");
const DEFAULT_FONT: Font = Font {
    family: Some("Noto Serif"),
    size: Some(0.5),
    weight: None,
    style: None,
};

enum Element {
    Image(String),
    Paragraph(String),
}

fn _xortexture(width: usize, height: usize) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    bytes.resize(width * height * 4, 0u8);
    for x in 0..width {
        for y in 0..height {
            let c = ((x ^ y) % 256) as u8;
            let index = x + y * width;
            bytes[index * 4] = c;
            bytes[index * 4 + 1] = c;
            bytes[index * 4 + 2] = c;
            bytes[index * 4 + 3] = 155;
        }
    }
    return bytes;
}

pub fn render_slide(
    slide_content: SlideContent,
    slide_sender: Sender<Texture2D>,
    config: &PresentationConfig,
    y_resolution: u32,
) {
    // TODO check if camera is actually ever changed and if so delete this and
    // other set default cameras
    let svg_data = draw_to_svg(&slide_content, &config.aspect).into_bytes();
    let texture = load_svg_to_image(
        &svg_data,
        y_resolution / config.aspect.y * config.aspect.x,
        y_resolution,
    );
    slide_sender.send(texture);
}

pub fn load_svg_to_image(svg_data: &[u8], width: u32, height: u32) -> Texture2D {
    let tree = {
        let mut opt = usvg::Options {
            // TODO set to the temporary folder of the loaded file
            resources_dir: std::fs::canonicalize("./")
                .ok()
                .and_then(|p| p.parent().map(|p| p.to_path_buf())),
            ..usvg::Options::default()
        };
        //opt.fontdb_mut().load_system_fonts();
        opt.fontdb_mut().load_font_data(FONT_DATA.to_vec());

        for face in opt.fontdb_mut().faces() {
            for f in &face.families {
                println!("{}", f.0);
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
    let pixels: &[u8] = pixmap.data();
    Texture2D::from_rgba8(width as u16, height as u16, pixels)
}

pub fn draw_to_svg(slide: &SlideContent, aspect: &SlideAspect) -> String {
    // Parse elements from slide
    let mut element_count = 0;
    let mut elements: Vec<Element> = Vec::new();
    for p in &slide.paragraphs {
        element_count += 1;
        elements.push(Element::Paragraph(String::from(p)));
    }
    for i in &slide.images {
        element_count += 1;
        elements.push(Element::Paragraph(String::from(&i.uri)));
    }

    // Calculate layout
    let layout_rects = layouts::get_element_rects(element_count, None, &aspect);

    // TODO draw title separately from other arranged elements

    // Create svg file
    let mut file = File::new();
    file.width(aspect.x);
    file.height(aspect.y);

    // Add background
    let full_rect = Rect::new(Px(0.), Px(0.), Pc(100.), Pc(100.));
    let background = Rectangle::new(full_rect).fill(Color::new(196, 196, 196));
    file.append_element(background.to_element());

    // Loop through pairs of each element and its respective rect and add it to the svg file
    for (element, rect) in zip(elements, layout_rects) {
        match element {
            Element::Image(_uri) => {
                let rectangle = Rectangle::new(rect);
                file.append_element(rectangle.to_element());
            }
            Element::Paragraph(text) => {
                println!("adds text");

                let rectangle = Rectangle::new(rect.clone()).fill(Color::new(255, 255, 255));
                file.append_element(rectangle.to_element());

                let text = Text::new(rect, text.clone(), &DEFAULT_FONT);
                file.append_element(text.to_element());
            }
        }
    }

    let render = file.render();
    println!("{render}");
    render
}
