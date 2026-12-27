trade/ — turning a signal into a trade
======================================


WHAT THIS FOLDER IS FOR

  A signal says "buy gold here". This folder answers the rest: where the
  stop goes, where the target goes, how many ounces, and whether a trade may
  open at all today.

  Added 27 December 2026, at his word. The project rule against trading code
  was lifted the same day.


STILL PURE

  No broker, no clock, no balance lookup. The live bot hands in the real
  balance and exchange rate; the simulator hands in its own. Both get the
  same plan from the same numbers. If this folder ever asks IBKR anything,
  the simulation stops describing the bot.


THE RULES, AS SHIPPED (config/trading.toml)

  Stop       past the most recent swing on the far side of the entry, plus
             0.25 normal candles. Never closer than 0.5, refused past 4.
  Target     2 times the stop distance.
  Size       so that a loss at the stop costs 1% of the account. Rounded
             DOWN to the broker's step, so it can only risk less.
  Day        stops at 3% lost. One trade per pair.
  Auto       starts OFF on every start, so a crash never resumes trading.


THE FILES

  mod.rs       The front door.
  plan.rs      Side, Plan, and where the stop and target go.
  size.rs      The position size from the money at risk.
  guard.rs     Book (what today looks like) and whether a trade may open.
  no_trade.rs  Every reason the answer was no. Each is saved, not dropped.
  rules.rs     The settings, read and range-checked at start.
  tests/       Twenty: plan, size and guard.
  README.txt   This file.
