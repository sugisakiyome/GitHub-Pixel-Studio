//! Original 5×7 bitmap lettering and decorative sprites, independent of the UI.

use crate::{Level, PixelArt, Point};
use std::fmt;

const GLYPH_WIDTH: usize = 5;
const GLYPH_HEIGHT: usize = 7;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GenerateError {
    InvalidCanvas,
    InvalidSpacing,
    EmptyText,
    UnsupportedCharacter(char),
    TooWide { required: usize, available: usize },
}

impl fmt::Display for GenerateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCanvas => write!(
                formatter,
                "Artwork requires a valid canvas at least seven rows high."
            ),
            Self::InvalidSpacing => write!(formatter, "Spacing must be between 0 and 4 pixels."),
            Self::EmptyText => write!(formatter, "Enter some text."),
            Self::UnsupportedCharacter(character) => {
                write!(formatter, "Unsupported character: {character:?}.")
            }
            Self::TooWide {
                required,
                available,
            } => write!(
                formatter,
                "Artwork needs {required} full weeks; {available} are available."
            ),
        }
    }
}

impl std::error::Error for GenerateError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextOptions {
    pub spacing: usize,
    pub centered: bool,
    pub level: Level,
}

impl Default for TextOptions {
    fn default() -> Self {
        Self {
            spacing: 1,
            centered: true,
            level: Level::Max,
        }
    }
}

#[derive(Clone, Copy)]
struct Region {
    left: usize,
    width: usize,
    top: usize,
}

/// The longest consecutive run of full columns can fit a seven-row glyph
/// without discarding any date. Partial calendar weeks remain untouched.
fn full_region(width: usize, height: usize, mask: &[bool]) -> Result<Region, GenerateError> {
    if height < GLYPH_HEIGHT || width.checked_mul(height) != Some(mask.len()) {
        return Err(GenerateError::InvalidCanvas);
    }
    let top = (height - GLYPH_HEIGHT) / 2;
    let mut best_start = 0;
    let mut best_width = 0;
    let mut start = 0;
    let mut run = 0;
    for x in 0..width {
        if (top..top + GLYPH_HEIGHT).all(|y| mask[y * width + x]) {
            if run == 0 {
                start = x;
            }
            run += 1;
            if run > best_width {
                best_start = start;
                best_width = run;
            }
        } else {
            run = 0;
        }
    }
    Ok(Region {
        left: best_start,
        width: best_width,
        top,
    })
}

pub fn render_text(
    text: &str,
    width: usize,
    height: usize,
    mask: &[bool],
    options: TextOptions,
) -> Result<PixelArt, GenerateError> {
    let mut art = PixelArt::new(width, height).map_err(|_| GenerateError::InvalidCanvas)?;
    let region = full_region(width, height, mask)?;
    if options.spacing > 4 {
        return Err(GenerateError::InvalidSpacing);
    }
    if text.trim().is_empty() {
        return Err(GenerateError::EmptyText);
    }
    let count = text.chars().count();
    let required = count
        .saturating_mul(GLYPH_WIDTH)
        .saturating_add((count - 1).saturating_mul(options.spacing));
    if required > region.width {
        return Err(GenerateError::TooWide {
            required,
            available: region.width,
        });
    }
    let left = region.left
        + if options.centered {
            (region.width - required) / 2
        } else {
            0
        };
    for (i, ch) in text.chars().enumerate() {
        let glyph = bitmap_glyph(ch).ok_or(GenerateError::UnsupportedCharacter(ch))?;
        draw_rows(
            &mut art,
            left + i * (GLYPH_WIDTH + options.spacing),
            region.top,
            GLYPH_WIDTH,
            glyph.map(u16::from),
            options.level,
        );
    }
    Ok(art)
}

fn draw_rows(
    art: &mut PixelArt,
    left: usize,
    top: usize,
    width: usize,
    rows: [u16; 7],
    level: Level,
) {
    for (y, row) in rows.into_iter().enumerate() {
        for x in 0..width {
            if row & (1 << (width - x - 1)) != 0 {
                art.set(
                    Point {
                        x: left + x,
                        y: top + y,
                    },
                    level,
                );
            }
        }
    }
}

