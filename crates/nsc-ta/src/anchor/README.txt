anchor/ — where a trendline is allowed to start
===============================================


WHAT THIS FOLDER IS FOR

  He draws a trendline by clicking two points on his chart. Those points are
  never arbitrary: they are a candle's HIGH, or a candle's LOW.

  So the bot marks the notable ones with a letter, sends him the chart, and he
  taps two. The line is drawn between them.

          Ⓒ
     Ⓐ   ╱╲              Ⓔ
     ╱╲  ╱  ╲   Ⓑ       ╱╲          highs, above the candles
    ╱  ╲╱    ╲ ╱  ╲    ╱  ╲
   ╱          ╲    ╲──╱    ╲
        ⓵            ⓷       ⓸      lows, below

  He types nothing and reads no prices off a picture. Every anchor is a real
  candle's own number, which is exactly what his chart snapped the line to
  when he drew it by hand.


THIS IS NOT SWINGS COMING BACK

  Swings were taken out on 29 August 2026 at his word, and they went for a
  reason: they fed chart patterns. The bot decided, from geometry, that
  something was worth a message.

  NOTHING HERE EVER REACHES A DECISION. It picks candidates for a picture, he
  chooses between them, and what he chooses is a level HE drew. The bot's
  opinion of which peaks matter never leaves the keyboard.

  That is the line to hold. The moment anything in here feeds a signal, it has
  become swings again under a different name.


THE FILES

  mod.rs       The front door.

  finding.rs   The peaks and troughs worth offering, and the spacing rule
               that makes them peaks rather than bars.

  tests.rs     Seven, and one of them is the point of the folder.

  README.txt   This file.


THE ONE THAT MATTERS: SPACING

  The five highest bars on a chart are nearly always five bars of ONE peak.

  Offered as five buttons they would be five ways to pick the same point --
  and the peak two hundred candles back, which is the one he wants for a
  trendline, would not be on the list at all.

  So it takes the highest, then refuses anything within `apart` candles of
  something already taken, and keeps going.

  it_offers_peaks_rather_than_bars_of_one_peak is that test. Take the spacing
  out and it goes red.


TWO SMALLER DECISIONS, BOTH DELIBERATE

  A TIE KEEPS THE OLDER CANDLE. A flat top offers its left edge, which is
  where the eye puts the peak and where a line drawn by hand would start.

  THEY COME BACK OLDEST FIRST. The search finds them best-first, so the sort
  at the end is real work, not luck. He reads a chart left to right and the
  letters have to run that way.
