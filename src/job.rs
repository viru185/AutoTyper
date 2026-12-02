//! A typing job: what to type, how, and the events it reports while running.

use std::{
    fmt,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use serde::{Deserialize, Serialize};

use crate::settings::Settings;

/// How characters are sent to the target window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Physical key presses (scan codes + Shift/AltGr), the way a real keyboard sends them.
    /// Works across RDP hops, VM consoles, KVMs and web gateways. Which key types which
    /// character depends on the *receiving* machine's keyboard layout: see [`ServerLayout`].
    /// The default.
    #[default]
    Scancode,
    /// Unicode packets: independent of keyboard layouts, but some targets ignore them
    /// (VM consoles, nested remote sessions).
    Unicode,
}

impl Mode {
    pub const ALL: [Mode; 2] = [Mode::Scancode, Mode::Unicode];

    pub fn label(self) -> &'static str {
        match self {
            Mode::Scancode => "Key presses",
            Mode::Unicode => "Unicode",
        }
    }

    pub fn parse(s: &str) -> Option<Mode> {
        match s.to_ascii_lowercase().as_str() {
            "unicode" | "u" => Some(Mode::Unicode),
            "scancode" | "scan" | "keys" | "s" => Some(Mode::Scancode),
            _ => None,
        }
    }
}

/// The keyboard layout of the machine that receives the key presses.
///
/// A key press is just "the key in this position"; the receiving machine decides which
/// character it means. If the server uses a different layout than this PC (e.g. UK here,
/// India/US on the server), keys must be chosen for the server's layout, or characters such
/// as `@`, `"`, `#`, `\` and `~` come out swapped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ServerLayout {
    /// The layout of the window being typed into, as this PC sees it.
    #[default]
    Local,
    /// US English; also "English (India)", whose letters, digits and symbols are the same.
    Us,
    /// United Kingdom.
    Uk,
}

impl ServerLayout {
    pub const ALL: [ServerLayout; 3] = [ServerLayout::Local, ServerLayout::Us, ServerLayout::Uk];

    pub fn label(self) -> &'static str {
        match self {
            ServerLayout::Local => "Same as this PC",
            ServerLayout::Us => "US / India",
            ServerLayout::Uk => "UK",
        }
    }

    pub fn parse(s: &str) -> Option<ServerLayout> {
        match s.to_ascii_lowercase().as_str() {
            "local" | "same" | "auto" => Some(ServerLayout::Local),
            "us" | "india" | "in" | "en-us" | "en-in" => Some(ServerLayout::Us),
            "uk" | "gb" | "en-gb" => Some(ServerLayout::Uk),
            _ => None,
        }
    }
}

/// Everything the typing engine needs to know, apart from the text itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub countdown: Duration,
    pub key_delay: Duration,
    pub mode: Mode,
    /// Only used with [`Mode::Scancode`].
    pub layout: ServerLayout,
    pub trim_trailing_newline: bool,
    pub press_enter: bool,
    pub abort_on_mouse_move: bool,
    pub abort_on_focus_change: bool,
}

impl Options {
    /// Options from the saved settings, with an explicit countdown.
    pub fn from_settings(s: &Settings, countdown_secs: u32) -> Self {
        Options {
            countdown: Duration::from_secs(u64::from(countdown_secs)),
            key_delay: Duration::from_millis(u64::from(s.key_delay_ms)),
            mode: s.mode,
            layout: s.server_layout,
            trim_trailing_newline: s.trim_trailing_newline,
            press_enter: s.press_enter,
            abort_on_mouse_move: s.abort_on_mouse_move,
            abort_on_focus_change: s.abort_on_focus_change,
        }
    }
}

/// Shared flag to stop a running job from another thread.
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Why typing stopped early.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbortReason {
    /// Stop button, window closed, or another instance asked us to stop.
    User,
    EscKey,
    MouseMoved,
    FocusChanged,
}

impl fmt::Display for AbortReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            AbortReason::User => "stopped",
            AbortReason::EscKey => "Esc pressed",
            AbortReason::MouseMoved => "mouse moved",
            AbortReason::FocusChanged => "another window got the focus",
        })
    }
}

/// How a job ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Done { typed: usize },
    Cancelled { reason: AbortReason, typed: usize },
    Failed(String),
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Outcome::Done { .. } => f.write_str("Done"),
            Outcome::Cancelled { reason, typed: 0 } => write!(f, "Cancelled: {reason}"),
            Outcome::Cancelled { reason, typed } => {
                write!(f, "Cancelled after {typed} keys: {reason}")
            }
            Outcome::Failed(msg) => write!(f, "Failed: {msg}"),
        }
    }
}

/// Progress reported by a running job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobEvent {
    /// Seconds left before typing starts.
    Countdown(u32),
    /// Typing started; `total` keystrokes to go.
    Started {
        total: usize,
    },
    Progress {
        done: usize,
        total: usize,
    },
    Finished(Outcome),
}
