setups/ — the strategies
========================


WHAT THIS FOLDER IS FOR

  Six strategies, each answering one question about one candle: buy, sell,
  or nothing. Added 27 December 2026.

    zone       his four shapes inside his zones            LIVE
    wick       hammer family, its wick in one of his zones
    fib        a pullback to 38.2/50/61.8 in a trend, with a candle shape
               in the trend's direction on that same candle
    double     double top / bottom, first close through the neckline
    shoulders  head and shoulders / inverse, likewise
    triangle   the three triangles, first close out

  ONLY `zone` TRADES LIVE. The rest run in the simulator, each on its own.
  Combining them, and putting any live, comes after their numbers are read.


ONLY THE DIRECTION AND THE CANDLE

  The stop, the 2R target and the size are trade/, the same for all six.
  So when one strategy beats another, it is the ENTRY that won.


THE TREND IS THE ONE BEFORE THE CANDLE

  Every strategy that reads the trend reads it up to the candle BEFORE the
  one being judged. A big candle must not be allowed to set the trend it is
  then judged against.


THE FILES

  mod.rs       The front door.
  strategy.rs  The six, by name.
  find.rs      Context (all a strategy may see), Setup, and find().
  rules.rs     config/setups.toml -- which to test, Fib ratios, chart fit.
  tests.rs     Three.
  README.txt   This file.
