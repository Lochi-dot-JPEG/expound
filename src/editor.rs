use crate::editor::Message::{AddSlide, ChangeSlide, SelectSlide};
use crate::slides::render::render_file;
use crate::slides::{Slide, render_slide_threaded};
use crate::{Presentation, expfile, font, slides};
use iced::advanced::Widget;
use iced::wgpu::wgc::device::UserClosures;
use iced::widget::image::Handle;
use iced::widget::{Button, Column, Row, Text, button, column, image, mouse_area, row, text};
use macroquad::{input, prelude::*};

use crate::editor;
use iced::{self, Element, Rectangle, Task};
use macroquad::ui::Skin;
use macroquad::ui::{
    self, hash, root_ui,
    widgets::{self, Group},
};
use macroquad::window;

#[derive(Default)]
enum Screen {
    #[default]
    Editor,
    RenderPrompt,
}

#[derive(Default)]
struct GuiState {
    current_slide: usize, // TODO use uuid for this for rearranging slide list
    render_counter: u64,
    screen: Screen,
}

#[derive(Default)]
struct State {
    gui_state: GuiState,
    file: Option<Presentation>,
}

impl State {
    fn boot(file_path: &Option<String>) -> State {
        let file: Option<Presentation> = match file_path {
            Some(f) => Some(expfile::load_file(&f).expect("File load failure {msg}")),
            None => None,
        };
        let state = State {
            gui_state: GuiState {
                current_slide: 0,
                render_counter: 0,
                screen: Screen::Editor,
            },
            file,
        };
        state
    }

    fn update(&mut self, message: Message) {
        render_needed_full(self);
        render_needed_previews(self);

        if let Some(f) = &mut self.file {
            for i in 0..f.slides.len() {
                let data = &mut f.slides[i];

                if let Ok(result) = data.preview_rx.try_recv() {
                    if result.counter_index > data.preview_render_index {
                        let pixels: Vec<u8> = result.pixels.data().into();
                        data.preview = Some(Handle::from_rgba(result.width, result.height, pixels));
                        data.preview_render_index = result.counter_index;
                    }
                }
            }
        }

        match message {
            Message::RemoveSlide(s) => {
                if let Some(f) = &mut self.file {
                    f.slides.remove(s);
                }
            }
            Message::ShiftSlide(s, movement) => {
                if let Some(f) = &mut self.file {
                    f.slides.swap(s, (s as isize + movement) as usize);
                }
            }
            Message::SelectSlide(s) => {
                self.gui_state.current_slide = s;
                // TODO error check for slide count
            }
            Message::ChangeSlide(s) => {
                self.gui_state.current_slide = (self.gui_state.current_slide as isize + s) as usize;
                // TODO error check for slide count
            }
            Message::AddSlide => {
                if let Some(f) = &mut self.file {
                    add_slide(&mut f.slides);
                }
            }
        }
    }
    fn view(&self) -> Row<Message> {
        let counter: Text = text(self.gui_state.current_slide);
        let next_button = button(">").on_press(Message::ChangeSlide(1));
        let prev_button = button("<").on_press(Message::ChangeSlide(-1));
        let ticker = column![counter, next_button, prev_button];

        let mut slide_list = column![].into();
        if let Some(_) = &self.file {
            slide_list = draw_slides_list(&self);
        };

        let interface = row![ticker, slide_list];
        interface
    }
}

#[derive(Debug, Clone, Copy)]
enum Message {
    SelectSlide(usize),
    ChangeSlide(isize),
    AddSlide,
    RemoveSlide(usize),
    ShiftSlide(usize, isize),
}

const SIDEBAR_MAX_SIZE: f32 = 500.;
const MARGIN: f32 = 12.;
const SLIDE_RENDER_HEIGHT: u32 = 1080; // TODO consider making this dynamic based on display resolution
const SLIDE_PREVIEW_HEIGHT: f32 = 90.;
const SLIDE_PREVIEW_WIDTH: f32 = 160.;
const SLIDE_PREVIEW_SIDE_WIDTH: f32 = 8.;
const NAV_HEIGHT: f32 = 24.;
const NAV_BUTTON_WIDTH: f32 = 48.;
const BACKGROUND: Color = Color::from_rgba(235, 235, 235, 255);

