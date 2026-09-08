//! A chart he asked to see.

use std::path::Path;

use anyhow::Result;
use nsc_core::levels::{Pair, Timeframe, load_pair, with_slash};

use super::super::talking::say;
use super::sending::{draw, sent};
use crate::places::PREVIEW;
use crate::review::Drawn;

/// Draws a pair on whichever chart he asked for, because he asked for it.
///
/// **Nothing was saved to get here**, so a failure is only a failure to draw.
/// It says so plainly rather than borrowing the wording from `landed`, which
/// would tell him his levels are safe when he never sent any.
pub async fn of_pair(
    client: &reqwest::Client,
    token: &str,
    folder: &Path,
    name: &str,
    chart: Timeframe,
) -> Result<()> {
    let file = folder.join(format!("{name}.toml"));

    // **A pair that is not there and a pair that will not parse are different
    // problems**, and they used to get the same sentence. One means he has
    // never set that pair up; the other means a file he has is broken, and
    // only the second is something to go and look at.
    if !file.exists() {
        let words = format!(
            "<b>{}</b> is not set up, so there is nothing to chart.\n\n\
             Send /level to add it and draw your first line on it.",
            with_slash(name),
        );

        return say(client, token, &words, None).await;
    }

    let Ok(pair) = load_pair(&file) else {
        return say(client, token, "That pair's file will not read.", None).await;
    };

    let out = Path::new(PREVIEW).join("asked-for.png");

    match draw(&pair, chart, &out).await {
        Ok(drawn) => {
            let caption = caption(&pair, chart, &drawn);
            sent(client, &drawn, &caption).await
        }
        Err(trouble) => {
            println!("  -> Could not draw {name}: {trouble:#}");

            let words = format!(
                "Could not draw the {} chart for <b>{}</b> just now. Try again in a minute.",
                chart.name(),
                with_slash(name),
            );

            say(client, token, &words, None).await
        }
    }
}

/// What to say over the picture.
///
/// **It says when the chart is empty of levels.** 150 four-hour candles is
/// about twenty-five days, so a weekly level drawn two years ago is nowhere
/// near it. Without this the picture looks like the bands failed to draw.
pub(super) fn caption(pair: &Pair, chart: Timeframe, drawn: &Drawn) -> String {
    let head = format!("📈 <b>{}</b> — the {} chart.", pair.symbol, chart.name());

    match (drawn.on_it, drawn.altogether) {
        // ── NO LEVELS AT ALL, AND IT HAS TO SAY SO ──
        //
        // He found this on 8 September 2026: ask for a chart of a pair you
        // have not drawn on, and a plain picture comes back saying nothing.
        //
        // It used to fall through the arm below, because nought levels on the
        // chart out of nought levels altogether is "all of them are on it" —
        // arithmetically true and useless. **A silent chart is exactly what a
        // pair with every level on it looks like**, so the one case where
        // something is missing was the one case he could not see.
        (_, 0) => format!(
            "{head}\n\nYou have no levels on this pair yet. \
             Send /level to draw one.",
        ),

        // **Everything he has is on it**, which is the ordinary answer on a
        // weekly.
        (on_it, all) if on_it == all => head,

        (0, 1) => {
            format!("{head}\n\nYour level is outside what this chart covers. Try the weekly.")
        }

        (0, all) => {
            format!("{head}\n\nNone of your {all} levels reach this far in. Try the weekly.")
        }

        (on_it, all) => format!(
            "{head}\n\n{on_it} of your {all} levels {} on it. The rest are outside what it covers.",
            if on_it == 1 { "is" } else { "are" },
        ),
    }
}
