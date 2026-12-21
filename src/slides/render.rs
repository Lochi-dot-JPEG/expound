use resvg::{
    tiny_skia::{self},
    usvg::{self},
};
use svgcompose::{
    File, Measure, Rect,
    elements::{Color, Element, Image, Rectangle, Text},
    units::Font,
};

use crate::{expfile::PresentationConfig, slides::*};
use std::iter::zip;

enum SlideElement {
    Paragraph(String),
    Image(String),
}

const FONT_DATA: &[u8] = include_bytes!("../NotoSerif-VariableFont_wdth,wght.ttf");
const DEFAULT_FONT: Font = Font {
    data: FONT_DATA,
    family: Some("Noto Serif"),
    size: 0.5,
    weight: None,
    style: None,
};

pub fn render_slide(
    slide_content: SlideContent,
    slide_sender: Sender<RenderResult>,
    config: &PresentationConfig,
    y_resolution: u32,
) {
    let svg_data = draw_to_svg(&slide_content, &config.aspect).into_bytes();
    let texture = load_svg_to_image(
        &svg_data,
        y_resolution / config.aspect.y * config.aspect.x,
        y_resolution,
    );
    let _ = slide_sender.send(texture); // TODO handle errors
}

pub fn load_svg_to_image(svg_data: &[u8], width: u32, height: u32) -> RenderResult {
    let tree = {
        let mut opt = usvg::Options {
            // TODO set to the temporary folder of the loaded file
            resources_dir: std::fs::canonicalize("./").ok(),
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

    let pixmap_arc = Arc::new(pixmap);

    return RenderResult {
        width,
        height,
        pixels: pixmap_arc,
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
    println!("\n{render}\n");
    render
}