const DOCS_LINK: &str = "https://lochek.codeberg.page/docs/expound/";
const SLIDE_PREVIEW_BOX_HEIGHT: f32 = SLIDE_PREVIEW_HEIGHT + MARGIN * 2.;
const SCROLLBAR_WIDTH: f32 = 12.;
const NAV_BUTTONS: [&str; 5] = ["Save", "Help", "Open", "New", "Render"];

pub async fn main_loop(file_path: &Option<String>) {
    let file: Option<Presentation> = match file_path {
        Some(f) => Some(expfile::load_file(f).expect("File load failure {msg}")),
        None => None,
    };
    let mut state = State {
        gui_state: GuiState {
            current_slide: 0,
            render_counter: 0,
            screen: Screen::Editor,
        },
        file,
    };
    let skin = create_skin();

    clear_background(BLACK);

    loop {
        root_ui().push_skin(&skin);
        //draw_old(&mut state);
        render_needed_previews(&mut state);
        render_needed_full(&mut state);
        root_ui().pop_skin();
        next_frame().await;
        poll_input(&mut state.file);
    }
}

pub fn run(file: &Option<String>) -> iced::Result {
    let f = file.clone();
    let application = iced::application(move || State::boot(&f), State::update, State::view);
    application.run()
}

fn poll_input(file: &mut Option<Presentation>) {
    for f in input::get_dropped_files() {
        let path = f.path.unwrap();
        if !path.to_str().unwrap().ends_with(".exp") {
            println!("Expected a .exp file");
            continue;
        }
        if let Ok(f) = expfile::load_file(path.to_str().unwrap()) {
            *file = Some(f);
        }
    }
    if input::is_key_pressed(KeyCode::S)
        && (input::is_key_down(KeyCode::LeftControl) || input::is_key_down(KeyCode::RightControl))
    {
        if let Some(f) = &file {
            f.save_file();
        }
    }
}

fn render_needed_full(state: &mut State) {
    let gui_state = &mut state.gui_state;
    if let Some(f) = &mut state.file {
        if f.slides.len() >= gui_state.current_slide {
            let slide = &mut f.slides[gui_state.current_slide];
            if slide.needs_render_redraw || (slide.rendered.is_none() && !slide.is_drawing_render) {
                slide.is_drawing_render = true;
                slide.needs_render_redraw = false;
                render_slide_threaded(
                    f.config.clone(),
                    SLIDE_RENDER_HEIGHT,
                    slide.content.clone(),
                    slide.render_tx.clone(),
                    &mut gui_state.render_counter,
                );
            }
        }
    }
}

fn render_needed_previews(state: &mut State) {
    if let Some(f) = &mut state.file {
        for slide in &mut f.slides {
            if slide.needs_preview_redraw || (slide.preview.is_none() && !slide.is_drawing_preview)
            {
                slide.is_drawing_preview = true;
                slide.needs_preview_redraw = false;
                slides::render_slide_threaded(
                    f.config.clone(),
                    SLIDE_PREVIEW_HEIGHT as u32,
                    slide.content.clone(),
                    slide.preview_tx.clone(),
                    &mut state.gui_state.render_counter,
                );
            }
        }
    }
}

