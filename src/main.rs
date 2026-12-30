use iced::Alignment;

use iced::widget::{Column, column, text};

pub fn main() -> iced::Result {
    iced::run(App::update, App::view)
}

#[derive(Default)]
struct App {}

#[derive(Debug, Clone)]
enum Message {}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            _ => (),
        }
    }

    fn view(&self) -> Column<'_, Message> {
        column![text("Music player"),]
            .padding(20)
            .spacing(10)
            .align_x(Alignment::Center)
    }
}
