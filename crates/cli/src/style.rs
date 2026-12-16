//! Marble and Ember (brand v3.2) terminal styling backed by `pickforge-cli-ui`.
//!
//! Under the default `--color auto`, styling applies only to interactive TTY
//! text output (non-TTY streams, `TERM=dumb`, and `NO_COLOR` stay plain).
//! `--color always` forces ANSI styling on text output; `--color never`,
//! hooks, JSON, and SARIF always receive plain text with zero ANSI escapes.

use clap::ValueEnum;
use pickforge_cli_ui::{ColorChoice as SharedColorChoice, Palette as SharedPalette, TerminalEnv};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub(crate) enum ColorChoice {
    #[default]
    Auto,
    Always,
    Never,
}

impl ColorChoice {
    pub(crate) fn to_shared(self) -> SharedColorChoice {
        match self {
            Self::Auto => SharedColorChoice::Auto,
            Self::Always => SharedColorChoice::Always,
            Self::Never => SharedColorChoice::Never,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Palette {
    inner: SharedPalette,
}

impl Palette {
    pub(crate) const PLAIN: Self = Self {
        inner: SharedPalette::PLAIN,
    };

    pub(crate) fn stdout(choice: ColorChoice) -> Self {
        Self {
            inner: TerminalEnv::detect_stdout(choice.to_shared()).palette(),
        }
    }

    pub(crate) fn stderr(choice: ColorChoice) -> Self {
        Self {
            inner: TerminalEnv::detect_stderr(choice.to_shared()).palette(),
        }
    }

    pub(crate) fn ember(self, text: &str) -> String {
        self.inner.ember(text)
    }

    pub(crate) fn marble(self, text: &str) -> String {
        self.inner.marble(text)
    }

    pub(crate) fn muted(self, text: &str) -> String {
        self.inner.muted(text)
    }

    pub(crate) fn label(self, label: &str) -> String {
        match label {
            "FAIL" => self.ember(label),
            "PASS" => self.marble(label),
            "WARN" | "UNVERIFIED" => self.muted(label),
            _ => label.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use pickforge_cli_ui::EnvSnapshot;

    use super::*;

    const EMBER: &str = "\x1b[1;38;2;255;122;26m";
    const MARBLE: &str = "\x1b[38;2;233;230;223m";
    const MUTED: &str = "\x1b[38;2;139;139;147m";
    const RESET: &str = "\x1b[0m";

    fn resolve(
        choice: ColorChoice,
        is_tty: bool,
        no_color: Option<&OsStr>,
        term: Option<&OsStr>,
    ) -> Palette {
        let env = TerminalEnv::from_parts(
            choice.to_shared(),
            is_tty,
            80,
            EnvSnapshot {
                no_color,
                term,
                ..Default::default()
            },
        );
        Palette {
            inner: env.palette(),
        }
    }

    #[test]
    fn auto_requires_tty_without_no_color_or_dumb_term() {
        let on = Palette {
            inner: SharedPalette::COLOR,
        };
        let off = Palette::PLAIN;
        assert_eq!(
            resolve(ColorChoice::Auto, true, None, Some(OsStr::new("xterm"))),
            on
        );
        assert_eq!(
            resolve(
                ColorChoice::Auto,
                true,
                Some(OsStr::new("")),
                Some(OsStr::new("xterm"))
            ),
            on
        );
        assert_eq!(
            resolve(ColorChoice::Auto, false, None, Some(OsStr::new("xterm"))),
            off
        );
        assert_eq!(
            resolve(
                ColorChoice::Auto,
                true,
                Some(OsStr::new("1")),
                Some(OsStr::new("xterm"))
            ),
            off
        );
        assert_eq!(
            resolve(ColorChoice::Auto, true, None, Some(OsStr::new("dumb"))),
            off
        );
        assert_eq!(
            resolve(
                ColorChoice::Always,
                false,
                Some(OsStr::new("1")),
                Some(OsStr::new("dumb"))
            ),
            on
        );
        assert_eq!(
            resolve(ColorChoice::Never, true, None, Some(OsStr::new("xterm"))),
            off
        );
    }

    #[test]
    fn palette_styles_marble_and_ember_tokens() {
        let on = Palette {
            inner: SharedPalette::COLOR,
        };
        assert_eq!(on.label("FAIL"), format!("{EMBER}FAIL{RESET}"));
        assert_eq!(on.label("PASS"), format!("{MARBLE}PASS{RESET}"));
        assert_eq!(on.label("WARN"), format!("{MUTED}WARN{RESET}"));
        assert_eq!(on.label("UNVERIFIED"), format!("{MUTED}UNVERIFIED{RESET}"));
        assert_eq!(on.label("OTHER"), "OTHER");
        assert_eq!(on.ember(""), "");
        assert_eq!(Palette::PLAIN.label("FAIL"), "FAIL");
        assert_eq!(Palette::PLAIN.marble("ok"), "ok");
        assert_eq!(Palette::PLAIN.muted("note"), "note");
    }
}