/*fn draw_old(_state: &mut editor::State) {
    clear_background(BLACK);
    let mut file: &mut Option<Presentation> = &mut _state.file;
    let state: &mut GuiState = &mut _state.gui_state;
    let width = window::screen_width();
    let height = window::screen_height() - NAV_HEIGHT;

    let sidebar_width = f32::min(
        SIDEBAR_MAX_SIZE,
        SLIDE_PREVIEW_WIDTH + SLIDE_PREVIEW_SIDE_WIDTH + MARGIN * 6.,
    );

    // Slide list

    widgets::Window::new(
        hash!("slidelist"),
        vec2(0.0, NAV_HEIGHT),
        vec2(sidebar_width + SCROLLBAR_WIDTH, height),
    )
    .movable(false)
    .titlebar(false)
    .ui(&mut *root_ui(), |ui| match &mut file {
        Some(i) => {
            // Make sure previews are drawn
            //draw_slides_list(i, sidebar_width, state);
        }
        None => {
            ui.label(vec2(0., 0.), "Drag a file here to open it");
        }
    });

    // Nav buttons

    widgets::Window::new(
        hash!("nav_buttons"),
        vec2(-MARGIN, -MARGIN),
        vec2(width + MARGIN, NAV_HEIGHT + MARGIN * 2.),
    )
    .movable(false)
    .titlebar(false)
    .ui(&mut *root_ui(), |ui| {
        for n in 0..NAV_BUTTONS.len() {
            let label = NAV_BUTTONS[n];
            if ui.button(vec2(n as f32 * NAV_BUTTON_WIDTH, 0.), label) {
                match label {
                    "Save" => {
                        if let Some(f) = file {
                            f.save_file();
                        }
                    }
                    "Render" => {
                        if let Some(f) = file {
                            f.save_file();
                            let path = &f.config.file_path;
                            render_file(path, 1080);
                        }
                    }
                    "Open" => {
                            match expfile::open_file() {
                                Some(p) => *file = Some(p),
                                None => {},
                            }
                    }
                    "New" => {
                            match expfile::new_file() {
                                Some(p) => *file = Some(p),
                                None => {},
                            }
                    }
                    "Help" => match open::that(DOCS_LINK) {
                        Ok(()) => {},
                        Err(err) => {
                            panic!("An error occurred when opening '{}': {}. You can manually copy and paste this link into your web browser.", DOCS_LINK, err)
                        }
                    },
                    _ => {}
                }
            }
        }
    });

    // Current slide preview
    let slide_preview_panel_width = width - sidebar_width - SCROLLBAR_WIDTH;
    let slide_preview_width = slide_preview_panel_width - MARGIN * 2.;
    widgets::Window::new(
        hash!("slide_preview"),
        vec2(sidebar_width + SCROLLBAR_WIDTH, NAV_HEIGHT),
        vec2(slide_preview_panel_width, height),
    )
    .titlebar(false)
    .movable(false)
    .ui(&mut *root_ui(), |ui| {
        match &mut file {
            Some(f) => {
                if state.current_slide >= f.slides.len() {
                    state.current_slide = f.slides.len() - 1;
                }

                let slide = &mut f.slides[state.current_slide];

                if let Ok(result) = slide.render_rx.try_recv() {
                    if result.counter_index > slide.render_render_index {
                        let pixels: &[u8] = result.pixels.data();
                        slide.rendered = Some(Texture2D::from_rgba8(
                            result.width as u16,
                            result.height as u16,
                            pixels,
                        ));
                        slide.render_render_index = result.counter_index;
                    }
                    slide.is_drawing_render = false;
                }

                let preview_height =
                    slide_preview_width * f.config.aspect.y as f32 / f.config.aspect.x as f32;
                let preview_height = preview_height.min(height / 2.);

                let preview_width =
                    preview_height * f.config.aspect.x as f32 / f.config.aspect.y as f32;
                let mut slide_x_pos = 0.;
                if preview_width < slide_preview_width {
                    slide_x_pos = (slide_preview_width - preview_width) / 2.;
                }

                let _texture_pressed = match slide.rendered.clone() {
                    Some(i) => widgets::Texture::new(i.clone())
                        .position(Vec2::new(slide_x_pos, 0.))
                        .size(preview_width, preview_height)
                        .ui(ui),
                    None => false,
                };

                // Text Editor
                Group::new(
                    hash!("rightside"),
                    vec2(slide_preview_panel_width, height - preview_height),
                )
                .position(vec2(0., preview_height))
                .ui(ui, |ui| {
                    let edited = ui.editbox(
                        hash!("editor"),
                        Vec2::new(
                            slide_preview_width - MARGIN,
                            height - preview_height - MARGIN * 4.,
                        ),
                        &mut slide.content_markup,
                    );
                    if edited {
                        slide.render_from_markup();
                        slide.needs_preview_redraw = true;
                        slide.needs_render_redraw = true;
                        // TODO cancel in progress renders as well
                    }
                });
            }
            None {} => {}
        }
    });
}*/

