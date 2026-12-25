use std::fmt::Display;
use std::io::IsTerminal;

/// Brand accent: #F46623.
const ACCENT: &str = "\x1b[38;2;244;102;35m";
const ACCENT_BOLD: &str = "\x1b[1;38;2;244;102;35m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const GREEN: &str = "\x1b[32m";
const RESET: &str = "\x1b[0m";

/// Terminal styling that never leaks ANSI codes into pipes or test output.
#[derive(Debug, Clone, Copy)]
pub struct Printer {
    color: bool,
}

impl Printer {
    pub fn new(no_color: bool) -> Self {
        let color =
            !no_color && std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal();
        Self { color }
    }

    fn paint(self, code: &str, text: impl Display) -> String {
        let text = text.to_string();
        if self.color {
            format!("{code}{text}{RESET}")
        } else {
            text
        }
    }

    pub fn accent(self, text: impl Display) -> String {
        self.paint(ACCENT, text)
    }

    pub fn accent_bold(self, text: impl Display) -> String {
        self.paint(ACCENT_BOLD, text)
    }

    pub fn bold(self, text: impl Display) -> String {
        self.paint(BOLD, text)
    }

    pub fn dim(self, text: impl Display) -> String {
        self.paint(DIM, text)
    }

    pub fn red(self, text: impl Display) -> String {
        self.paint(RED, text)
    }

    pub fn yellow(self, text: impl Display) -> String {
        self.paint(YELLOW, text)
    }

    pub fn green(self, text: impl Display) -> String {
        self.paint(GREEN, text)
    }

    pub fn sparkle(self) -> String {
        self.accent("✦")
    }
}
