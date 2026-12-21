//! Tetrominoes fall onto the calendar and pile up above it, one piece for every
//! five active days. The columns of the stack are the weeks of the calendar, and
//! the busier a week, the more pieces land near it, so the skyline follows the
//! year.
//!
//! Each piece goes where it leaves the fewest holes near its week, and a piece
//! that no longer fits under the ceiling ends the game. The stack rests on a
//! floor line one row above the calendar, which keeps the month names readable.
//! The finished stack is held for a moment, then it is cleared and the next game
//! starts.
use super::options::ArcadeOptions;
use super::rng::Rng;
use super::scene::{Scene, Track, xy};
use std::fmt::Write;

/// Rows the stack may reach above its floor.
const CEILING: usize = 3;
/// Rows between the calendar and the floor, where the month names are.
const GAP: usize = 1;
/// Active days per piece.
const DAYS_PER_PIECE: usize = 5;
/// How far from its week a piece may land, in columns.
const REACH: usize = 3;
const FALL: f64 = 270.0; // pixels per second at speed 1
const PAUSE: f64 = 0.12; // seconds between two pieces

/// Colour and the cells `(x, y)` of each turn of a piece, `y` counted upward
/// from the lowest cell.
type Kind = (&'static str, &'static [&'static [(usize, usize)]]);

const KINDS: [Kind; 7] = [
    // I
    (
        "#22d3ee",
        &[
            &[(0, 0), (1, 0), (2, 0), (3, 0)],
            &[(0, 0), (0, 1), (0, 2), (0, 3)],
        ],
    ),
    // O
    ("#facc15", &[&[(0, 0), (1, 0), (0, 1), (1, 1)]]),
    // T
    (
        "#a855f7",
        &[
            &[(0, 0), (1, 0), (2, 0), (1, 1)],
            &[(0, 0), (0, 1), (0, 2), (1, 1)],
            &[(1, 0), (0, 1), (1, 1), (2, 1)],
            &[(1, 0), (1, 1), (1, 2), (0, 1)],
        ],
    ),
    // S
    (
        "#4ade80",
        &[
            &[(0, 0), (1, 0), (1, 1), (2, 1)],
            &[(1, 0), (1, 1), (0, 1), (0, 2)],
        ],
    ),
    // Z
    (
        "#ef4444",
        &[
            &[(1, 0), (2, 0), (0, 1), (1, 1)],
            &[(0, 0), (0, 1), (1, 1), (1, 2)],
        ],
    ),
    // J
    (
        "#3b82f6",
        &[
            &[(0, 0), (0, 1), (1, 0), (2, 0)],
            &[(0, 0), (0, 1), (0, 2), (1, 2)],
            &[(0, 1), (1, 1), (2, 1), (2, 0)],
            &[(1, 0), (1, 1), (1, 2), (0, 0)],
        ],
    ),
    // L
    (
        "#fb923c",
        &[
            &[(0, 0), (1, 0), (2, 0), (2, 1)],
            &[(0, 0), (0, 1), (0, 2), (1, 0)],
            &[(0, 0), (0, 1), (1, 1), (2, 1)],
            &[(0, 2), (1, 0), (1, 1), (1, 2)],
        ],
    ),
];

/// The row of the calendar (negative: above it) of a stack height.
fn row_of(height: usize) -> f64 {
    -((GAP + height) as f64) - 1.0
}

/// The best place found so far: its score, the turn of the piece, the column and the
/// stack height under it.
type Spot = (usize, &'static [(usize, usize)], usize, usize);

/// A piece that has found its place.
struct Landed {
    color: &'static str,
    cells: &'static [(usize, usize)],
    /// Leftmost column, and the stack height under its lowest cell.
    col: usize,
    base: usize,
}

pub fn render(s: &Scene, options: &ArcadeOptions) -> String {
    let mut rng = Rng::new(options.seed);
    let active = s.cells.iter().filter(|c| c.level > 0).count();
    // a week weighs what its days add up to
    let mut weight = vec![0usize; s.cols];
    for c in &s.cells {
        weight[c.col] += c.level;
    }
    let pieces = stack(&weight, active.div_ceil(DAYS_PER_PIECE), &mut rng);

    let pace = options.speed;
    let spawn_row = -((GAP + CEILING) as f64) - 4.0;
    let mut t = 0.5 / pace;
    let mut falling = Vec::new();
    for piece in &pieces {
        let target = s.pos(piece.col as f64, row_of(piece.base));
        let start = s.pos(piece.col as f64, spawn_row);
        let drop = target.1 - start.1;
        let fall = drop / (FALL * pace);
        // a little sideways drift while falling, like a player steering
        let drift = (rng.below(7) as f64 - 3.0) * (target.0 - s.pos(piece.col as f64 - 1.0, 0.0).0);
        falling.push((t, t + fall, drop, drift));
        t += fall + PAUSE / pace;
    }
    let clear = t + 2.5;
    let dur = clear + 1.5;

    let floor = s.pos(0.0, row_of(0)).1 + 12.0;
    let (x0, x1) = (s.pos(-0.5, 0.0).0, s.pos(s.cols as f64 - 0.5, 0.0).0);
    let grid = format!(
        r#"<line x1="{x0:.1}" y1="{floor:.1}" x2="{x1:.1}" y2="{floor:.1}" stroke-width="2" stroke-dasharray="6 4" style="stroke:var(--muted);opacity:.5"/>{}"#,
        s.grid(|_| String::new())
    );
    let mut body = String::new();
    for (piece, &(from, land, drop, drift)) in pieces.iter().zip(&falling) {
        let at = s.pos(piece.col as f64, row_of(piece.base));
        let mut slide = Track::new(xy((drift, -drop)));
        slide.at(from, xy((drift, -drop)));
        slide.at(from + (land - from) * 0.4, xy((0.0, -drop * 0.6)));
        slide.at(land, "0.0,0.0");
        let mut show = Track::new("0");
        show.at(from, "0");
        show.at(from, "1");
        show.at(clear, "1");
        show.at(clear + 0.8, "0");
        let mut cells = String::new();
        let origin = s.pos(0.0, 0.0);
        for &(x, y) in piece.cells {
            let p = s.pos(x as f64, -(y as f64));
            let _ = write!(
                cells,
                r##"<rect x="{:.1}" y="{:.1}" width="17" height="17" rx="3" fill="{}" stroke="#000" stroke-opacity=".25"/>"##,
                p.0 - origin.0 - 8.5,
                p.1 - origin.1 - 8.5,
                piece.color
            );
        }
        let _ = write!(
            body,
            r#"<g transform="translate({:.1},{:.1})"><g opacity="0">{cells}{}{}</g></g>"#,
            at.0,
            at.1,
            show.attr("opacity", dur, false),
            slide.translate(dur)
        );
    }

    s.page(
        "every five active days drop a piece, the stack is cleared when the game is over",
        &grid,
        &body,
    )
}

/// Drops up to `count` pieces on a floor as wide as `weight`, from a shuffled bag
/// of the seven kinds. Each piece aims at a column picked by weight and lands
/// within [`REACH`] of it; it stops early when none fits under the ceiling.
fn stack(weight: &[usize], count: usize, rng: &mut Rng) -> Vec<Landed> {
    let cols = weight.len();
    let total: usize = weight.iter().sum();
    let mut heights = vec![0usize; cols];
    let mut landed = Vec::new();
    let mut bag: Vec<usize> = Vec::new();
    while landed.len() < count {
        if bag.is_empty() {
            bag = (0..KINDS.len()).collect();
            rng.shuffle(&mut bag);
        }
        let (color, turns) = KINDS[bag.pop().unwrap()];
        // the week it aims at: the busier, the likelier
        let mut pick = rng.below(total.max(1));
        let aim = weight
            .iter()
            .position(|&w| {
                if pick < w {
                    true
                } else {
                    pick -= w;
                    false
                }
            })
            .unwrap_or(0);
        // (score, cells, column, base) over every turn and column, near the aim first
        let mut best: Option<Spot> = None;
        for reach in [REACH, cols] {
            for &cells in turns {
                let width = cells.iter().map(|c| c.0).max().unwrap() + 1;
                let height = cells.iter().map(|c| c.1).max().unwrap() + 1;
                if width > cols {
                    continue;
                }
                let first = aim.saturating_sub(reach + width / 2).min(cols - width);
                let last = (aim + reach).saturating_sub(width / 2).min(cols - width);
                for col in first..=last.max(first) {
                    let base = cells
                        .iter()
                        .map(|&(x, y)| heights[col + x].saturating_sub(y))
                        .max()
                        .unwrap();
                    if base + height > CEILING {
                        continue;
                    }
                    // the empty space this piece would leave under itself
                    let holes: usize = (0..width)
                        .map(|x| {
                            let low = cells
                                .iter()
                                .filter(|c| c.0 == x)
                                .map(|c| c.1)
                                .min()
                                .unwrap();
                            base + low - heights[col + x]
                        })
                        .sum();
                    let score = holes * 8 + base * 3 + rng.below(4);
                    if best.is_none_or(|b| score < b.0) {
                        best = Some((score, cells, col, base));
                    }
                }
            }
            if best.is_some() {
                break;
            }
        }
        let Some((_, cells, col, base)) = best else {
            break;
        };
        for &(x, y) in cells {
            heights[col + x] = heights[col + x].max(base + y + 1);
        }
        landed.push(Landed {
            color,
            cells,
            col,
            base,
        });
    }
    landed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stack_never_passes_the_ceiling_or_overlaps() {
        let mut rng = Rng::new(3);
        let pieces = stack(&[3; 53], 500, &mut rng);
        assert!(!pieces.is_empty() && pieces.len() <= 53 * CEILING / 4);
        let mut filled = std::collections::HashSet::new();
        for piece in &pieces {
            for &(x, y) in piece.cells {
                assert!(piece.base + y < CEILING);
                assert!(filled.insert((piece.col + x, piece.base + y)), "overlap");
            }
        }
    }

    #[test]
    fn a_busy_week_gets_more_pieces_than_a_quiet_one() {
        let mut weight = vec![0usize; 40];
        weight[5] = 20;
        weight[30] = 1;
        let mut rng = Rng::new(9);
        let pieces = stack(&weight, 12, &mut rng);
        let near = |col: usize| {
            pieces
                .iter()
                .filter(|p| p.col <= col + REACH + 2 && p.col + 4 >= col.saturating_sub(REACH))
                .count()
        };
        assert!(near(5) > near(30));
    }

    #[test]
    fn every_piece_has_four_blocks_in_every_turn() {
        for (_, turns) in KINDS {
            for cells in turns {
                assert_eq!(cells.len(), 4);
                assert_eq!(cells.iter().map(|c| c.0).min(), Some(0));
                assert_eq!(cells.iter().map(|c| c.1).min(), Some(0));
            }
        }
    }
}