fn draw_slides_list(_state: &State) -> Element<'_, Message> {
    //let state = &_state.gui_state;
    let file = &_state.file;
    if let Some(f) = file {
        //let mut to_remove = None;
        let mut slide_list = Column::new();
        for i in 0..f.slides.len() {
            let data = &f.slides[i];

            let preview = match &data.preview {
                Some(d) => mouse_area(image(d)).on_press(Message::SelectSlide(i)),
                None => mouse_area(text("Rendering still")).on_press(Message::SelectSlide(i)),
            };
            // TODO show unrendered slide at nice size

            let controls = row![
                button("X").on_press(Message::RemoveSlide(i)),
                button("<").on_press(Message::ShiftSlide(i, -1)),
                button(">").on_press(Message::ShiftSlide(i, 1)),
            ];
            slide_list = slide_list.push(column![preview, controls]);
        }
        /*if let Some(s) = to_remove {
            file.slides.remove(s);
        } TODO */
        let add_slide = button("Add slide").on_press(Message::AddSlide);
        column![slide_list, add_slide].into()
    } else {
        panic!("No file")
    }
}

fn add_slide(slides: &mut Vec<Slide>) {
    slides.push(Slide::new(String::from("Add text here")));
}

fn create_skin() -> Skin {
    let window_style = root_ui()
        .style_builder()
        .color(BACKGROUND)
        .color_inactive(BACKGROUND)
        .color_hovered(BACKGROUND)
        .color_selected(BACKGROUND)
        .color_selected_hovered(BACKGROUND)
        .font(font::FONT_DATA)
        .unwrap()
        .margin(RectOffset {
            left: MARGIN,
            right: MARGIN,
            bottom: MARGIN,
            top: MARGIN,
        })
        .build();
    let group_style = root_ui()
        .style_builder()
        .margin(RectOffset {
            left: MARGIN,
            right: MARGIN,
            bottom: MARGIN,
            top: MARGIN,
        })
        .font(font::FONT_DATA)
        .unwrap()
        .color(Color::from_rgba(34, 34, 34, 68))
        .color_hovered(Color::from_rgba(34, 153, 34, 68))
        .color_selected(Color::from_rgba(34, 34, 255, 255))
        .color_selected_hovered(Color::from_rgba(55, 55, 55, 68))
        .build();
    /*let scrollbar_style = root_ui()
        .style_builder()
        .margin(RectOffset {
            left: MARGIN,
            right: MARGIN,
            bottom: MARGIN,
            top: MARGIN,
        })
        .color(Color::from_rgba(34, 34, 34, 68))
        .color_hovered(Color::from_rgba(34, 153, 34, 68))
        .color_selected(Color::from_rgba(34, 34, 255, 255))
        .color_selected_hovered(Color::from_rgba(55, 55, 55, 68))
        .build();
    */
    let label_style = root_ui()
        .style_builder()
        .font(font::FONT_DATA)
        .unwrap()
        .font_size(18)
        .build();
    Skin {
        window_style,
        scroll_width: SCROLLBAR_WIDTH,
        editbox_style: label_style.clone(),
        label_style,
        group_style,
        margin: 2.,
        ..root_ui().default_skin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn select_slide() {
        let mut state = State::default();
        state.update(Message::SelectSlide(1));
        state.update(Message::SelectSlide(10));
        assert_eq!(state.gui_state.current_slide, 10);
    }

    #[test]
    fn increment_slide() {
        let mut state = State::default();
        state.update(Message::SelectSlide(0));
        state.update(Message::ChangeSlide(2));
        state.update(Message::ChangeSlide(-1));
        assert_eq!(state.gui_state.current_slide, 1);
    }

    #[test]
    fn out_of_bounds_slide() {
        let mut state = State::default();
        state.update(Message::SelectSlide(0));
        state.update(Message::ChangeSlide(-1));
        assert_eq!(state.gui_state.current_slide, 0);
    }
}
