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


THE ONE THAT MATTERS: LOCAL, NOT HIGHEST

  A candle is a peak when it is the highest WITHIN `apart` CANDLES OF ITSELF,
  wherever that is on the page. A peak halfway up a rally counts, even though
  a dozen candles to its right are taller.

  IT WAS THE HIGHEST CANDLES FIRST, and he saw what was wrong with it the
  moment he looked at the picture: "there are still so many higher lows that
  we have not marked."

  On a rising chart the lowest lows are all bunched in the dip at the left.
  Every one of them gets offered and not one is useful -- because an uptrend
  line is drawn through HIGHER lows, and a higher low is nowhere near being
  the lowest. The line he actually trades could not be drawn at all.

  a_rising_chart_offers_its_higher_lows is that test, and its mirror
  a_falling_chart_offers_its_lower_highs.

  THE LOCAL TEST ALSO SOLVES THE ORIGINAL PROBLEM. The five highest BARS are
  nearly always five bars of one peak -- five ways to press the same point.
  Only one candle in any window can be the highest in it, so that cannot
  happen. it_offers_peaks_rather_than_bars_of_one_peak still pins it.

  RANKED BY PROMINENCE WHEN THERE ARE TOO MANY, not by price. A flat stretch
  is full of local highs -- every little wiggle is the highest within a few
  candles of itself -- and ranked by price they fill the list while a real
  swing high further along gets one place.

  Prominence is how far price travelled away from the pivot. It is the
  difference between a candle that IS a local high and one that LOOKS like a
  high, which is what he was pointing at when he said some were left unmapped.

  ANY TWO ARE A VALID PAIR. Letters and numbers are two names, not two kinds.
  It was written as a warning that mixing them was probably a mis-tap, and he
  corrected it: "there will be times I tell you we are drawing from 4 right
  down to E". A line cutting across a range from a low to a high is a line he
  draws.

  HOW MANY APPEAR DEPENDS ON THE CHART, which is what he asked for. A quiet
  stretch holds three peaks and offers three. The count is a ceiling, not a
  quota.


TWO SMALLER DECISIONS, BOTH DELIBERATE

  A TIE KEEPS THE OLDER CANDLE. A flat top offers its left edge, which is
  where the eye puts the peak and where a line drawn by hand would start.

  THEY COME BACK OLDEST FIRST. The search finds them best-first, so the sort
  at the end is real work, not luck. He reads a chart left to right and the
  letters have to run that way.
