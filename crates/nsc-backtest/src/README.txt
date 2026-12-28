nsc-backtest — the simulator
============================


WHAT THIS CRATE IS FOR

  Running each strategy in config/setups.toml over years of saved candles,
  each on its own account, and saying how it did:
  win rate, average R per trade, the worst losing run, and what $10,000
  became at 1% a trade.

      cargo run -p nsc-backtest              every pair
      cargo run -p nsc-backtest -- XAUUSD    one pair

  It reads data/history/ -- fill it first with
  `cargo run -p nsc-work-man --bin history` while TWS is running.


THE SAME CODE AS THE LIVE BOT

  The setup is nsc_strategy::setups::find. The stop, target and size are
  nsc_strategy::trade. Risk and reward come from config/trading.toml, the
  file the live bot reads. Nothing here has a rule of its own.

  If the two ever disagree, the simulation measures something the bot does
  not do -- and it will not look broken. It will look better.


NOTHING FROM THE FUTURE

  Every place it could leak checks itself (guards.rs). A leak stops the run
  with LOOKAHEAD DETECTED and no numbers at all:

    - the candles handed to `look` end at the candle being judged
    - zones are sized off higher-timeframe candles that had CLOSED by then
    - swings are only used from the candle they became known on
    - a trade is followed from the candle AFTER its entry

  Stop and target inside one candle is AMBIGUOUS -- a candle does not say
  which came first -- and is left out of the numbers rather than guessed.


ONE WARNING THAT NO CODE CAN FIX

  His levels were drawn recently, by someone who could see this history. A
  level where price turned in 2024 looks good in 2024. The report says so
  every time. Treat the result as the best case.


THE FILES

  lib.rs       The front door.
  main.rs      The program: read config and files, walk, report.
  report.rs    What it prints.
  history.rs   Reading data/history/*.csv.
  bands.rs     His zones, sized as they were at each moment.
  guards.rs    BacktestError, and LookaheadDetected.
  walk/        One pair, one timeframe: look, plan, follow, repeat.
                 trade.rs   Trade, and how it ended
                 follow.rs  stop first, target first, or both in one candle
                 excursion.rs  how far price ran each way, in R
                 run.rs     the walk itself
  book.rs      The money: one account, 1% a trade, the day limit.
  tally.rs     Win rate, average R, worst run, worst drawdown.
  ran.rs       What a 1R, 1.5R, 2R or 3R target WOULD have made on the
               same trades, and the close calls on the stop.
  rules.rs     config/backtest.toml -- cost, warmup, window, timeframes,
               and hold_back_from: the newest months, kept unseen.
  tests/       Twenty-three.

  CHECKED ON RANDOM PRICES, 27 December 2026: five years of made-up gold,
  every strategy came out between -0.21 and +0.09 R a trade. A random walk
  has no edge to find, so near zero is the right answer -- a simulator
  that found one there would be reading the future.
  README.txt   This file.
