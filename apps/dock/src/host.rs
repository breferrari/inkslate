//! The inkslate host: where it is, and what it has for this reader.
//!
//! A path takes 256 bytes of stack, and twice that while it is made. What
//! holds one stays out of line, or it is in the frame of a caller that goes on
//! to read a page.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use xpui::{Pen, Rect};
use xpui_dessen::http::Request;
use xpui_dessen::{Error, files, library, system};

use crate::page::Trust;

/// The longest description read, in bytes: the contract's limit.
const LONGEST: usize = 1024;
/// The most pages a deck holds, after the host's screen.
pub const DECK: u8 = 8;
/// Room for the request's own text before the answer.
const REQUEST: usize = 512;
/// The length of a page's last line: `tag`, 64 hex digits, and the line end.
const TAG_LINE: usize = 69;

/// What the host answered a request for the screen.
pub enum Answer {
    /// The description.
    Screen(String),
    /// No description: the host has a picture, or nothing, for this reader.
    NoScreen,
}

/// Where the host is and how to ask it: the `dock` file in the app's folder,
/// this reader's address on the host on its first line
/// (`https://host/d/device`), its pull token on the second, and on the third,
/// when its buttons are on, its action secret.
pub struct Settings {
    address: Vec<u8>,
    bearer: Vec<u8>,
    /// The key pages and presses are signed with. Empty without a secret.
    key: Vec<u8>,
}

impl Settings {
    /// The settings, or `None` without a `dock` file that has an address.
    #[inline(never)]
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
            key: lines.next().unwrap_or_default().to_vec(),
        })
    }

    fn address(&self, path: &[u8]) -> Vec<u8> {
        let mut address = self.address.clone();
        address.extend_from_slice(path);
        address
    }

    /// Sends a request for `path`, a POST when it has a body, and gives the
    /// status and the body of the answer. Connecting is also what puts a
    /// frame that is still owed on the panel: the request itself does not.
    #[inline(never)]
    fn send(&self, path: &[u8], body: &[u8]) -> Result<(u16, Result<String, Error>), Error> {
        if system::dsn_wifi_connect() < 0 {
            return Err(Error::Unavailable);
        }
        let address = self.address(path);
        let request = if body.is_empty() {
            Request::get(&address)
        } else {
            Request::post(&address).body(body)
        };
        let mut room = vec![0u8; REQUEST + LONGEST];
        let answer = request
            .header("Authorization", &self.bearer)
            .send(&mut room)?;
        let page = String::from_utf8(answer.body.to_vec()).map_err(|_| Error::Format);
        Ok((answer.status, page))
    }

    /// Asks the host for the screen.
    ///
    /// # Errors
    ///
    /// [`Error::Denied`] when the host refuses the token, and
    /// [`Error::Unavailable`] when it does not answer or answers anything
    /// but a description or "none".
    pub fn screen(&self) -> Result<Answer, Error> {
        let (status, page) = self.send(b"/screen", &[])?;
        match status {
            200 => page.map(Answer::Screen),
            404 => Ok(Answer::NoScreen),
            401 | 403 => Err(Error::Denied),
            _ => Err(Error::Unavailable),
        }
    }

    /// Checks the tag of a page and takes it off: `tag`, the page's last line.
    pub fn check(&self, page: &mut String) -> Trust {
        let failed = if self.key.is_empty() {
            Trust::Unchecked
        } else {
            Trust::Failed
        };
        let Some((body, tag)) = page.as_bytes().split_last_chunk::<TAG_LINE>() else {
            return failed;
        };
        if !tag.starts_with(b"tag ") || !body.ends_with(b"\n") {
            return failed;
        }
        let mut differs = self.key.is_empty();
        if !differs {
            for (ours, theirs) in sign(&self.key, body).iter().zip(&tag[4..]) {
                differs |= ours != theirs;
            }
        }
        page.truncate(page.len() - TAG_LINE);
        if differs { failed } else { Trust::Verified }
    }

    /// Sends a press of `action` on the page `page`, whose counter is
    /// `count`, and gives the page the host answers with, and whether it
    /// refused the press for it. The page is empty when the host has none to
    /// show.
    ///
    /// # Errors
    ///
    /// [`Error::Unavailable`] unless the host took the press or answered
    /// that the page is no longer the one to press.
    pub fn press(&self, page: &str, count: &str, action: &str) -> Result<(String, bool), Error> {
        let mut next = count.as_bytes().to_vec();
        for digit in next.iter_mut().rev() {
            if *digit != b'9' {
                *digit += 1;
                break;
            }
            *digit = b'0';
        }
        // Only nines give a number that starts with 0.
        if let Some(first) = next.first_mut().filter(|digit| **digit == b'0') {
            *first = b'1';
            next.push(b'0');
        }
        let mut body = Vec::with_capacity(160);
        for part in [
            b"press 1\npage ",
            page.as_bytes(),
            b"\naction ",
            action.as_bytes(),
            b"\ncount ",
            &next,
            b"\n",
        ] {
            body.extend_from_slice(part);
        }
        let mac = sign(&self.key, &body);
        body.extend_from_slice(b"mac ");
        body.extend_from_slice(&mac);
        body.push(b'\n');
        let (status, page) = self.send(b"/action", &body)?;
        match status {
            200 | 409 => Ok((page?, status == 409)),
            _ => Err(Error::Unavailable),
        }
    }

    /// Saves the host's picture for this reader to the card: the `whole` panel's,
    /// or else the page's. The one from before stays unless it comes whole.
    ///
    /// # Errors
    ///
    /// As [`Request::save_to`] gives them.
    #[inline(never)]
    pub fn picture(&self, whole: bool) -> Result<files::Path, Error> {
        let path = picture_path(whole)?;
        let what: &[u8] = if whole {
            b"/frame.bmp"
        } else {
            b"/frame.bmp?cover"
        };
        self.save(what, &path)?;
        Ok(path)
    }

    /// Saves the host's deck for this reader to the card. Unless it comes
    /// whole, the one from before stays.
    #[inline(never)]
    pub fn deck(&self) {
        if let Ok(path) = deck_path() {
            let _ = self.save(b"/screen?deck", &path);
        }
    }

    #[inline(never)]
    fn save(&self, what: &[u8], path: &[u8]) -> Result<(), Error> {
        let address = self.address(what);
        Request::get(&address)
            .header("Authorization", &self.bearer)
            .save_to(path)
            .map(drop)
    }
}

