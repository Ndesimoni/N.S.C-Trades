fib/ — Fibonacci retracement
============================


WHAT THIS FOLDER IS FOR

  Drawing the retracement levels on the last move, the way BabyPips draws
  them, and saying which level a candle reached. Added 27 December 2026.

    uptrend    from the swing low to the most recent swing high
    downtrend  from the swing high to the most recent swing low

  Which ratios (38.2, 50, 61.8) and how close counts as touching live in
  config/setups.toml, not here.


ONLY SWINGS KNOWN AT THE MOMENT

  A swing high confirmed two candles from now cannot end today's leg. The
  test a_high_not_yet_known_is_not_the_end_of_the_leg holds that.


A FALL THROUGH THE START IS NO PULLBACK

  If price goes back past where the move began, the move is undone. There
  is no retracement to buy -- the trend has ended.


THE FILES

  mod.rs       The front door.
  leg.rs       Leg, the levels on it, and which one a candle touched.
  tests.rs     Seven.
  README.txt   This file.
