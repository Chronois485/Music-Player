use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

use iced::widget::{Column, button, column, container, row, scrollable, slider, space, text};
use iced::{Alignment, Background, Border, Center, Color, Fill, Length, Task, Theme};
use lucide_icons::LUCIDE_FONT_BYTES;
use lucide_icons::iced::{
    icon_arrow_down, icon_arrow_up, icon_folder, icon_pause, icon_play, icon_plus, icon_repeat,
    icon_repeat_1, icon_repeat_off, icon_shuffle, icon_skip_back, icon_skip_forward, icon_trash,
    icon_volume_2,
};
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};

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
    player: Player,
    _device_sink: MixerDeviceSink,
    shuffle_seed: u64,
}

impl App {
    fn new() -> Self {
        let sink_handle = DeviceSinkBuilder::open_default_sink().unwrap();
        let player = Player::connect_new(sink_handle.mixer());
        player.pause();

        App {
            current_song: 0,
            current_volume: 100,
            playlist: vec![],
            song_playing: false,
            repeat_type: RepeatType::None,
            player,
            _device_sink: sink_handle,
            shuffle_seed: 0x9E37_79B9_7F4A_7C15,
        }
    }

    fn next_shuffle_index(&mut self) -> usize {
        if self.playlist.len() <= 1 {
            return 0;
        }
        // Простий детермінований LCG без додаткових залежностей
        self.shuffle_seed = self
            .shuffle_seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1);
        let mut idx = (self.shuffle_seed as usize) % self.playlist.len();
        if idx == self.current_song {
            idx = (idx + 1) % self.playlist.len();
        }
        idx
    }

    fn load_and_play(&mut self, index: usize, autoplay: bool) {
        let Some(path) = self.playlist.get(index).cloned() else {
            self.player.stop();
            self.song_playing = false;
            return;
        };

        self.current_song = index;
        self.player.clear();

        match File::open(&path) {
            Ok(file) => match Decoder::new(BufReader::new(file)) {
                Ok(source) => {
                    self.player.append(source);
                    self.player.set_volume(self.current_volume as f32 / 100.0);
                    if autoplay {
                        self.player.play();
                        self.song_playing = true;
                    } else {
                        self.player.pause();
                        self.song_playing = false;
                    }
                }
                Err(err) => {
                    eprintln!("Failed to decode {:?}: {err}", path);
                    self.song_playing = false;
                }
            },
            Err(err) => {
                eprintln!("Failed to open {:?}: {err}", path);
                self.song_playing = false;
            }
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
                let was_empty = self.playlist.is_empty();
                self.playlist.push(song_path);
                if was_empty {
                    self.load_and_play(0, self.song_playing);
                }
            }
            Message::AddToPlaylist(None) => {}
            Message::VolumeSliderChange(value) => {
                self.current_volume = value;
                self.player.set_volume(value as f32 / 100.0);
            }
            Message::AddFolderToPlaylist(songs) => {
                if songs.is_empty() {
                    return Task::none();
                }
                let was_empty = self.playlist.is_empty();
                self.playlist.extend(songs);
                if was_empty {
                    self.load_and_play(0, self.song_playing);
                }
            }
            Message::MoveSongUp(idx) => {
                if idx > 0 && idx < self.playlist.len() {
                    self.playlist.swap(idx, idx - 1);
                    if self.current_song == idx {
                        self.current_song = idx - 1;
                    } else if self.current_song == idx - 1 {
                        self.current_song = idx;
                    }
                }
            }
            Message::MoveSongDown(idx) => {
                if idx + 1 < self.playlist.len() {
                    self.playlist.swap(idx, idx + 1);
                    if self.current_song == idx {
                        self.current_song = idx + 1;
                    } else if self.current_song == idx + 1 {
                        self.current_song = idx;
                    }
                }
            }
            Message::NextSong => {
                if self.playlist.is_empty() {
                    return Task::none();
                }
                let next_idx = match self.repeat_type {
                    RepeatType::Song => self.current_song,
                    RepeatType::Shufle => self.next_shuffle_index(),
                    RepeatType::Playlist => (self.current_song + 1) % self.playlist.len(),
                    RepeatType::None => {
                        if self.current_song + 1 < self.playlist.len() {
                            self.current_song + 1
                        } else {
                            self.player.stop();
                            self.song_playing = false;
                            return Task::none();
                        }
                    }
                };
                self.load_and_play(next_idx, true);
            }
            Message::PauseSong => {
                if self.playlist.is_empty() {
                    return Task::none();
                }
                if self.player.empty() {
                    self.load_and_play(self.current_song, true);
                } else if self.song_playing {
                    self.player.pause();
                    self.song_playing = false;
                } else {
                    self.player.play();
                    self.song_playing = true;
                }
            }
            Message::PreviousSong => {
                if self.playlist.is_empty() {
                    return Task::none();
                }
                let prev_idx = match self.repeat_type {
                    RepeatType::Song => self.current_song,
                    RepeatType::Shufle => self.next_shuffle_index(),
                    RepeatType::Playlist | RepeatType::None => {
                        if self.current_song > 0 {
                            self.current_song - 1
                        } else {
                            self.playlist.len() - 1
                        }
                    }
                };
                self.load_and_play(prev_idx, true);
            }
            Message::RemoveFromPlaylist(index) => {
                if index >= self.playlist.len() {
                    return Task::none();
                }
                let removing_current = index == self.current_song;
                self.playlist.remove(index);

                if self.playlist.is_empty() {
                    self.current_song = 0;
                    self.player.stop();
                    self.song_playing = false;
                } else if removing_current {
                    let next_idx = index.min(self.playlist.len() - 1);
                    self.load_and_play(next_idx, self.song_playing);
                } else if index < self.current_song {
                    self.current_song -= 1;
                }
            }
            Message::SongChosen(index) => {
                if index < self.playlist.len() {
                    self.load_and_play(index, true);
                }
            }
            Message::ChangeRepeatType(r_type) => {
                self.repeat_type = r_type;
            }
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
            let label = title
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Unknown")
                .to_string();

            let item = row![
                button(row![text(label).width(Length::Fill)].padding(8))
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

            let wrapped = container(item)
                .width(Length::Fill)
                .style(move |theme: &Theme| container::Style {
                    background: is_selected
                        .then(|| Background::Color(theme.extended_palette().primary.weak.color)),
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: 6.0.into(),
                    },
                    ..Default::default()
                });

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
            slider(0..=100, self.current_volume, Message::VolumeSliderChange).width(50),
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
