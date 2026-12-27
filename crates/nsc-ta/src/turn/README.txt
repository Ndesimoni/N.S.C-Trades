turn/ — the hammer family
=========================


WHAT THIS FOLDER IS FOR

  Naming a long-wick candle by the trend that came before it. Added
  27 December 2026, once swings and trend were back.

    long LOWER wick after a DOWNtrend   hammer           bullish
    long LOWER wick after an UPtrend    hanging man      bearish
    long UPPER wick after an UPtrend    shooting star    bearish
    long UPPER wick after a DOWNtrend   inverted hammer  bullish

  A hammer and a hanging man are the same candle. Without the trend the
  only honest name is "long lower wick", which is all the bot said before.


THE TREND IS THE ONE BEFORE THE CANDLE

  Handed in by the caller. Letting the candle vote on the trend it is read
  against is circular -- a big hammer could turn its own downtrend into
  "neither" and name itself nothing.


THE FILES

  mod.rs       The front door.
  finding.rs   Turn, and turning().
  tests.rs     Six.
  README.txt   This file.
