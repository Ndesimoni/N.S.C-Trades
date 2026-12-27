//! /auto, /risk, /trading and /stop.

use anyhow::Result;
use nsc_data::sources::ibkr::IbkrConnection;
use rust_decimal::Decimal;

use super::state::with;
use crate::inbox::talking::say;

/// What he typed, if it is one of these.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Asked {
    Auto(bool),
    Risk(Decimal),
    BadRisk,
    Trading,
    Stop,
}

pub(super) fn read(text: &str) -> Option<Asked> {
    let mut words = text.split_whitespace();
    let first = words.next()?.to_ascii_lowercase();
    let second = words.next().map(str::to_ascii_lowercase);

    match (first.as_str(), second.as_deref()) {
        ("/auto", Some("on")) => Some(Asked::Auto(true)),
        ("/auto", Some("off")) => Some(Asked::Auto(false)),
        ("/risk", Some(n)) => Some(
            n.trim_end_matches('%')
                .parse()
                .map_or(Asked::BadRisk, Asked::Risk),
        ),
        ("/risk", None) | ("/auto", _) | ("/trading", _) => Some(Asked::Trading),
        ("/stop", _) => Some(Asked::Stop),
        _ => None,
    }
}

/// Answers it, if it was one of these. `None` means "not mine".
pub async fn heard(client: &reqwest::Client, token: &str, text: &str) -> Option<Result<()>> {
    let asked = read(text)?;
    Some(answer(client, token, asked).await)
}

async fn answer(client: &reqwest::Client, token: &str, asked: Asked) -> Result<()> {
    let Some(_) = with(|_| ()) else {
        return say(
            client,
            token,
            "Trading is not set up — config/trading.toml did not load.",
            None,
        )
        .await;
    };

    match asked {
        Asked::Auto(on) => {
            with(|d| d.auto = on);
            let words = if on {
                "<b>Auto is ON.</b> Every setup is now traded — stop and target attached. /stop closes everything."
            } else {
                "<b>Auto is OFF.</b> Setups are sent, nothing is traded."
            };
            say(client, token, words, None).await
        }

        Asked::Risk(asked) => {
            let refused = with(|d| {
                let mut trial = d.rules;
                trial.risk_percent = asked;
                match trial.check() {
                    Ok(()) => {
                        d.risk = asked;
                        None
                    }
                    Err(_) => Some(d.rules.max_risk_percent),
                }
            })
            .flatten();

            match refused {
                None => {
                    say(
                        client,
                        token,
                        &format!("Risk is now <b>{asked}%</b> per trade."),
                        None,
                    )
                    .await
                }
                Some(cap) => {
                    let words = format!("Refused: risk must be above 0 and at most {cap}%.");
                    say(client, token, &words, None).await
                }
            }
        }

        Asked::BadRisk => say(client, token, "Send it as a number, like /risk 1.5", None).await,

        Asked::Trading => {
            let (auto, risk, reward) =
                with(|d| (d.auto, d.risk, d.rules.reward)).unwrap_or_default();
            let account = match IbkrConnection::connect_for_orders().await {
                Ok(ibkr) => match (ibkr.balance().await, ibkr.held().await) {
                    (Ok(balance), Ok(held)) => {
                        let open: Vec<String> = held
                            .iter()
                            .map(|h| format!("{} {}", h.symbol, h.units))
                            .collect();
                        format!(
                            "Balance ${}\nOpen: {}",
                            balance.round_dp(2),
                            if open.is_empty() {
                                "nothing".into()
                            } else {
                                open.join(", ")
                            }
                        )
                    }
                    _ => "Could not read the account from IBKR.".into(),
                },
                Err(trouble) => format!("Could not reach IBKR: {trouble}"),
            };
            let words = format!(
                "<b>Auto {}</b> · risk {risk}% · target {reward}R · stop past the last swing\n{account}",
                if auto { "ON" } else { "OFF" }
            );
            say(client, token, &words, None).await
        }

        Asked::Stop => {
            with(|d| d.auto = false);
            let words = match IbkrConnection::connect_for_orders().await {
                Ok(ibkr) => match ibkr.close_everything().await {
                    Ok(n) => format!(
                        "<b>Stopped.</b> Auto is OFF, every order cancelled, {n} position(s) closed at market."
                    ),
                    Err(trouble) => {
                        format!("<b>Auto is OFF</b>, but closing failed: {trouble}. CHECK TWS NOW.")
                    }
                },
                Err(trouble) => format!(
                    "<b>Auto is OFF</b>, but IBKR is unreachable: {trouble}. CHECK TWS NOW."
                ),
            };
            say(client, token, &words, None).await
        }
    }
}
