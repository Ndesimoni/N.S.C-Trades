chart/ — chart patterns
=======================


WHAT THIS FOLDER IS FOR

  Double tops and bottoms, head and shoulders (and inverse), and the three
  triangles -- built from swings, signalled on the breakout. Added
  27 December 2026, at his word, from the BabyPips cheat sheet.


THE BREAKOUT IS A CLOSE, AND ONLY THE FIRST

  BabyPips' entry for all of them: a candle CLOSING through the line. Only
  the first such close counts, so a pattern breaks once. The test
  it_breaks_once_not_on_every_candle_below holds that.


TWO DECISIONS THE CHEAT SHEET LEAVES OPEN

  THE HEAD-AND-SHOULDERS NECKLINE IS FLAT, AT THE LOWER TROUGH. BabyPips
  draws a line through both troughs, which can slope. The lower trough is
  the stricter test: a close below it is below both.

  A NEW EXTREME UNDOES THE PATTERN. Price going above both tops after the
  second one is a new high, not a double top.

  How equal "equal" is, and how long after the pattern a breakout still
  counts, are config/setups.toml [chart].


THE FILES

  mod.rs        The front door.
  found.rs      Chart, Breakout, Fit, and the shared breakout test.
  double.rs     Double top and bottom.
  shoulders.rs  Head and shoulders, and the inverse.
  triangle.rs   Ascending, descending, symmetrical.
  tests/        Sixteen, one file per pattern.
  README.txt    This file.
