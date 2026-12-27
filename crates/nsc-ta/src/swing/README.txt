swing/ — swing highs, swing lows, and the trend they make
=========================================================


WHAT THIS FOLDER IS FOR

  Finding the turning points on a chart, and reading the trend from them.
  Fibonacci and the chart patterns are built on top of this.

  Brought back on 27 December 2026, at his word. Built to BabyPips'
  definition so it can be checked against the lesson:

    A swing high is a candle with at least two lower highs on both sides.
    A swing low is a candle with at least two higher lows on both sides.

  "Two" is `strength` in config/swings.toml.


A SWING IS NOT KNOWN WHEN IT PRINTS

  It is known when the second candle to its right CLOSES. Those two candles
  are what prove it. Every swing carries `known_at`, the first candle it may
  be used on.

  Get this wrong and nothing errors. The backtest just looks better than the
  bot can ever trade. adding_later_candles_never_changes_an_earlier_answer is
  the test that holds it.


NOT THE SAME AS anchor/

  anchor/ offers candidates for a picture he picks from, ranked by how much
  they stand out. swing/ feeds decisions, so it follows a published rule
  exactly and nothing is ranked or dropped. They share one rule on purpose:
  a flat top is one peak, at its left edge.


THE FILES

  mod.rs       The front door.

  finding.rs   The swings themselves, and when each became known.

  trend.rs     Up, down, or neither. Up is a higher high AND a higher low.
               A close below the last higher low ends the uptrend at once,
               without waiting for a new swing to confirm it.

  rules.rs     Reads `strength` from config/swings.toml.

  tests/       Twelve. finding.rs holds the "not yet" tests, which are
               the ones that matter. trend.rs holds the trend and config.

  README.txt   This file.
