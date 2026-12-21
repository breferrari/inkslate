//! The inkslate host: where it is, and what it has for this reader.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use xpui_dessen::http::Request;
use xpui_dessen::{Error, files, system};

/// The longest description read, in bytes: the contract's limit.
const LONGEST: usize = 1024;
/// Room for the request's own text before the answer.
const REQUEST: usize = 512;

/// What the host answered a request for the screen.
pub enum Answer {
    /// The description.
    Screen(String),
    /// No description: the host has a picture, or nothing, for this reader.
    NoScreen,
}

/// Where the host is and how to ask it: the `dock` file in the app's folder,
/// this reader's address on the host on its first line
/// (`https://host/d/device`) and its pull token on the second.
pub struct Settings {
    address: Vec<u8>,
    bearer: Vec<u8>,
}

impl Settings {
    /// The settings, or `None` without a `dock` file that has an address.
    pub fn load() -> Option<Settings> {
        let mut text = [0u8; 512];
        let length = system::dsn_fs_read(&files::config("dock").ok()?, &mut text);
        let text = text.get(..usize::try_from(length).ok()?)?;
        let mut lines = text.split(|byte| *byte == b'\n').map(<[u8]>::trim_ascii);
        let address = lines.next().filter(|line| !line.is_empty())?;
        let mut bearer = b"Bearer ".to_vec();
        bearer.extend_from_slice(lines.next().unwrap_or_default());
        Some(Settings {
            address: address.strip_suffix(b"/").unwrap_or(address).to_vec(),
            bearer,
        })
    }

    fn address(&self, path: &[u8]) -> Vec<u8> {
        let mut address = self.address.clone();
        address.extend_from_slice(path);
        address
    }

    /// Asks the host for the screen.
    ///
    /// # Errors
    ///
    /// [`Error::Denied`] when the host refuses the token, and
    /// [`Error::Unavailable`] when it does not answer or answers anything
    /// but a description or "none".
    pub fn screen(&self) -> Result<Answer, Error> {
        if system::dsn_wifi_connect() < 0 {
            return Err(Error::Unavailable);
        }
        let address = self.address(b"/screen");
        let mut room = vec![0u8; REQUEST + LONGEST];
        let answer = Request::get(&address)
            .header("Authorization", &self.bearer)
            .send(&mut room)?;
        match answer.status {
            200 => String::from_utf8(answer.body.to_vec())
                .map(Answer::Screen)
                .map_err(|_| Error::Format),
            404 => Ok(Answer::NoScreen),
            401 | 403 => Err(Error::Denied),
            _ => Err(Error::Unavailable),
        }
    }

    /// Saves the host's frame for this reader to `path` on the card.
    ///
    /// # Errors
    ///
    /// As [`Request::save_to`] gives them.
    pub fn frame(&self, path: &[u8]) -> Result<(), Error> {
        let address = self.address(b"/frame.bmp");
        Request::get(&address)
            .header("Authorization", &self.bearer)
            .save_to(path)
            .map(drop)
    }
}

/// Whether the BMP at `path` holds one bit a pixel: its depth is at 28.
pub fn one_bit(path: &[u8]) -> bool {
    let mut depth = [0u8; 2];
    system::dsn_fs_read_at(path, 28, &mut depth) == 2 && depth == [1, 0]
}

/// The description kept on the card from the last time it was read.
pub fn kept() -> Option<String> {
    let path = files::cache("screen").ok()?;
    let mut text = vec![0u8; LONGEST];
    let length = usize::try_from(system::dsn_fs_read(&path, &mut text)).ok()?;
    text.truncate(length);
    String::from_utf8(text).ok().filter(|text| !text.is_empty())
}

/// Keeps `text` on the card for the next start.
pub fn keep(text: &str) {
    if let Ok(path) = files::cache("screen") {
        system::dsn_fs_write(&path, text.as_bytes());
    }
}