/// The SHA-256 of `data`.
fn sha(data: &[u8]) -> [u8; 32] {
    let mut digest = [0u8; 32];
    system::dsn_hash(2, data, &mut digest);
    digest
}

/// The HMAC-SHA256 of `message` under `key`, in lowercase hex. A key is at
/// most 64 bytes.
#[inline(never)]
fn sign(key: &[u8], message: &[u8]) -> Vec<u8> {
    let pad = |with: u8, message: &[u8]| {
        let mut block = vec![with; 64];
        for (slot, byte) in block.iter_mut().zip(key) {
            *slot ^= byte;
        }
        block.extend_from_slice(message);
        sha(&block)
    };
    let digest = pad(0x5c, &pad(0x36, message));
    let mut hex = Vec::with_capacity(64);
    for byte in digest {
        hex.push(b"0123456789abcdef"[usize::from(byte >> 4)]);
        hex.push(b"0123456789abcdef"[usize::from(byte & 15)]);
    }
    hex
}

/// Whether the BMP at `path` holds one bit a pixel: its depth is at 28.
pub fn one_bit(path: &[u8]) -> bool {
    let mut depth = [0u8; 2];
    system::dsn_fs_read_at(path, 28, &mut depth) == 2 && depth == [1, 0]
}

/// The description kept on the card from the last time it was read.
#[inline(never)]
pub fn kept() -> Option<String> {
    read_page(&files::cache("screen").ok()?, 0)
}

/// Draws a picture from the card in the middle of `bounds`.
#[inline(never)]
pub fn draw(pen: &Pen, whole: bool, bounds: Rect) {
    if let Ok(path) = picture_path(whole) {
        library::draw_image(pen, &path, bounds);
    }
}

/// Whether the page's picture on the card is the one with this identity, which
/// the file has at 6.
#[inline(never)]
pub fn has_cover(id: &[u8]) -> bool {
    let mut held = [0u8; 4];
    picture_path(false).is_ok_and(|path| system::dsn_fs_read_at(&path, 6, &mut held) == 4)
        && held == id
}

/// Where a picture from the host is kept on the card.
#[inline(never)]
fn picture_path(whole: bool) -> Result<files::Path, Error> {
    files::cache(if whole { "frame.bmp" } else { "cover.bmp" })
}

fn deck_path() -> Result<files::Path, Error> {
    files::cache("deck")
}

/// Whether the deck on the card has a page: each takes [`LONGEST`] bytes.
#[inline(never)]
pub fn has_deck() -> bool {
    let end = LONGEST as u32 - 1;
    deck_path().is_ok_and(|path| system::dsn_fs_read_at(&path, end, &mut [0]) == 1)
}

/// The page of the deck on the card at `place`, counted from 1, as the host
/// served it.
#[inline(never)]
pub fn deck_page(place: u8) -> Option<String> {
    let at = u32::from(place.checked_sub(1)?) * LONGEST as u32;
    read_page(&deck_path().ok()?, at)
}

/// The page `at` bytes into the file at `path`, without the line ends that
/// fill it.
#[inline(never)]
fn read_page(path: &[u8], at: u32) -> Option<String> {
    let mut text = vec![0u8; LONGEST];
    let length = usize::try_from(system::dsn_fs_read_at(path, at, &mut text)).ok()?;
    text.truncate(length);
    while text.ends_with(b"\n\n") {
        text.pop();
    }
    String::from_utf8(text).ok().filter(|text| !text.is_empty())
}

/// Keeps `text` on the card for the next start.
#[inline(never)]
pub fn keep(text: &str) {
    if let Ok(path) = files::cache("screen") {
        system::dsn_fs_write(&path, text.as_bytes());
    }
}
