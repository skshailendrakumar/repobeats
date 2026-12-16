//! A 5x7 dot-matrix font for the name banner.
//!
//! A glyph is seven rows of bits, the leftmost column being the highest bit.
//! Most glyphs are five columns wide; a few punctuation marks are narrower.
//! Letters are drawn in capitals, and a character the font does not have is
//! drawn as a `?`.

/// Rows of every glyph.
pub const ROWS: usize = 7;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Glyph {
    /// Columns of the glyph, 1 to 5.
    pub width: u8,
    pub rows: [u8; ROWS],
}

impl Glyph {
    /// True when the dot at `row`, `column` is lit.
    pub fn lit(&self, row: usize, column: usize) -> bool {
        column < usize::from(self.width)
            && (self.rows[row] >> (self.width - 1 - column as u8)) & 1 == 1
    }
}

const fn wide(rows: [u8; ROWS]) -> Glyph {
    Glyph { width: 5, rows }
}

const fn narrow(width: u8, rows: [u8; ROWS]) -> Glyph {
    Glyph { width, rows }
}

pub fn glyph(character: char) -> Glyph {
    match character.to_ascii_uppercase() {
        'A' => wide([
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ]),
        'B' => wide([
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ]),
        'C' => wide([
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ]),
        'D' => wide([
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ]),
        'E' => wide([
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ]),
        'F' => wide([
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ]),
        'G' => wide([
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111,
        ]),
        'H' => wide([
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ]),
        'I' => wide([
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ]),
        'J' => wide([
            0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
        ]),
        'K' => wide([
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ]),
        'L' => wide([
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ]),
        'M' => wide([
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ]),
        'N' => wide([
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ]),
        'O' => wide([
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ]),
        'P' => wide([
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ]),
        'Q' => wide([
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ]),
        'R' => wide([
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ]),
        'S' => wide([
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ]),
        'T' => wide([
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ]),
        'U' => wide([
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ]),
        'V' => wide([
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ]),
        'W' => wide([
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010,
        ]),
        'X' => wide([
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ]),
        'Y' => wide([
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ]),
        'Z' => wide([
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ]),
        '0' => wide([
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ]),
        '1' => wide([
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ]),
        '2' => wide([
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ]),
        '3' => wide([
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ]),
        '4' => wide([
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ]),
        '5' => wide([
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ]),
        '6' => wide([
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ]),
        '7' => wide([
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ]),
        '8' => wide([
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ]),
        '9' => wide([
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ]),
        ' ' => narrow(3, [0; ROWS]),
        '.' => narrow(1, [0, 0, 0, 0, 0, 0, 1]),
        ',' => narrow(2, [0, 0, 0, 0, 0b01, 0b01, 0b10]),
        ':' => narrow(1, [0, 1, 1, 0, 1, 1, 0]),
        '!' => narrow(1, [1, 1, 1, 1, 1, 0, 1]),
        '\'' => narrow(1, [1, 1, 0, 0, 0, 0, 0]),
        '-' => wide([0, 0, 0, 0b11111, 0, 0, 0]),
        '_' => wide([0, 0, 0, 0, 0, 0, 0b11111]),
        '+' => wide([0, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0]),
        '/' => wide([
            0b00001, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b10000,
        ]),
        '&' => wide([
            0b01100, 0b10010, 0b10100, 0b01000, 0b10101, 0b10010, 0b01101,
        ]),
        _ => wide([0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0, 0b00100]),
    }
}

/// Columns the text takes, with one empty column between glyphs.
pub fn text_columns(text: &str) -> usize {
    let glyphs = text.chars().count();
    text.chars()
        .map(|character| usize::from(glyph(character).width))
        .sum::<usize>()
        + glyphs.saturating_sub(1)
}

/// The lit dots of `text` as `(row, column)`, counted from the first glyph.
pub fn lit_dots(text: &str) -> Vec<(usize, usize)> {
    let mut dots = Vec::new();
    let mut origin = 0;
    for character in text.chars() {
        let glyph = glyph(character);
        for row in 0..ROWS {
            for column in 0..usize::from(glyph.width) {
                if glyph.lit(row, column) {
                    dots.push((row, origin + column));
                }
            }
        }
        origin += usize::from(glyph.width) + 1;
    }
    dots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_neev_has_the_dots_of_the_banner() {
        // N 17 + E 18 + E 18 + V 13
        assert_eq!(lit_dots("NEEV").len(), 66);
        assert_eq!(text_columns("NEEV"), 23);
    }

    #[test]
    fn lower_case_is_drawn_as_capitals() {
        assert_eq!(lit_dots("neev"), lit_dots("NEEV"));
    }

    #[test]
    fn an_unknown_character_is_a_question_mark() {
        assert_eq!(glyph('é'), glyph('?'));
    }

    #[test]
    fn narrow_glyphs_take_fewer_columns() {
        assert_eq!(text_columns("A.B"), 5 + 1 + 1 + 1 + 5);
        assert_eq!(text_columns(""), 0);
    }
}
