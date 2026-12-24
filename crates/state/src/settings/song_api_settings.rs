//! Settings for the local Song API listener.

use gpui::Context;
use serde::{Deserialize, Serialize};

use super::AppSettings;

/// The [song_api] table in settings.toml.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct SongApiSettings {
    host: String,
    port: u16,
    token: String,
    auto_start: bool,
    share_artwork: bool,
}

impl Default for SongApiSettings {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_owned(),
            port: 8750,
            token: String::new(),
            auto_start: false,
            share_artwork: false,
        }
    }
}

impl AppSettings {
    pub fn song_api_host(&self) -> &str {
        &self.values.song_api.host
    }

    pub fn song_api_port(&self) -> u16 {
        self.values.song_api.port
    }

    pub fn song_api_token(&self) -> &str {
        &self.values.song_api.token
    }

    pub fn song_api_auto_start(&self) -> bool {
        self.values.song_api.auto_start
    }

    pub fn song_api_share_artwork(&self) -> bool {
        self.values.song_api.share_artwork
    }

    pub fn set_song_api_config(
        &mut self,
        host: String,
        port: u16,
        token: String,
        cx: &mut Context<Self>,
    ) {
        if self.values.song_api.host == host
            && self.values.song_api.port == port
            && self.values.song_api.token == token
        {
            return;
        }
        self.values.song_api.host = host;
        self.values.song_api.port = port;
        self.values.song_api.token = token;
        self.schedule_save(cx);
    }

    pub fn set_song_api_auto_start(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.values.song_api.auto_start == enabled {
            return;
        }
        self.values.song_api.auto_start = enabled;
        self.schedule_save(cx);
    }

    pub fn set_song_api_share_artwork(&mut self, enabled: bool, cx: &mut Context<Self>) {
        if self.values.song_api.share_artwork == enabled {
            return;
        }
        self.values.song_api.share_artwork = enabled;
        self.schedule_save(cx);
    }
}
