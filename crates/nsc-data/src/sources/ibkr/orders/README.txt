orders/ — placing trades at IBKR
================================


WHAT THIS FOLDER IS FOR

  Sending a trade, reading the balance and open positions, and the kill
  switch that closes everything. Added 27 December 2026.


THE STOP GOES IN WITH THE ENTRY

  One trade is three orders -- in, target, stop -- sent as a BRACKET. IBKR
  holds the entry until the other two have arrived and only then sends all
  three. A bot that died between "bought" and "now the stop" would leave a
  trade with nothing under it. The bracket makes that impossible.


NOTHING HERE RETRIES AN ORDER

  A candle request that times out is asked again. An order that times out
  may have gone through -- asking again could open the trade twice.


PRICES ROUND TOWARD THE ENTRY

  IBKR refuses a price off its grid (gold in cents, pairs in 0.00005). Every
  price is rounded toward the entry, so rounding can only ever risk a little
  LESS than planned, never more.


THE FILES

  mod.rs       The front door.
  bracket.rs   Bracket, and the three orders it becomes.
  tick.rs      The price grid and the size step per instrument.
  send.rs      place, balance, held, close_everything.
  tests.rs     Six. None needs a broker.
  README.txt   This file.
