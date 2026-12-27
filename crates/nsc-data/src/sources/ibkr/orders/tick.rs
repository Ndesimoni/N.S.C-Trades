//! The broker's grid: the smallest price move and the smallest size.
//!
//! IBKR refuses a stop at 1.370037 on a pair that moves in 0.00005s. It does
//! not round for you — the whole bracket is rejected.

use rust_decimal::Decimal;

fn metal(symbol: &str) -> bool {
    ["XAU", "XAG", "XPT", "XPD"]
        .iter()
        .any(|m| symbol.starts_with(m))
}

/// The smallest price step. Gold moves in cents; yen pairs in half a pip;
/// every other pair in half a pip at the fifth decimal.
pub fn tick_for(symbol: &str) -> Decimal {
    if metal(symbol) {
        Decimal::new(1, 2)
    } else if symbol.ends_with("JPY") {
        Decimal::new(5, 3)
    } else {
        Decimal::new(5, 5)
    }
}

/// The smallest size the bot will trade in. 1 ounce of gold; 1,000 units of
/// a currency. Under 20,000 IBKR fills forex as an "odd lot" at a slightly
/// worse price, which is a cost, not a refusal.
pub fn step_for(symbol: &str) -> Decimal {
    if metal(symbol) {
        Decimal::ONE
    } else {
        Decimal::new(1000, 0)
    }
}

/// Puts a price on the grid, rounding **toward the entry** every time.
///
/// A stop rounded away from the entry risks a fraction more than the 1% the
/// size was worked out for. Toward the entry risks a fraction less, and a
/// target rounded toward it is a fraction easier to reach. Neither direction
/// can make the trade riskier than planned.
pub fn onto_grid(symbol: &str, price: Decimal, buy: bool, is_stop: bool) -> Decimal {
    let tick = tick_for(symbol);
    let steps = price / tick;

    // Buy: stop is below (round up toward entry), target above (round down).
    // Sell: the mirror.
    let up = buy == is_stop;
    let whole = if up { steps.ceil() } else { steps.floor() };

    whole * tick
}
