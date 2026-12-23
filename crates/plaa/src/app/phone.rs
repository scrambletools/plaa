//! The page phones send files from, while Settings have it on: plaa
//! serves it as it runs, and plays each file as it arrives.

use iced::Task;
use iced::widget::qr_code;
use scramble_media::Source;
use scramble_ui::scheme::Scheme;

use super::{Content, Message, Plaa};
use crate::External;
use crate::phone::{Event, Folders, Look, Server, Status};

impl Plaa {
    /// Starts or stops the page as Settings say, and gives a running one
    /// the folders and key they hold now.
    pub(crate) fn apply_phone(&mut self) {
        if !self.settings.phone_sending {
            self.phone = None;
            self.phone_error = None;
            self.phone_code = None;
            self.phone_status = None;
            return;
        }
        if self.settings.phone_key.is_empty() {
            self.settings.phone_key = crate::phone::new_key();
            self.save_settings();
        }
        let folders = Folders {
            video: self.settings.video_recordings.clone(),
            sound: self.settings.sound_recordings.clone(),
        };
        if self.phone.is_none() {
            let port = self.settings.phone_port;
            let started = plaa_store::paths::state_dir()
                .ok_or_else(|| String::from("no folder for plaa's state"))
                .and_then(|dir| {
                    Server::start(
                        port,
                        self.settings.phone_key.clone(),
                        folders.clone(),
                        &dir.join("phone-certificate"),
                        |event| crate::post(External::Phone(event)),
                    )
                });
            match started {
                Ok(server) => {
                    self.phone = Some(server);
                    self.phone_error = None;
                    self.phone_blocked = crate::phone::firewall_blocks(port);
                }
                Err(reason) => {
                    self.phone_error = Some(reason);
                    self.phone_code = None;
                    return;
                }
            }
        }
        if let Some(server) = &self.phone {
            server.set_folders(folders);
            server.set_key(&self.settings.phone_key);
            self.phone_code = server
                .addresses()
                .first()
                .and_then(|address| qr_code::Data::new(address).ok());
        }
        self.phone_look();
    }

    /// Gives the page the colors plaa shows now, so it looks as plaa does.
    pub(crate) fn phone_look(&self) {
        if let Some(server) = &self.phone {
            server.set_look(Look::of(&Scheme::of(&self.theme)));
        }
    }

    /// A new key for the page's address, so the old one stops working.
    pub(crate) fn phone_new_address(&mut self) {
        self.settings.phone_key = crate::phone::new_key();
        self.apply_phone();
    }

    /// The page's addresses while it runs, by number first.
    pub(crate) fn phone_addresses(&self) -> Vec<String> {
        self.phone
            .as_ref()
            .map(Server::addresses)
            .unwrap_or_default()
    }

    /// What the page told: Settings show a file's progress, and a file
    /// that came whole plays, after the first of those sent with it where
    /// that one's window still has it.
    pub(super) fn phone_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Receiving {
                name,
                received,
                size,
            } => {
                let percent = (received.saturating_mul(100) / size.max(1)).min(100) as u8;
                self.phone_status = Some(Status::Receiving { name, percent });
                Task::none()
            }
            Event::Incomplete { name } => {
                self.phone_status = Some(Status::Incomplete(name));
                Task::none()
            }
            Event::Received { path, batch } => {
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.phone_status = Some(Status::Received(name));
                let path = plaa_store::paths::canonical(&path);
                if let Some((sent_with, first)) = &self.phone_batch
                    && !batch.is_empty()
                    && *sent_with == batch
                {
                    let first = Source::File(first.clone());
                    for window in self.windows.values_mut() {
                        if let Content::Player(player) = &mut window.content
                            && player.playlist.items().contains(&first)
                        {
                            player.playlist.push(Source::File(path));
                            return Task::none();
                        }
                    }
                }
                self.phone_batch = Some((batch, path.clone()));
                let start = self.lone_start();
                self.open_sources(vec![Source::File(path)], start)
            }
        }
    }
}
