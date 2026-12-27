# Running the bot on a server

The bot, its database and IB Gateway (IBKR's login-and-API program, without
TWS's charts) all run on one Linux server, so your Mac can be switched off.
This page sets that up on **Oracle Cloud's free ARM server**. Any Linux
server with Docker works the same way.

**Start on the paper account.** Run it there for a week before switching to
live. Everything below assumes paper until the last section.

---

## What runs on the server

```text
  ┌─────────────── one server, one private Docker network ───────────────┐
  │                                                                       │
  │   ib-gateway  ◄──── bot ────►  db (Postgres)                          │
  │   logs in to IBKR   │           saved candles, signals, trades         │
  │                     ▼                                                 │
  │              Telegram (outgoing only)                                 │
  └───────────────────────────────────────────────────────────────────────┘
        nothing on this server is open to the internet except SSH
```

- **No ports are opened to the internet.** The IBKR connection has no
  password and no encryption, so anyone who could reach it could trade your
  account. Only the bot can reach it, inside Docker's private network.
- **Telegram needs nothing open.** The bot asks Telegram for messages; it never
  waits for Telegram to call in.

---

## 1. Create the server (you do this; it needs your card)

1. Sign up at **cloud.oracle.com**. The card is for identity checks. The
   "Always Free" resources are not charged, but check what you create is
   marked **Always Free**.
2. **Compute → Instances → Create instance**:
   - **Image:** Canonical **Ubuntu 24.04** (the aarch64 / ARM one).
   - **Shape:** **VM.Standard.A1.Flex** (Ampere, ARM). **2 OCPUs and 12 GB** is
     plenty. Oracle's free allowance has been stated as up to 4 OCPU / 24 GB;
     check the current Free Tier page.
   - **SSH key:** paste your public key, or let Oracle make one and **download
     it** — you cannot get it again later.
3. **"Out of host capacity"** is common for free ARM servers. Try again later
   or pick another availability domain or region.
4. Note the server's **public IP address**.

> **Oracle can reclaim "idle" free servers.** The bot watches prices all
> day, so it should not look idle. If Oracle ever emails about it, that is
> why.

---

## 2. Log in and install Docker

From your Mac's terminal (replace the key path and IP):

```sh
ssh -i ~/Downloads/oracle-key.key ubuntu@YOUR.SERVER.IP
```

On the server:

```sh
sudo apt-get update && sudo apt-get upgrade -y
curl -fsSL https://get.docker.com | sudo sh
sudo usermod -aG docker ubuntu
exit        # log out and back in, so the docker group takes effect
```

Check it works after logging back in: `docker run --rm hello-world`.

---

## 3. Put the project on the server

```sh
git clone https://github.com/Ndesimoni/N.S.C-Trades.git
cd N.S.C-Trades
git switch trading        # until it is merged into main
```

**Your levels are in `config/pairs/` on your Mac**, and any you added from
Telegram since the last commit are only there. Copy them across from the Mac:

```sh
# run this ON THE MAC, from the project folder
scp -i ~/Downloads/oracle-key.key -r config/pairs ubuntu@YOUR.SERVER.IP:~/N.S.C-Trades/config/
```

---

## 4. The settings file

On the server:

```sh
cp .env.example .env
nano .env
```

Fill in:

| Setting | What to put |
|---|---|
| `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID` | The same as on your Mac |
| `POSTGRES_PASSWORD` | A new one: letters and digits only |
| `DATABASE_URL` | Leave it — the server setup overrides it |
| `TWS_USERID`, `TWS_PASSWORD` | Your IBKR **paper** login |
| `TRADING_MODE` / `GATEWAY_PORT` | `paper` / `4004` |
| `IBKR_HOST`, `IBKR_PORT` | Leave them — the server setup overrides them |

Then lock the file so only you can read it:

```sh
chmod 600 .env
```

---

## 5. Start it

```sh
docker compose --profile server up -d --build
```

The first build compiles the bot and takes **10–20 minutes** on the free
server. Later starts take seconds.

**Watch it come up:**

```sh
docker compose --profile server logs -f bot
```

You want to see, within a minute or two:

```text
Connected to IBKR.
Trading desk ready — auto OFF, risk 1%, target 2R. /auto on to trade.
```

Then send `/status` and `/trading` in Telegram.

**If it says IBKR is unreachable**, look at Gateway's own log:

```sh
docker compose --profile server logs -f ib-gateway
```

The usual cause is a login waiting for **approval on your phone** — open the
IBKR app and approve it.

**Stop the bot on your Mac** once the server's is running. Two copies fight
over Telegram, and each one reports the other as a problem.

---

## Day to day

| To | Run (in `~/N.S.C-Trades` on the server) |
|---|---|
| See the bot's output | `docker compose --profile server logs -f bot` |
| Restart the bot (after changing a setting) | `docker compose --profile server restart bot` |
| Update to the newest code | `git pull && docker compose --profile server up -d --build` |
| Stop everything | `docker compose --profile server down` |
| Download history | `docker compose --profile server run --rm -e IBKR_CLIENT_ID=9 bot history` |
| Run the simulator | `docker compose --profile server run --rm bot nsc-backtest` |

**Your levels, cards and history are kept in folders on the server**
(`config/`, `preview/`, `data/`), not inside the container. Rebuilding never
loses them. **The database is kept in a Docker volume** — `down` keeps it;
`down -v` would delete it.

**Once a week, IBKR asks your phone to approve the login.** Gateway restarts
itself every night at 23:45 UTC without needing your phone, but the weekly
check cannot be automated. Until you approve it, the bot cannot reach IBKR —
and it will tell you so on Telegram.

---

## Switching to the live account

Only after a week on paper with the trades in TWS matching what the bot said.

1. In `.env`: your **live** `TWS_USERID` / `TWS_PASSWORD`, and

   ```sh
   TRADING_MODE=live
   GATEWAY_PORT=4003
   ```

   **Both lines, together.** Changing one without the other points the bot at
   a port nothing answers.
2. `docker compose --profile server up -d`
3. Approve the login on your phone, then send `/trading` and check the balance
   is your live one **before** `/auto on`.
