desk/ — the trading desk
========================


WHAT THIS FOLDER IS FOR

  Turning a setup into a real trade at IBKR when auto is on, and the
  Telegram commands that control it. Added 27 December 2026.

    /auto on     trade every setup
    /auto off    send setups, trade nothing
    /risk 1.5    percent of the account a loss at the stop costs (max 3)
    /trading     the settings, the balance, what is open
    /stop        THE KILL SWITCH: auto off, cancel all, close all at market


AUTO STARTS OFF ON EVERY START

  Whatever config/trading.toml says. A crash, a reboot or TWS dropping out
  brings the bot back watching, not trading. He turns it on.


WHAT A TRADE IS

  INSIDE THE ZONE ONLY. An amber "close to it" setup is a card, never a
  trade.

  Entry at market on the setup candle's close. Stop past the most recent
  swing on the far side, plus a quarter of a normal candle. Target at 2x the
  stop distance. Size so a loss at the stop costs /risk percent of the
  balance IBKR reports. All three sent together as one bracket.

  The maths is nsc-strategy::trade, the SAME code the simulator will run.
  Nothing in here decides a price.


THE DAY LIMIT

  The first trade considered each UTC day records the balance. Once the
  balance is 3% under it -- open trades counted -- the next setup is
  refused and AUTO TURNS ITSELF OFF. It does not turn itself back on.


ASSUMES A US-DOLLAR ACCOUNT

  Sizing converts the pair's quote currency to dollars. A non-dollar account
  would size every trade wrongly.


THE FILES

  mod.rs       The front door.
  state.rs     The one copy of the switch, the risk and today's opening.
  act.rs       One signal into one trade, or the reason not, told to him.
  commands.rs  The five commands.
  tests.rs     Six, on reading the commands.
  README.txt   This file.
