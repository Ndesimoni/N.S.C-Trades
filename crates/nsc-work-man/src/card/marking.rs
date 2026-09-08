//! **What tells three cards apart from any other card.**
//!
//! A setup arrives as three separate messages, and they land in a chat that
//! also carries close cards, news cards and charts he asked for. Nothing said
//! which three belonged together.
//!
//! His idea, 3 September 2026: *"put them inside a dotted box frame."*
//!
//! ## And a counter with it, because the frame alone is not enough
//!
//! A dashed frame on one card looks exactly like a dashed frame on one of
//! three. It says *this is a setup*; it does not say *and there are two more
//! below*. So each card also carries **1/3**, and the last one is the only
//! one with the buttons.
//!
//! Nothing else the bot sends is framed, so the frame means one thing.

use nsc_ta::anchor::{Anchor, Kind};
use serde_json::{Value, json};

/// Which card of a setup this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part {
    pub which: u8,
    pub of: u8,
}

impl Part {
    /// The first of three, the second, the third.
    pub fn of_three(which: u8) -> Self {
        Part { which, of: 3 }
    }
}

/// What a chart is marked with, beyond the candles themselves.
///
/// **One struct rather than two more arguments.** The renderer was already at
/// the point where clippy had to be silenced about its argument count, which
/// is the compiler saying what a reader would.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mark<'a> {
    /// Ring the last `n` candles in red. `None` on the wide chart — a ring at
    /// the far right of two hundred candles points at nothing readable.
    pub ring: Option<usize>,

    /// **`None` means this is not part of a setup**, and it gets no frame.
    /// A chart he asked for is not a signal and must not wear the badge of
    /// one.
    pub part: Option<Part>,

    /// **Where a trendline could start.** Highs get letters above the candles,
    /// lows get numbers below, and he taps two.
    ///
    /// Empty on every other card. A chart is only labelled when he is being
    /// asked to pick from it — labels on a signal would be answering a
    /// question nobody asked.
    pub anchors: &'a [Anchor],
}

impl<'a> Mark<'a> {
    /// A chart that belongs to nothing — a review chart, or a preview with no
    /// shape on it.
    pub fn plain() -> Self {
        Mark::default()
    }

    /// **A chart he is being asked to pick two points from.** No setup frame:
    /// this is a question, not a signal.
    pub fn picking(anchors: &'a [Anchor]) -> Self {
        Mark {
            ring: None,
            part: None,
            anchors,
        }
    }

    /// Part of a setup, with no ring.
    pub fn part(which: u8) -> Self {
        Mark {
            ring: None,
            part: Some(Part::of_three(which)),
            anchors: &[],
        }
    }

    /// Part of a setup, with the shape ringed.
    pub fn ringed(which: u8, candles: usize) -> Self {
        Mark {
            ring: Some(candles),
            part: Some(Part::of_three(which)),
            anchors: &[],
        }
    }

    /// What the template is handed. `null` when it belongs to nothing.
    pub(super) fn as_json(self) -> Value {
        match self.part {
            None => Value::Null,
            Some(part) => json!({ "which": part.which, "of": part.of }),
        }
    }

    /// What the template draws the labels from.
    ///
    /// **Letters for highs, numbers for lows** — two names, not two kinds.
    ///
    /// It was written as a warning: a pair that mixed them was probably a
    /// mis-tap. He corrected that on 8 September 2026 — *"there will be times
    /// I tell you we are drawing from 4 right down to E"* — and he is right.
    /// A line across a range from a low to a high is a line he draws.
    ///
    /// So the two sequences are only so that ten of each can be told apart on
    /// one chart. **Any two are a valid pair.**
    pub(super) fn labels(self) -> Value {
        let mut highs = 0;
        let mut lows = 0;

        let rows: Vec<Value> = self
            .anchors
            .iter()
            .map(|one| {
                let label = match one.kind {
                    Kind::High => {
                        highs += 1;
                        letter(highs)
                    }
                    Kind::Low => {
                        lows += 1;
                        lows.to_string()
                    }
                };

                json!({
                    "at": one.at,
                    "price": one.price.to_string(),
                    "high": one.kind == Kind::High,
                    "label": label,
                })
            })
            .collect();

        json!(rows)
    }
}

/// The nth label: **A to Z, then AA, AB, and on.**
///
/// ## Why not just add to `b'A'`
///
/// It was `char::from_u32(b'A' + n - 1)`, which is right for twenty-six and
/// quietly wrong after: the 27th comes out as `[`, the 30th as `^`, the 40th
/// as `h`. There was a fallback for an invalid character and it never fired,
/// because those ARE valid characters — just not letters.
///
/// Unreachable at ten of each, and reachable the moment he asks for more:
/// `anchors XAUUSD 30 3` is a command he has been given. Found on the
/// 8 September read-back rather than by seeing `^` on a chart.
fn letter(nth: u32) -> String {
    let mut left = nth;
    let mut out = String::new();

    while left > 0 {
        let step = (left - 1) % 26;

        out.insert(0, char::from(b'A' + step as u8));
        left = (left - 1) / 26;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::letter;

    #[test]
    fn it_counts_through_the_alphabet() {
        assert_eq!(letter(1), "A");
        assert_eq!(letter(26), "Z");
    }

    /// **Past Z it must stay letters.** It used to give `[`, `^` and `h`.
    #[test]
    fn past_z_it_carries_rather_than_running_into_punctuation() {
        assert_eq!(letter(27), "AA");
        assert_eq!(letter(28), "AB");
        assert_eq!(letter(52), "AZ");
        assert_eq!(letter(53), "BA");

        for n in 1..=200 {
            let out = letter(n);

            assert!(
                out.chars().all(|c| c.is_ascii_uppercase()),
                "label {n} came out as {out:?}"
            );
        }
    }

    /// **Every label is different**, or two buttons name the same point.
    #[test]
    fn no_two_are_the_same() {
        let all: Vec<String> = (1..=200).map(letter).collect();
        let mut sorted = all.clone();

        sorted.sort();
        sorted.dedup();

        assert_eq!(sorted.len(), all.len());
    }
}
