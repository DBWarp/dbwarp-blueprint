//! Embedded DBWarp Blueprint terminal logo.
//!
//! The drawn DBWarp Blueprint lockup from
//! `assets/ascii/blueprint-{wide,stacked}.{txt,ans}`, chosen by terminal width.
//! Every `--banner-mode` value remains accepted for command compatibility and
//! draws the same lockup.

use crate::terminal_style::{self, OutputStream};
use std::sync::atomic::{AtomicBool, Ordering};

static COLUMNS_ENV_READ: AtomicBool = AtomicBool::new(false);

const TAG1: &str = "Global Data";
const SEP: &str = "·";
const TAG2: &str = "Local Speeds";
const WIDE_PLAIN: &str = include_str!("../assets/ascii/blueprint-wide.txt");
const WIDE_ANSI: &str = include_str!("../assets/ascii/blueprint-wide.ans");
const STACKED_PLAIN: &str = include_str!("../assets/ascii/blueprint-stacked.txt");
const STACKED_ANSI: &str = include_str!("../assets/ascii/blueprint-stacked.ans");
// Use the one-line lockup from 90 columns, DBWarp stacked over Blueprint from
// 48, and the name as one line of text below that so the drawings fit.
const WIDE_MIN_COLS: usize = 90;
const STACKED_MIN_COLS: usize = 48;
const NAME: &str = "DBWarp Blueprint";
// Brand palette: DB in ice, Warp in teal, Blueprint and its tagline accent in Sky.
const ICE: &str = "\x1b[38;2;231;236;243m";
const TEAL: &str = "\x1b[38;2;45;212;191m";
const SKY: &str = "\x1b[38;2;56;189;248m";
const GREY: &str = "\x1b[38;2;127;130;134m";
const RESET: &str = "\x1b[0m";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Lockup only (version).
    Lockup,
    /// Lockup plus the official tagline (help / --banner).
    Help,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dialect {
    #[default]
    Auto,
    Half,
    Blocks,
    Ascii,
    Braille,
}

impl Dialect {
    pub fn parse_name(raw: &str) -> Option<Self> {
        match raw {
            "auto" => Some(Self::Auto),
            "half" => Some(Self::Half),
            "blocks" => Some(Self::Blocks),
            "ascii" => Some(Self::Ascii),
            "braille" => Some(Self::Braille),
            _ => None,
        }
    }
}

pub fn dialect_from_args(args: &[String]) -> Dialect {
    let mut iter = args.iter().skip(1);
    while let Some(argument) = iter.next() {
        if argument == "--" {
            break;
        }
        let value = if let Some(value) = argument.strip_prefix("--banner-mode=") {
            Some(value)
        } else if argument == "--banner-mode" {
            iter.next().map(String::as_str)
        } else {
            None
        };
        if let Some(value) = value.and_then(Dialect::parse_name) {
            return value;
        }
    }
    Dialect::Auto
}

pub fn render(kind: Kind, stream: OutputStream, dialect: Dialect) -> String {
    render_with(
        kind,
        terminal_style::enabled(stream),
        dialect,
        terminal_cols(),
    )
}

pub fn render_with(kind: Kind, color: bool, _dialect: Dialect, cols: usize) -> String {
    render_hand(kind, color, cols)
}

fn render_hand(kind: Kind, color: bool, cols: usize) -> String {
    let drawn = if cols >= WIDE_MIN_COLS {
        Some((WIDE_PLAIN, WIDE_ANSI))
    } else if cols >= STACKED_MIN_COLS {
        Some((STACKED_PLAIN, STACKED_ANSI))
    } else {
        None
    };
    let tagline_width = format!("{TAG1} {SEP} {TAG2}").chars().count();
    let include_tagline = kind == Kind::Help && (drawn.is_some() || cols >= tagline_width);
    let (mut body, width) = match drawn {
        Some((plain, ansi)) => {
            let art = if color { ansi } else { plain };
            (art.trim_end().to_string(), visible_width(plain))
        }
        None if include_tagline => {
            let name_width = NAME.chars().count();
            let pad = " ".repeat(tagline_width.saturating_sub(name_width) / 2);
            (format!("{pad}{}", name_line(color)), tagline_width)
        }
        None => (name_line(color), NAME.chars().count()),
    };
    if include_tagline {
        body.push('\n');
        if drawn.is_some() {
            body.push('\n');
        }
        body.push_str(&blueprint_tagline(width, color));
    }
    body.push('\n');
    body.push('\n');
    center_art(&body, cols, width)
}

fn name_line(color: bool) -> String {
    if color {
        format!("\x1b[1;3m{ICE}DB{TEAL}Warp{RESET} \x1b[1m{SKY}Blueprint{RESET}")
    } else {
        NAME.to_string()
    }
}

fn blueprint_tagline(width: usize, color: bool) -> String {
    let text = format!("{TAG1} {SEP} {TAG2}");
    let pad = " ".repeat(width.saturating_sub(text.chars().count()) / 2);
    if color {
        format!("{pad}{ICE}{TAG1} {GREY}{SEP}{SKY} {TAG2}{RESET}")
    } else {
        format!("{pad}{text}")
    }
}

