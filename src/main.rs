use std::path::PathBuf;

use iced::widget::{Column, button, column, container, row, scrollable, slider, space, text};
use iced::{Alignment, Background, Border, Center, Color, Fill, Length, Task, Theme};
use lucide_icons::LUCIDE_FONT_BYTES;
use lucide_icons::iced::{
    icon_arrow_down, icon_arrow_up, icon_folder, icon_pause, icon_play, icon_plus, icon_repeat,
    icon_repeat_1, icon_repeat_off, icon_shuffle, icon_skip_back, icon_skip_forward, icon_trash,
    icon_volume_2,
};
// use rodio::{Decoder, MixerDeviceSink, source::Source};

const AUDIO_EXTENSIONS: &[&str] = &["mp3", "wav", "flac", "ogg", "m4a", "aac"];

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .font(LUCIDE_FONT_BYTES)
        .title("Music Player")
        .run()
}

#[derive(Debug, Clone)]
enum Message {
    SongChosen(usize),
    OpenFilePicker,
    OpenFolderPicker,
    AddToPlaylist(Option<PathBuf>),
    AddFolderToPlaylist(Vec<PathBuf>),
    RemoveFromPlaylist(usize),
    MoveSongUp(usize),
    MoveSongDown(usize),
    PauseSong,
    NextSong,
    PreviousSong,
    VolumeSliderChange(u8),
    ChangeRepeatType(RepeatType),
}

#[derive(Debug, Clone, PartialEq)]
enum RepeatType {
    Playlist,
    Song,
    Shufle,
    None,
}

struct App {
    current_song: usize,
    current_volume: u8,
    playlist: Vec<PathBuf>,
    song_playing: bool,
    repeat_type: RepeatType,
}

impl App {
    fn new() -> Self {
        App {
            current_song: 0,
            current_volume: 100,
            playlist: vec![],
            song_playing: false,
            repeat_type: RepeatType::None,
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
            Message::MoveSongUp(idx) => {
                if idx != 0 {
                    self.playlist.swap(idx, idx - 1);
                }
            }
            Message::MoveSongDown(idx) => {
                if idx < self.playlist.len() - 1 {
                    self.playlist.swap(idx, idx + 1);
                }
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
            Message::ChangeRepeatType(r_type) => self.repeat_type = r_type,
        }

        Task::none()
    }

    fn view(&self) -> Column<'_, Message> {
        let mut list = column![].spacing(4);

        let top_bar_row = row![
            text("Music Player").width(120).size(20),
            button(icon_plus()).on_press(Message::OpenFilePicker),
            button(icon_folder()).on_press(Message::OpenFolderPicker)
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

            let item = row![
                button(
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
                .on_press(Message::SongChosen(idx)),
                column![
                    button(
                        icon_arrow_up()
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center)
                            .height(Fill)
                            .width(Fill)
                    )
                    .width(50)
                    .height(Fill)
                    .on_press(Message::MoveSongUp(idx)),
                    button(
                        icon_arrow_down()
                            .align_x(Alignment::Center)
                            .align_y(Alignment::Center)
                            .height(Fill)
                            .width(Fill)
                    )
                    .width(50)
                    .height(Fill)
                    .on_press(Message::MoveSongDown(idx))
                ]
                .spacing(8)
                .height(50),
                button(
                    icon_trash()
                        .align_x(Alignment::Center)
                        .align_y(Alignment::Center)
                        .height(Fill)
                        .width(Fill)
                )
                .width(50)
                .height(Fill)
                .on_press(Message::RemoveFromPlaylist(idx))
            ]
            .spacing(8);

            let wrapped = if is_selected {
                container(item).width(Length::Fill)
            } else {
                container(item).width(Length::Fill)
            };

            list = list.push(wrapped);
        }

        let playlist_wiget = scrollable(list).height(Length::Fill).spacing(10);

        let footer_row = row![
            button(icon_skip_back()).on_press(Message::PreviousSong),
            button(if self.song_playing {
                icon_pause()
            } else {
                icon_play()
            })
            .on_press(Message::PauseSong),
            button(icon_skip_forward()).on_press(Message::NextSong),
            space::horizontal(),
            icon_volume_2(),
            slider(0..=100, self.current_volume, Message::VolumeSliderChange,).width(50),
            button(match self.repeat_type {
                RepeatType::Playlist => icon_repeat(),
                RepeatType::Song => icon_repeat_1(),
                _ => icon_repeat_off(),
            })
            .on_press(Message::ChangeRepeatType(match self.repeat_type {
                RepeatType::None | RepeatType::Shufle => RepeatType::Playlist,
                RepeatType::Playlist => RepeatType::Song,
                RepeatType::Song => RepeatType::None,
            })),
            button(
                icon_shuffle().color(if self.repeat_type == RepeatType::Shufle {
                    Color::from_rgb(0.11, 0.73, 0.33)
                } else {
                    Color::from_rgb(0.5, 0.5, 0.5)
                })
            )
            .on_press(Message::ChangeRepeatType(match self.repeat_type {
                RepeatType::None | RepeatType::Playlist | RepeatType::Song => RepeatType::Shufle,
                RepeatType::Shufle => RepeatType::None,
            })),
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
