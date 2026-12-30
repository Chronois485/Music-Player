use std::path::PathBuf;

use iced::widget::{Column, button, column, container, row, scrollable, slider, space, text};
use iced::{Alignment, Background, Border, Center, Color, Fill, Length, Task, Theme};
// use rodio::{Decoder, MixerDeviceSink, source::Source};

const VOLUME_STEP: u8 = 5;
const AUDIO_EXTENSIONS: &[&str] = &["mp3", "wav", "flac", "ogg", "m4a", "aac"];

fn main() -> iced::Result {
    iced::run(App::update, App::view)
}

#[derive(Debug, Clone)]
enum Message {
    SongChosen(usize),
    OpenFilePicker,
    OpenFolderPicker,
    AddToPlaylist(Option<PathBuf>),
    AddFolderToPlaylist(Vec<PathBuf>),
    RemoveFromPlaylist(usize),
    MoveSong(usize, usize),
    PauseSong,
    NextSong,
    PreviousSong,
    VolumeUp,
    VolumeDown,
    VolumeSliderChange(u8),
}

struct App {
    current_song: usize,
    current_volume: u8,
    playlist: Vec<PathBuf>,
    song_playing: bool,
}

impl App {
    fn new() -> Self {
        App {
            current_song: 0,
            current_volume: 100,
            playlist: vec![],
            song_playing: false,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenFilePicker => {
                return Task::perform(pick_audio_file(), Message::AddToPlaylist);
            }
            Message::OpenFolderPicker => {
                return Task::perform(pick_audio_folder(), Message::AddFolderToPlaylist);
            }
            Message::AddToPlaylist(Some(song_path)) => {
                self.playlist.push(song_path);
            }
            Message::AddToPlaylist(None) => {}
            Message::VolumeSliderChange(value) => {
                self.current_volume = value;
            }
            Message::AddFolderToPlaylist(songs) => {
                self.playlist.extend(songs);
            }
            Message::MoveSong(from, to) => {
                self.playlist.swap(from, to);
            }
            Message::NextSong => {
                if !self.playlist.is_empty() {
                    self.current_song = (self.current_song + 1) % self.playlist.len();
                }
            }
            Message::PauseSong => self.song_playing = !self.song_playing,
            Message::PreviousSong => {
                if !self.playlist.is_empty() {
                    self.current_song = if self.current_song != 0 {
                        self.current_song - 1
                    } else {
                        self.playlist.len() - 1
                    };
                }
            }
            Message::RemoveFromPlaylist(index) => {
                let _ = self.playlist.remove(index);
            }
            Message::SongChosen(index) => self.current_song = index,
            Message::VolumeDown => {
                self.current_volume = self.current_volume.saturating_sub(VOLUME_STEP)
            }
            Message::VolumeUp => self.current_volume = (self.current_volume + VOLUME_STEP).min(100),
        }

        Task::none()
    }

    fn view(&self) -> Column<'_, Message> {
        let mut list = column![].spacing(4);

        let top_bar_row = row![
            text("Music Player").width(120).size(20),
            button("Add song").on_press(Message::OpenFilePicker),
            button("Add folder").on_press(Message::OpenFolderPicker)
        ]
        .width(Fill)
        .spacing(10)
        .padding(10);

        let top_bar = container(top_bar_row).style(|theme: &Theme| container::Style {
            background: Some(Background::Color(
                theme.extended_palette().background.weak.color,
            )),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        });

        for (idx, title) in self.playlist.iter().enumerate() {
            let is_selected = self.current_song == idx;

            let item = button(
                row![
                    text(
                        title
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("Unknown")
                            .to_string()
                    )
                    .width(Length::Fill)
                ]
                .padding(8),
            )
            .width(Length::Fill)
            .on_press(Message::SongChosen(idx));

            let wrapped = if is_selected {
                container(item).width(Length::Fill)
            } else {
                container(item).width(Length::Fill)
            };

            list = list.push(wrapped);
        }

        let playlist_wiget = scrollable(list).height(Length::Fill);

        let footer_row = row![
            button("|<").on_press(Message::PreviousSong),
            button("Play").on_press(Message::PauseSong),
            button(">|").on_press(Message::NextSong),
            space::horizontal(),
            text("volume"),
            slider(0..=100, self.current_volume, Message::VolumeSliderChange,).width(50),
            button("Repeat"),
            button("Shufle")
        ]
        .width(Fill)
        .spacing(10)
        .padding(10)
        .align_y(Alignment::Center);

        let footer = container(footer_row).style(|theme: &Theme| container::Style {
            background: Some(Background::Color(
                theme.extended_palette().background.weak.color,
            )),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        });

        column![top_bar, playlist_wiget, footer]
            .width(Fill)
            .align_x(Center)
            .spacing(20)
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

async fn pick_audio_file() -> Option<PathBuf> {
    rfd::AsyncFileDialog::new()
        .set_title("Select a song")
        .add_filter("Audio", AUDIO_EXTENSIONS)
        .pick_file()
        .await
        .map(|handle| handle.path().to_path_buf())
}

async fn pick_audio_folder() -> Vec<PathBuf> {
    let Some(folder) = rfd::AsyncFileDialog::new()
        .set_title("Select a music folder")
        .pick_folder()
        .await
    else {
        return Vec::new();
    };

    let mut songs = Vec::new();
    if let Ok(entries) = std::fs::read_dir(folder.path()) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && let Some(ext) = path.extension().and_then(|e| e.to_str())
                && AUDIO_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str())
            {
                songs.push(path);
            }
        }
    }

    songs.sort();
    songs
}