fn center_art(art: &str, cols: usize, width: usize) -> String {
    let pad = cols.saturating_sub(width) / 2;
    if pad == 0 {
        return if art.ends_with('\n') {
            art.to_string()
        } else {
            format!("{art}\n")
        };
    }
    let prefix = " ".repeat(pad);
    let mut out = String::new();
    for line in art.lines() {
        if line.is_empty() {
            out.push('\n');
        } else {
            out.push_str(&prefix);
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn visible_width(plain: &str) -> usize {
    plain
        .lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0)
}

fn terminal_cols() -> usize {
    COLUMNS_ENV_READ.store(true, Ordering::Release);
    if let Ok(value) = std::env::var("COLUMNS") {
        if let Ok(n) = value.parse::<usize>() {
            return n.max(40);
        }
    }
    stdout_cols().unwrap_or(80)
}

pub fn env_vars_read() -> Vec<&'static str> {
    COLUMNS_ENV_READ
        .load(Ordering::Acquire)
        .then_some("COLUMNS")
        .into_iter()
        .collect()
}

#[cfg(unix)]
fn stdout_cols() -> Option<usize> {
    use std::io::IsTerminal;
    if !std::io::stdout().is_terminal() {
        return None;
    }
    #[repr(C)]
    struct WinSize {
        row: u16,
        col: u16,
        xpixel: u16,
        ypixel: u16,
    }
    #[cfg(target_os = "macos")]
    const TIOCGWINSZ: usize = 0x4008_7468;
    #[cfg(not(target_os = "macos"))]
    const TIOCGWINSZ: usize = 0x5413;

    extern "C" {
        fn ioctl(fd: i32, request: usize, argp: *mut WinSize) -> i32;
    }
    use std::os::fd::AsRawFd;
    let mut size = WinSize {
        row: 0,
        col: 0,
        xpixel: 0,
        ypixel: 0,
    };
    let ok = unsafe { ioctl(std::io::stdout().as_raw_fd(), TIOCGWINSZ, &mut size) == 0 };
    if ok && size.col > 0 {
        Some(size.col as usize)
    } else {
        None
    }
}

// The Windows console reports its visible window width directly; without it every
// Windows terminal would be treated as 80 columns.
#[cfg(windows)]
fn stdout_cols() -> Option<usize> {
    use std::io::IsTerminal;
    use std::os::windows::io::AsRawHandle;
    if !std::io::stdout().is_terminal() {
        return None;
    }
    #[repr(C)]
    #[allow(dead_code)] // filled in by the console API
    struct Coord {
        x: i16,
        y: i16,
    }
    #[repr(C)]
    #[allow(dead_code)] // filled in by the console API
    struct SmallRect {
        left: i16,
        top: i16,
        right: i16,
        bottom: i16,
    }
    #[repr(C)]
    #[allow(dead_code)] // filled in by the console API
    struct ScreenBufferInfo {
        size: Coord,
        cursor: Coord,
        attributes: u16,
        window: SmallRect,
        maximum: Coord,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetConsoleScreenBufferInfo(
            console: *mut std::ffi::c_void,
            info: *mut ScreenBufferInfo,
        ) -> i32;
    }
    let mut info = ScreenBufferInfo {
        size: Coord { x: 0, y: 0 },
        cursor: Coord { x: 0, y: 0 },
        attributes: 0,
        window: SmallRect {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        },
        maximum: Coord { x: 0, y: 0 },
    };
    let handle = std::io::stdout().as_raw_handle();
    let ok = unsafe { GetConsoleScreenBufferInfo(handle, &mut info) != 0 };
    let cols = i32::from(info.window.right) - i32::from(info.window.left) + 1;
    if ok && cols > 0 {
        Some(cols as usize)
    } else {
        None
    }
}

#[cfg(not(any(unix, windows)))]
fn stdout_cols() -> Option<usize> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_banner_mode_draws_the_blueprint_lockup() {
        // Compatibility values stay accepted and draw the same lockup.
        let modes = [
            Dialect::Auto,
            Dialect::Ascii,
            Dialect::Half,
            Dialect::Blocks,
            Dialect::Braille,
        ];
        for cols in [40, 56, 80, 90, 120] {
            for color in [false, true] {
                for kind in [Kind::Lockup, Kind::Help] {
                    let expected = render_hand(kind, color, cols);
                    for dialect in modes {
                        assert_eq!(render_with(kind, color, dialect, cols), expected);
                    }
                }
            }
        }
    }

    #[test]
    fn ascii_plain_is_drawn_blueprint_lockup() {
        let art = render_with(Kind::Lockup, false, Dialect::Ascii, 80);
        assert!(art.contains("/ __ \\/ __ )"), "missing DBWarp:\n{art}");
        assert!(art.contains("| __ )| |_   _"), "missing Blueprint:\n{art}");
        assert!(
            !art.contains("\\\\"),
            "chevrons belong to the DBWarp banner:\n{art}"
        );
        assert!(!art.contains('\u{2580}'));
        assert!(!art.contains('\u{1b}'));
        assert!(!art.contains("Global Data"));
    }

    #[test]
    fn drawn_lockup_follows_the_terminal_width() {
        let rows = |art: &str| art.lines().filter(|line| !line.trim().is_empty()).count();
        let widest = |art: &str| art.lines().map(|line| line.chars().count()).max().unwrap();

        // One line from 90 columns, stacked from 48, the name as text below that.
        let wide = render_with(Kind::Lockup, false, Dialect::Auto, WIDE_MIN_COLS);
        assert_eq!(rows(&wide), 6, "{wide}");
        let stacked = render_with(Kind::Lockup, false, Dialect::Auto, WIDE_MIN_COLS - 1);
        assert_eq!(rows(&stacked), 12, "{stacked}");
        let stacked = render_with(Kind::Lockup, false, Dialect::Auto, STACKED_MIN_COLS);
        assert_eq!(rows(&stacked), 12, "{stacked}");
        let text = render_with(Kind::Lockup, false, Dialect::Auto, STACKED_MIN_COLS - 1);
        assert_eq!(text.trim(), NAME);
        let text = render_with(Kind::Help, false, Dialect::Auto, 20);
        assert_eq!(text.trim(), NAME);

        // Each drawing fits the narrowest terminal that is given it.
        assert!(visible_width(WIDE_PLAIN) <= WIDE_MIN_COLS);
        assert!(visible_width(STACKED_PLAIN) <= STACKED_MIN_COLS);
        for cols in [
            STACKED_MIN_COLS - 1,
            STACKED_MIN_COLS,
            80,
            WIDE_MIN_COLS,
            200,
        ] {
            for kind in [Kind::Lockup, Kind::Help] {
                let art = render_with(kind, false, Dialect::Auto, cols);
                assert!(
                    widest(&art) <= cols.max(NAME.len()),
                    "{cols} columns:\n{art}"
                );
            }
        }
    }

    #[test]
    fn compact_help_centres_each_line_and_omits_a_tagline_that_cannot_fit() {
        let art = render_with(Kind::Help, false, Dialect::Auto, 40);
        let lines = art
            .lines()
            .filter(|line| !line.trim().is_empty())
            .collect::<Vec<_>>();
        assert_eq!(
            lines,
            [
                "            DBWarp Blueprint",
                "       Global Data · Local Speeds"
            ]
        );

        let narrow = render_with(Kind::Help, false, Dialect::Auto, 20);
        assert_eq!(narrow.trim(), NAME);
        assert!(!narrow.contains("Global Data"));
    }

    #[test]
    fn colour_lockups_draw_exactly_the_plain_text() {
        let strip = |art: &str| {
            let mut out = String::new();
            let mut chars = art.chars();
            while let Some(ch) = chars.next() {
                if ch == '\u{1b}' {
                    for end in chars.by_ref() {
                        if end.is_ascii_alphabetic() {
                            break;
                        }
                    }
                } else {
                    out.push(ch);
                }
            }
            out
        };
        assert_eq!(strip(WIDE_ANSI), WIDE_PLAIN);
        assert_eq!(strip(STACKED_ANSI), STACKED_PLAIN);
        for cols in [40, 60, 100] {
            for kind in [Kind::Lockup, Kind::Help] {
                let colour = render_with(kind, true, Dialect::Auto, cols);
                assert!(
                    colour.contains("\u{1b}[38;2;56;189;248m"),
                    "no Sky at {cols}"
                );
                assert_eq!(
                    strip(&colour),
                    render_with(kind, false, Dialect::Auto, cols)
                );
            }
        }
    }

    #[test]
    fn ascii_help_includes_tagline() {
        let art = render_with(Kind::Help, false, Dialect::Auto, 80);
        assert!(art.contains("____"));
        assert!(art.contains("Global Data"));
        assert!(art.contains("Local Speeds"));
    }

    #[test]
    fn help_kind_appends_canonical_tagline() {
        for cols in [40, 80, 120] {
            let art = render_with(Kind::Help, false, Dialect::Auto, cols);
            assert!(art.contains("Global Data · Local Speeds"), "{art}");
            let lockup = render_with(Kind::Lockup, false, Dialect::Auto, cols);
            assert!(!lockup.contains("Global Data"), "{lockup}");
        }
    }

    #[test]
    fn colour_lockup_uses_the_brand_truecolours() {
        let art = render_with(Kind::Help, true, Dialect::Auto, 80);
        assert!(art.contains("\u{1b}[38;2;45;212;191m"), "Warp teal");
        assert!(art.contains("\u{1b}[38;2;56;189;248m"), "Blueprint Sky");
        assert!(art.contains("\u{1b}[38;2;231;236;243m"), "DB ice");
    }

    #[test]
    fn dialect_from_args_reads_flag() {
        let args = ["x".into(), "--banner-mode".into(), "ascii".into()];
        assert_eq!(dialect_from_args(&args), Dialect::Ascii);
        let args = ["x".into(), "--banner-mode=braille".into()];
        assert_eq!(dialect_from_args(&args), Dialect::Braille);
        let args = ["x".into(), "--help".into()];
        assert_eq!(dialect_from_args(&args), Dialect::Auto);
    }
}
