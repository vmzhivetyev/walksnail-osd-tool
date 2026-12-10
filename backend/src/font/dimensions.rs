use std::fmt::Display;

use derivative::Derivative;
use serde::{Deserialize, Serialize};

use super::FontFileError;
use crate::util::Dimension;

#[derive(Debug, Clone, PartialEq, Hash, Serialize, Deserialize, Derivative)]
pub enum CharacterSizeClass {
    XSmall,
    Small,
    Normal,
    Large,
    XLarge,
}

impl CharacterSizeClass {
    pub const fn multiplier(&self) -> f32 {
        match self {
            CharacterSizeClass::XSmall => 0.6,
            CharacterSizeClass::Small => 0.8,
            CharacterSizeClass::Normal => 1.0,
            CharacterSizeClass::Large => 1.1,
            CharacterSizeClass::XLarge => 1.2,
        }
    }
}

impl Display for CharacterSizeClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                CharacterSizeClass::XSmall => "XS",
                CharacterSizeClass::Small => "S",
                CharacterSizeClass::Normal => "Normal",
                CharacterSizeClass::Large => "L",
                CharacterSizeClass::XLarge => "XL",
            }
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FontType {
    Standard = 1,
    TwoPages = 2,
    ThreePages = 3,
    FourColor = 4,
}

impl FontType {
    pub fn from_raw_value(raw: u32) -> Option<Self> {
        match raw {
            1 => Some(FontType::Standard),
            2 => Some(FontType::TwoPages),
            3 => Some(FontType::ThreePages),
            4 => Some(FontType::FourColor),
            _ => None,
        }
    }

    pub fn raw_value(&self) -> u32 {
        *self as u32
    }
}

pub fn detect_font_character_size(font_file_size: Dimension<u32>) -> Result<(Dimension<u32>, FontType), FontFileError> {
    // Glyphs are stacked vertically in blocks of 256 (Betaflight fonts have 256 rows, iNAV fonts
    // have 512), and the colors/pages of a multicolor font are laid out as columns. A glyph always
    // has a 2:3 aspect ratio (24x36, 36x54, 72x108, ...), so the glyph size follows from the
    // column count. Try the column counts from fewest to most and take the first one that fits.
    const ROW_BLOCK: u32 = 256;
    let Dimension { width, height } = font_file_size;

    for columns in 1..=4 {
        if width == 0 || !width.is_multiple_of(columns) {
            continue;
        }
        let char_width = width / columns;
        if !char_width.is_multiple_of(2) {
            continue;
        }
        let char_height = char_width * 3 / 2;
        if !height.is_multiple_of(char_height) || !(height / char_height).is_multiple_of(ROW_BLOCK) {
            continue;
        }
        let font_type = FontType::from_raw_value(columns).unwrap_or(FontType::Standard);
        return Ok((
            Dimension {
                width: char_width,
                height: char_height,
            },
            font_type,
        ));
    }

    if !height.is_multiple_of(ROW_BLOCK) {
        return Err(FontFileError::InvalidFontFileHeight { height });
    }
    Err(FontFileError::InvalidFontFileWidth { width })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect(width: u32, height: u32) -> Result<(Dimension<u32>, FontType), FontFileError> {
        detect_font_character_size(Dimension { width, height })
    }

    #[test]
    fn detect_valid_font_sizes() {
        use FontType::*;
        // (file width, file height, glyph width, glyph height, type)
        let cases = [
            (72, 27648, 72, 108, Standard),
            (48, 18432, 48, 72, Standard),
            (36, 13824, 36, 54, Standard),
            // iNAV: 512 glyphs in one column
            (24, 18432, 24, 36, Standard),
            (36, 27648, 36, 54, Standard),
            (48, 36864, 48, 72, Standard),
            (72, 55296, 72, 108, Standard),
            (18, 13824, 18, 27, Standard),
            (48, 9216, 24, 36, TwoPages),
            (72, 13824, 36, 54, TwoPages),
            (96, 18432, 48, 72, TwoPages),
            (144, 27648, 72, 108, TwoPages),
            (72, 9216, 24, 36, ThreePages),
            (108, 13824, 36, 54, ThreePages),
            (144, 18432, 48, 72, ThreePages),
            (216, 27648, 72, 108, ThreePages),
            (96, 9216, 24, 36, FourColor),
            (144, 13824, 36, 54, FourColor),
            (192, 18432, 48, 72, FourColor),
            (288, 27648, 72, 108, FourColor),
            (18, 6912, 18, 27, Standard),
            (36, 6912, 18, 27, TwoPages),
            (54, 6912, 18, 27, ThreePages),
            (72, 6912, 18, 27, FourColor),
        ];
        for (w, h, cw, ch, t) in cases {
            let (size, font_type) = detect(w, h).unwrap_or_else(|e| panic!("{w}x{h}: {e}"));
            assert_eq!((size.width, size.height, font_type), (cw, ch, t), "{w}x{h}");
        }
    }

    #[test]
    fn reject_invalid_font_sizes() {
        for (w, h) in [(36, 13824 + 1), (24 + 1, 18432), (36 - 12, 27648 - 10), (0, 13824)] {
            assert!(detect(w, h).is_err(), "{w}x{h}");
        }
    }
}
