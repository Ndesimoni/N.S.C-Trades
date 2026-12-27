card/ — turning candles into a picture
======================================


WHAT THIS FOLDER IS FOR

  Putting real numbers into an HTML template and asking Chrome to take a
  photograph of it.

  THE DESIGN IS NOT IN HERE. It is in assets/card/*.html. Open one, change
  it, run the bot — the next message picks it up. No rebuild, no Rust.

  This folder only does the plumbing between the two.


THE FILES

  mod.rs      The front door.

  fill.rs     Reads a template, puts the numbers in, works out how tall it
              is, and hands it to Chrome. Start here. Every card goes through
              its `draw`.

  alive.rs    The heartbeat card. Works out its own height, because it grows
              a row per pair.

  live.rs     The armed card — a level he just sent is being watched.

  setup.rs    THE SETUP CARD -- rung 3. Two candles on the band, and the one
              sentence nsc-strategy wrote. Fixed height: it does not grow.

  expect.rs   THE BANK CARD -- where the desks expect his pairs to go. A row
              per pair, and either all four quarters or one with how far it
              moves. THE FIRM COUNT IS A COLUMN, not a footnote: one desk and
              thirty look identical in a table of prices otherwise.

  listing.rs  THE CALENDAR CARD — everything today, or everything left this
              week. A different shape from soon.rs on purpose: this is a list,
              so every row carries its own time and the forecast is left off.
              Eighteen rows of numbers is a spreadsheet, and he reads it on a
              phone. Grows a heading per day on the week's list and none at
              all on today's.

  soon.rs     THE NEWS CARD. What is about to print on the economic calendar.
              Grows a row per release, so it works out its own height the way
              alive.rs does — and its numbers are pinned in news.css rather
              than left to the content, because they drifted once and the card
              went out headed "4 releases" with three on it.

  wrong.rs    The trouble card — the bot itself, not the market.

  zone.rs     THE ZONE CARDS, and the facts they are told. What a zone card
              needs is nothing like a candle chart — a band, and either a
              price or one candle — so it keeps its own.

              THE ZONE CARDS. Which zones price was already in when
              watching resumed,
              and a candle that touched one having finished (rung 2). Their
              own file because what they are told is nothing like a chart: a
              band, and either a price or one candle.

  facts.rs    Turns CANDLES into the numbers a template can read. Nothing in
              here knows about colours or layout, and nothing in a template
              works out a price.

  chrome.rs   Runs Chrome headless, clears the last picture out of the way
              first, then cuts the white strip off the bottom. WHICH Chrome
              is CHROME_PATH in .env (the Mac's own when unset), and
              CHROME_FLAGS adds the two switches Chromium needs in Docker.

  error.rs    CardError. A missing template is settled; a disk busy for a
              moment is not.

  tests/      Fourteen tests, on what has actually gone wrong. Split three
              ways: the height read off a template, the words that go under a
              picture, and what must never travel on a card.

  README.txt  This file.


TWO THINGS THAT HAVE CAUGHT US, BOTH NOW PINNED BY TESTS

  1. THE HEIGHT LIVES IN THE TEMPLATE

     At the top of each card's CSS:

         --card-height:647px;

     It is in the card's OWN CSS — assets/card/<name>.css — which is dropped
     in after style.css and therefore wins.

     fill.rs reads it AFTER the facts have gone in, which is what lets the
     heartbeat have a height that depends on how many pairs are on it.

     The tests assemble a card the same way fill.rs does, style then own then
     markup. They used to read the .html alone, and when the styling moved
     into <name>.css they both passed on a file that no longer held the number
     they were checking. Two failed the moment the move happened, which is
     what they are for.

     Chrome screenshots a WINDOW, not a page, so something has to say how
     tall. The file being designed is the honest place for it — two numbers
     in two files drift apart, one does not.

     THE LAST ONE WINS, which is what the browser does. style.css sets a
     shared height and is dropped in at the top of every template, so a card
     that wants its own says so further down. alert.html is the first to do
     it — an alert has one thing to say and chart height would send half a
     screen of white.

     The height was held in Rust first. It clipped the footer four times.

  2. ROUNDING HAPPENS ON THE WAY OUT, AND NOWHERE ELSE

     The feed sends gold as 4385.59525. Gold is quoted to two decimals.

     facts.rs rounds every price to the instrument's own precision as it
     hands it over. Let all five through and a card reads like a debug dump
     rather than a signal.

     That is also the only place a price becomes a float, because JSON has no
     other kind of number. Everything before it is Decimal.


THE TRAP IN chrome.rs

  CHROME ALWAYS LEAVES 87 PIXELS OF WHITE.

  It hands the page a viewport 87px shorter than the window asked for, and
  paints the rest white. Measured, not guessed: ask for 600 and the page gets
  513; ask for 900 and it gets 813.

  So the window is asked for 87 taller and the strip is cut off afterwards.
  The old headless mode did not do this, and it has been removed from Chrome.

  BOTH PATHS MUST BE ABSOLUTE. Chrome runs with its own working folder. Give
  it file://preview/chart.html and it reads "preview" as a HOSTNAME, fails to
  reach it, and quietly screenshots its own error page — which then goes to
  Telegram looking like a real card. That has happened.

  And Chrome answers 0 whether it drew your card or its own error page. The
  only honest check is whether a file appeared.

  WHICH MEANS THE LAST PICTURE HAS TO BE CLEARED FIRST. One was already there,
  left by the last card of the same kind — so a failed draw left the old
  picture in place, passed the check, and would have gone out with today's
  caption on yesterday's chart.


THE COST OF ALL THIS

  Whatever machine runs the bot needs Chrome installed. Fine on a Mac. A real
  dependency on a server, and worth remembering before it goes anywhere but a
  laptop.


CHROME IS NEVER GIVEN A PROFILE FOLDER
======================================

  Left alone, headless Chrome makes its own throwaway profile, draws, and
  exits in about two seconds.

  Point it at a folder of our own with --user-data-dir and it writes the
  picture and then NEVER EXITS. The call waiting on it waits for good, and
  because that call blocks, the bot stops answering ANYTHING -- not /status,
  not /help, not a level he sends. Nothing in any log says why.

  That was tried here, as a fix for a profile clash that turned out not to
  exist. The real clash was two copies of the bot writing the same card file,
  which is inbox/hearing.rs's problem now.

  If you are ever tempted by --user-data-dir again: time it, and check the
  process EXITS. The picture appearing is not the same as Chrome finishing --
  that is exactly how this got missed the first time.


CHROME GETS A DEADLINE  (waiting.rs)
====================================

  One minute, then it is killed. A card takes about two seconds, so a minute
  is far past generous -- and it is not "forever", which is what it had.

  The guard exists because the failure above had no symptom worth the name.
  The bot was up, the log was clean, and every single thing he sent it went
  unanswered.

  waiting.rs holds it, with three tests: that something which
  will not finish is stopped, that it is really killed rather than just given
  up on, and that something finishing normally still hands back what it said.
  They use `sleep` rather than Chrome, so they need nothing installed.

  Its stderr is read on its own thread WHILE it runs. A pipe holds about 64k,
  and left unread until the process exits, a Chrome saying more than that
  would block trying to say it -- and then never exit. Same shape as the bug
  above.


A FILE APPEARING IS NOT A PICTURE

  Chrome answers 0 whether it drew the card, drew its own error page, or drew
  nothing at all. So the file itself is the only honest check.

  `out.exists()` was that check and it was not enough. Chrome CREATES the file
  before it writes to it, so a run that gave up left nought bytes behind and
  the check passed. What came back was the image reader failing on an empty
  file -- "unexpected end of file" -- which reads like a disk fault rather
  than like Chrome refusing to start.

  It checks the size now.


HOW MANY CANDLES A CHART DRAWS

  200 on the run, 45 on the close-up, EVERY PAIR AND EVERY CHART.

  Decided inside render() and render_ringed(), not by whoever calls them.
  There are four callers and each used to slice for itself -- so one of them
  did not. review/picture.rs, the chart he gets when he ASKS for one, drew
  whatever came back from the feed: it asks IBKR for 150 candles, IBKR reads
  that as a span of DAYS, and fourteen days of hourly forex arrived as over
  three hundred. He spotted it on AUD/USD, 1 September 2026.

  A rule every caller has to remember is a rule one of them will forget.


ONE PICTURE, NOT THREE

  stacking.rs joins the run, the close-up and the setup card into a single
  image.

  IT EXISTS BECAUSE OF A TELEGRAM LIMIT. Buttons cannot go on a group of
  photos -- only on a single one. He wants the tick and the cross under all
  three pictures: "it should all be on one card, and then the take or the skip
  under."

  One image is the only shape Telegram allows that in.

  WHAT IT COSTS: the result is tall, so the chat feed shows it small until he
  taps it. That is the trade for having everything in one place with the
  buttons attached, and it is the trade he asked for.