/// Each of the seven rows uses its five low bits, left to right. Lowercase
/// has its own ascenders/descenders rather than aliasing uppercase.
pub fn bitmap_glyph(ch: char) -> Option<[u8; 7]> {
    Some(match ch {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [28, 18, 17, 17, 17, 18, 28],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [31, 4, 4, 4, 4, 4, 31],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 10, 10, 4],
        'W' => [17, 17, 17, 21, 21, 27, 17],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        'a' => [0, 0, 14, 1, 15, 17, 15],
        'b' => [16, 16, 22, 25, 17, 17, 30],
        'c' => [0, 0, 14, 17, 16, 17, 14],
        'd' => [1, 1, 13, 19, 17, 17, 15],
        'e' => [0, 0, 14, 17, 31, 16, 14],
        'f' => [6, 9, 8, 28, 8, 8, 8],
        'g' => [0, 15, 17, 17, 15, 1, 14],
        'h' => [16, 16, 22, 25, 17, 17, 17],
        'i' => [4, 0, 12, 4, 4, 4, 14],
        'j' => [2, 0, 6, 2, 2, 18, 12],
        'k' => [16, 16, 18, 20, 24, 20, 18],
        'l' => [12, 4, 4, 4, 4, 4, 14],
        'm' => [0, 0, 26, 21, 21, 21, 21],
        'n' => [0, 0, 22, 25, 17, 17, 17],
        'o' => [0, 0, 14, 17, 17, 17, 14],
        'p' => [0, 30, 17, 17, 30, 16, 16],
        'q' => [0, 15, 17, 17, 15, 1, 1],
        'r' => [0, 0, 22, 25, 16, 16, 16],
        's' => [0, 0, 15, 16, 14, 1, 30],
        't' => [8, 8, 28, 8, 8, 9, 6],
        'u' => [0, 0, 17, 17, 17, 19, 13],
        'v' => [0, 0, 17, 17, 17, 10, 4],
        'w' => [0, 0, 17, 17, 21, 21, 10],
        'x' => [0, 0, 17, 10, 4, 10, 17],
        'y' => [0, 17, 17, 17, 15, 1, 14],
        'z' => [0, 0, 31, 2, 4, 8, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        ' ' => [0; 7],
        '!' => [4, 4, 4, 4, 4, 0, 4],
        '?' => [14, 17, 1, 2, 4, 0, 4],
        '.' => [0, 0, 0, 0, 0, 0, 4],
        ',' => [0, 0, 0, 0, 0, 4, 8],
        ':' => [0, 4, 4, 0, 4, 4, 0],
        ';' => [0, 4, 4, 0, 4, 4, 8],
        '-' => [0, 0, 0, 14, 0, 0, 0],
        '_' => [0, 0, 0, 0, 0, 0, 31],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '=' => [0, 0, 31, 0, 31, 0, 0],
        '*' => [0, 21, 14, 31, 14, 21, 0],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        '\\' => [16, 16, 8, 4, 2, 1, 1],
        '(' => [2, 4, 8, 8, 8, 4, 2],
        ')' => [8, 4, 2, 2, 2, 4, 8],
        '[' => [14, 8, 8, 8, 8, 8, 14],
        ']' => [14, 2, 2, 2, 2, 2, 14],
        '{' => [3, 4, 4, 8, 4, 4, 3],
        '}' => [24, 4, 4, 2, 4, 4, 24],
        '<' => [1, 2, 4, 8, 4, 2, 1],
        '>' => [16, 8, 4, 2, 4, 8, 16],
        '#' => [10, 10, 31, 10, 31, 10, 10],
        '%' => [17, 18, 2, 4, 8, 9, 17],
        '&' => [12, 18, 20, 8, 21, 18, 13],
        '@' => [14, 17, 23, 21, 23, 16, 14],
        '$' => [4, 15, 20, 14, 5, 30, 4],
        '^' => [4, 10, 17, 0, 0, 0, 0],
        '~' => [0, 0, 9, 22, 0, 0, 0],
        '|' => [4, 4, 4, 4, 4, 4, 4],
        '"' => [10, 10, 10, 0, 0, 0, 0],
        '\'' => [4, 4, 8, 0, 0, 0, 0],
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Heart,
    Star,
    Flower,
    Smiley,
    Cat,
    Rabbit,
    Robot,
    Alien,
    Diamond,
    Checkerboard,
    Wave,
}

impl Pattern {
    pub const ALL: [Self; 11] = [
        Self::Heart,
        Self::Star,
        Self::Flower,
        Self::Smiley,
        Self::Cat,
        Self::Rabbit,
        Self::Robot,
        Self::Alien,
        Self::Diamond,
        Self::Checkerboard,
        Self::Wave,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Heart => "Heart",
            Self::Star => "Star",
            Self::Flower => "Flower",
            Self::Smiley => "Smiley",
            Self::Cat => "Cat",
            Self::Rabbit => "Rabbit",
            Self::Robot => "Robot",
            Self::Alien => "Alien",
            Self::Diamond => "Diamond",
            Self::Checkerboard => "Checkerboard",
            Self::Wave => "Wave",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            Self::Heart | Self::Star | Self::Flower => "Nature & symbols",
            Self::Smiley | Self::Robot | Self::Alien => "Characters",
            Self::Cat | Self::Rabbit => "Animals",
            Self::Diamond | Self::Checkerboard | Self::Wave => "Geometry",
        }
    }

    pub fn repeats(self) -> bool {
        self.sprite().is_some()
    }

    fn sprite(self) -> Option<[u16; 7]> {
        // Seven-bit rows; all sprites are original drawings for this project.
        Some(match self {
            Self::Heart => [
                0b0110110, 0b1111111, 0b1111111, 0b0111110, 0b0011100, 0b0001000, 0b0000000,
            ],
            Self::Star => [
                0b0001000, 0b0001000, 0b1111111, 0b0111110, 0b0011100, 0b0110110, 0b0100010,
            ],
            Self::Flower => [
                0b0011100, 0b0111110, 0b1110111, 0b0111110, 0b0011100, 0b0001010, 0b0011100,
            ],
            Self::Smiley => [
                0b0011100, 0b0100010, 0b1010101, 0b1000001, 0b1011101, 0b0100010, 0b0011100,
            ],
            Self::Cat => [
                0b0100010, 0b0110110, 0b1111111, 0b1101011, 0b1111111, 0b0101010, 0b0011100,
            ],
            Self::Rabbit => [
                0b0100010, 0b0100010, 0b0110110, 0b1111111, 0b1011101, 0b1101011, 0b0111110,
            ],
            Self::Robot => [
                0b0001000, 0b0111110, 0b1101011, 0b1111111, 0b0011100, 0b0101010, 0b0101010,
            ],
            Self::Alien => [
                0b0011100, 0b0111110, 0b1101011, 0b1111111, 0b0101010, 0b1010101, 0b0010100,
            ],
            Self::Diamond => [
                0b0001000, 0b0010100, 0b0100010, 0b1000001, 0b0100010, 0b0010100, 0b0001000,
            ],
            Self::Checkerboard | Self::Wave => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternOptions {
    pub level: Level,
    pub repeat: bool,
    pub spacing: usize,
}

impl Default for PatternOptions {
    fn default() -> Self {
        Self {
            level: Level::Max,
            repeat: false,
            spacing: 2,
        }
    }
}

pub fn render_pattern(
    pattern: Pattern,
    width: usize,
    height: usize,
    mask: &[bool],
    options: PatternOptions,
) -> Result<PixelArt, GenerateError> {
    let mut art = PixelArt::new(width, height).map_err(|_| GenerateError::InvalidCanvas)?;
    if options.spacing > 4 {
        return Err(GenerateError::InvalidSpacing);
    }
    let region = full_region(width, height, mask)?;
    if let Some(rows) = pattern.sprite() {
        let tile_width = 7;
        if region.width < tile_width {
            return Err(GenerateError::TooWide {
                required: tile_width,
                available: region.width,
            });
        }
        let count = if options.repeat {
            (region.width + options.spacing) / (tile_width + options.spacing)
        } else {
            1
        };
        let used_width = count * tile_width + (count - 1) * options.spacing;
        let start = region.left + (region.width - used_width) / 2;
        for index in 0..count {
            draw_rows(
                &mut art,
                start + index * (tile_width + options.spacing),
                region.top,
                tile_width,
                rows,
                options.level,
            );
        }
    } else {
        const WAVE_ROWS: [usize; 12] = [3, 2, 1, 0, 1, 2, 3, 4, 5, 6, 5, 4];
        for y in 0..height {
            for x in 0..width {
                let marked = match pattern {
                    Pattern::Checkerboard => (x / 2 + y / 2) % 2 == 0,
                    Pattern::Wave => y == region.top + WAVE_ROWS[x % WAVE_ROWS.len()],
                    _ => false,
                };
                if marked && mask[y * width + x] {
                    art.set(Point { x, y }, options.level);
                }
            }
        }
    }
    Ok(art)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyphs_cover_required_alphabet_and_symbols() {
        for ch in
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789 !?.,:;+-*/=&@#%()[]<>_'"
                .chars()
        {
            let rows = bitmap_glyph(ch).unwrap();
            assert!(rows.iter().all(|&row| row < 32));
            if ch != ' ' {
                assert!(rows.iter().any(|&row| row != 0));
            }
        }
        assert_ne!(bitmap_glyph('A'), bitmap_glyph('a'));
        assert!(bitmap_glyph('中').is_none());
    }

    #[test]
    fn text_is_centered_with_spacing_and_mask() {
        let width = 16;
        let mut mask = vec![true; width * 7];
        for y in 0..7 {
            mask[y * width] = false;
            mask[y * width + width - 1] = false;
        }
        let art = render_text("Ai", width, 7, &mask, TextOptions::default()).unwrap();
        assert_eq!(art.get(Point { x: 3, y: 0 }), Some(Level::Max));
        assert_eq!(art.get(Point { x: 7, y: 0 }), Some(Level::Empty));
        assert!(
            art.pixels()
                .iter()
                .zip(&mask)
                .all(|(&level, &valid)| valid || level == Level::Empty)
        );
        let left = render_text(
            "A",
            width,
            7,
            &mask,
            TextOptions {
                centered: false,
                ..TextOptions::default()
            },
        )
        .unwrap();
        assert_eq!(left.get(Point { x: 2, y: 0 }), Some(Level::Max));
    }

    #[test]
    fn text_reports_invalid_input_and_overflow() {
        let mask = [true; 35];
        assert_eq!(
            render_text("  ", 5, 7, &mask, TextOptions::default()),
            Err(GenerateError::EmptyText)
        );
        assert_eq!(
            render_text("中", 5, 7, &mask, TextOptions::default()),
            Err(GenerateError::UnsupportedCharacter('中'))
        );
        assert_eq!(
            render_text("AB", 5, 7, &mask, TextOptions::default()),
            Err(GenerateError::TooWide {
                required: 11,
                available: 5
            })
        );
        assert_eq!(
            render_text("A", 5, 7, &mask[..34], TextOptions::default()),
            Err(GenerateError::InvalidCanvas)
        );
    }

    #[test]
    fn every_pattern_renders_and_preserves_mask() {
        let width = 53;
        let mut mask = vec![true; width * 7];
        mask[0] = false;
        mask[52 + 6 * width] = false;
        for pattern in Pattern::ALL {
            let art = render_pattern(
                pattern,
                width,
                7,
                &mask,
                PatternOptions {
                    repeat: true,
                    ..PatternOptions::default()
                },
            )
            .unwrap();
            assert!(
                art.pixels().iter().any(|&level| level != Level::Empty),
                "{pattern:?}"
            );
            assert!(
                art.pixels()
                    .iter()
                    .zip(&mask)
                    .all(|(&level, &valid)| valid || level == Level::Empty)
            );
        }
        let single =
            render_pattern(Pattern::Heart, width, 7, &mask, PatternOptions::default()).unwrap();
        let repeated = render_pattern(
            Pattern::Heart,
            width,
            7,
            &mask,
            PatternOptions {
                repeat: true,
                ..PatternOptions::default()
            },
        )
        .unwrap();
        assert!(
            repeated
                .pixels()
                .iter()
                .filter(|&&v| v != Level::Empty)
                .count()
                > single
                    .pixels()
                    .iter()
                    .filter(|&&v| v != Level::Empty)
                    .count()
        );
    }
}
