# docs/

Everything about this project that is not code.

**Click a link below to see the design.** Each one is published on the web and
also kept in this repo — so it can still be changed when the thing it describes
changes.

---

## What you can send the bot

[`telegram.md`](telegram.md)

Every command, what comes back, and what arrives without being asked for.
`/level`, `/remove`, `/restore`, Undo — and the seven cards that turn up on
their own.

Start here if the question is "how do I use it" rather than "how does it work".

---

## Running it on a server

[`hosting.md`](hosting.md)

The bot, its database and IB Gateway on one Linux server — Oracle Cloud's
free ARM one, step by step — so the Mac can be switched off. Paper first.

---

## Bugs

[`bugs/`](bugs/)

One file per bug: what happens, how bad it is, how to fix it. 🔴 🟠 🟡

---

## The design

### [Broker to Telegram →](https://claude.ai/code/artifact/1093ff9f-f3b3-4af7-afd5-6377629ea1dd)

**The whole of phase one on one page. Start here.**

- The **two lanes** — the price watcher on every tick, the analysis on closed
  candles only — and the gate between them
- **What sits inside each stage**, eight cards, no arrows
- **Where your rules live** — the six layers a setup has to survive, and why
  reversal, breakout and trend are the same six answered differently
- **What lands on your phone**, an alert and a signal side by side
- **The build order**, and what each step proves before the next one starts

Source: [`diagrams/plan.html`](diagrams/plan.html)

### [One Door, Eight Pairs →](https://claude.ai/code/artifact/475ba411-e3c9-4d1e-8bb1-83591bd4e47e)

**Step 2, designed.** The pairs become a file you edit, the feed hides behind
one interface so a second one can be added without a rewrite, and the requests
go into a queue instead of a burst.

The reason for the queue is the finding on that page: **Friday 21:00 UTC is the
worst moment of the week.** The hour, the 4-hour, the day and the week all end
on the same second — 32 requests against a limit of 8 a minute. Nothing would
crash; the candles would just be missing.

Source: [`diagrams/step-two.html`](diagrams/step-two.html)

### [How Close Counts →](https://claude.ai/code/artifact/33596afc-e645-4d74-be82-4206c57a8273)

**Settled: the alert fires on a one-pip touch.** Measured on gold, the pound
and the euro.

It looked like a choice between a fixed number of pips and a share of the
band. It was neither — **the band is already the early warning**. Half his
gold weekly band is about three hours of movement from the line he drew, and
half the pound's is six. Reaching further out on top of that fired *nine hours
early* on the pound.

So the pip is for **rounding**, not warning: price at 4132.60 against a top of
4132.57 has touched it. And it comes from each pair's `digits`, so there is
nothing to set when a new pair arrives.

The page also keeps the mistake: the first measurement was taken on a Saturday
and the weekend candles said the market was calm when it was shut. It flipped
the answer once already.

Source: [`diagrams/how-close.html`](diagrams/how-close.html)

### [The clock, not the stamp →](https://claude.ai/code/artifact/9088bc46-0abf-4d19-b33e-7f3ba4d2895a)

Why a candle's timestamp does not say when it became true. A 4-hour candle
running 21:00 to 01:00 is stamped 21:00 — but nobody knew what it would do
until 01:00.

Comparing stamps fails **both ways**: 4-hour readings arrive four hours early,
and 15-minute swings that plainly happened get thrown out.

**Still true.** It was drawn for the version of this project that was cleared
out, and the rule it argues is the one `Bar::finished_by` obeys today.

Source: [`diagrams/clock-not-stamp.html`](diagrams/clock-not-stamp.html)

---

## What the feed actually sends

[`worksheets/twelve-data.md`](worksheets/twelve-data.md)

Not a picture, but it is the thing to check a number against. Every line was
measured by making the request and reading the reply, not read off their
documentation.

Where their day ends, why the newest candle is always still forming, the two
different meanings of the datetime field, and the weekend candles that are
noise.

---

## The cards, as they were last drawn

Written fresh every time the bot runs. Not in git — they are output.

Every card is written twice: as the picture that went to Telegram, and as the
same page with real numbers in it.

| | |
|---|---|
| `preview/alert-XAUUSD.png` | price reaching a zone |
| `preview/close-1h-XAUUSD.png` | what a candle did there |
| `preview/heartbeat.png` | a day that said nothing else |

**Open the matching `.html` in Chrome.** Edit the template and its
`assets/card/<name>.css`, refresh, see the change — no rebuild, no Rust, no
waiting for the market.

Or draw one on demand, which is faster:

```sh
cargo run -p nsc-work-man --bin cards -- XAUUSD 4120
```

That loop is the whole reason the design lives in HTML.

---

## Keeping this true

**A picture of a rule that has since changed is worse than no picture, because
it gets believed.**

When a rule changes, come back here. Either update the page and republish it to
the same address, or say underneath it what replaced it.

That is not a hypothetical. An earlier diagram in this project described a
swing rule that had already been replaced, and it sat there being wrong.
