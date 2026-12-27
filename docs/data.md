# Data

## Where it lives

Each project keeps its data in its own folder, `.quantika/`, which has a `.gitignore` so git skips
it:

```text
<project>/.quantika/
  catalog.db              SQLite: instruments, series, runs, fills, the watchlist, alerts
  bars/<interval>/<id>.bin  one file per instrument and interval
  ticks/<venue>/<SYMBOL>/<YYYY-MM-DD>.bin
                          the quotes and trades live runs received, or Binance's
                          archives held, one file per day (UTC)
  layout.json             the panes, as they were left
  live.sock               the project's live run's socket, while one runs
  live.log                what the last live run started from the app printed
```

The first time the app opens a project, its `.quantika/` starts as a copy of Quantika's shared
data, `$XDG_DATA_HOME/quantika` or `~/.local/share/quantika`: the catalog copied whole, the bars
copied, and recorded ticks linked rather than copied, as they can be large. Each project goes its
own way from then on. `quantika-cli` run in any folder of a project uses its data: the nearest
`.quantika/` up from where it runs, short of the home folder. Outside a project it uses the shared
data, which is where the compiled strategies are kept too, in `build/`.

The example projects are the exception: each starts with data of its own, empty, and fetches what
its panes show.

Point `QUANTIKA_HOME` somewhere else to use that folder instead, as the end-to-end tests do.

The terminal app's settings are not data, and live apart from it, in
`~/.config/quantika/config.json` (under `$XDG_CONFIG_HOME` if that is set). So do the venues'
keys, in `~/.config/quantika/keys`, which a project's `quantika.json` names: see
[Live trading](./live.md).

## Bar files

A bar file is a 64-byte header, then 56-byte bars sorted by time, with no duplicates. It is read
zero-copy through a memory map, so a backtest over a series in the page cache costs no parsing.

```text
header   bytes 0..8    magic "QKBARS01"
         bytes 8..12   format version, u32 little-endian (2)
         bytes 12..16  record size, u32 (56)
         bytes 16..24  interval in nanoseconds, i64
         bytes 24..64  zero
bar      ts      i64   when the bar opened, nanoseconds since the epoch, UTC
         open    i64   price in 10⁻⁹
         high    i64
         low     i64
         close   i64
         volume  i128  quantity in 10⁻⁹
```

All little-endian. The header is checked on every open: a file of another interval, or not a bar
file at all, is refused rather than misread. Version 1 files, from Quantika 0.29 and before, have
48-byte bars whose volume is an `i64`. They are still read, and the first append rewrites one as
version 2. A volume version 1 couldn't hold was cut to the most an `i64` holds, so `fetch` gets
those bars again, from the first of them on.

Writes keep readers safe. A **replace** writes a new file and renames it over the old one, so a
reader mapped on the old file keeps seeing it whole. An **append** only adds bars; a bar with the
same time as the last one replaces it, as a refetch of a bar that was still forming does. A torn
last record, from a crash mid-append, is left out on read and cut off on the next append.

## Tick files

Every live run records the quotes and trades its feed receives, so `backtest --ticks` can replay
what the engine actually saw ([Live trading](./live.md#replaying-a-run)). `fetch --ticks` adds
Binance's archived trades, each taken as received when it happened: the archive keeps no quotes
of these years, so a replay of them fills on trades alone
([Architecture](./architecture.md#on-ticks)). Testnet ticks go under the
venue's name with `-testnet` after it (`binance-testnet`, `binance-usdm-testnet`), apart from the
market's. OANDA's go under `oanda` whether the run is on practice or live, as practice is priced
like live. OANDA has no public trades, so its ticks are quotes only.

```text
header   bytes 0..8    magic "QKTICK01"
         bytes 8..12   format version, u32 little-endian (2)
         bytes 12..16  record size, u32 (72)
         bytes 16..64  zero
tick     received  i64  when it reached us, by our clock
         ts        i64  when the venue says it happened
         kind      i64  1 a quote, 2 a trade
         price     i64  a quote's bid, or a trade's price, in 10⁻⁹
         qty       i128 its size
         ask       i64  a quote's ask; zero for a trade
         ask_qty   i128 its size
```

Version 1 files, from Quantika 0.29 and before, have 56-byte ticks whose sizes are `i64`s. They are
still read, and a day recorded on again is rewritten as version 2 first.

Ticks are kept in the order they arrived, quotes and trades together. The recorder runs on the
feed's thread after the engine has the event, so trading never waits on the disk; writes reach the
file within a second, and a crash can lose that second. The first disk error stops the recording,
with a note in the log, never the feed. A later run on the same day cuts off a half-written last
record and appends after it.

Nothing deletes old days, and they add up: BTCUSDT's best bid and offer alone is about 1.1 GB a
day.

### Watching live

`quantika-cli tape SYMBOL` prints a symbol's trades as they happen, and the app's Tape pane shows
them under its quote, with how much of the last minute's trading bought. It records nothing. Binance,
Hyperliquid and Deribit say whether whoever didn't wait bought or sold. Alpaca doesn't, so its sides are
guessed: at the ask or over it a buy, at the bid or under it a sell, and between them by where the
price came from. Take that as a rough guide: on Binance's BTCUSDT, where the truth is known, the same
guess was right about two times in three. Tick files don't keep the side.

With `--json` it also prints the order book of Binance's, Hyperliquid's and Deribit's symbols, its
100 best levels a side, each time it changes, OANDA's price tiers as a thin book, and before anything
else a line of what traded lately:
Binance spot's last 1,000 seconds a second at a time, a futures market's last 30 minutes a minute at
a time, each with how much was bought, and the last 500 trades; Hyperliquid's and Deribit's last 30
minutes, which don't say how much was bought, and Deribit's last 500 trades too. Binance's book starts from its 1,000 best levels and follows each change, a
tenth of a second apart, as Binance says to; after one is missed it starts again, at most every 5
seconds. Hyperliquid's stream sends its 20 best levels a side whole only every 5 to 10 seconds, so
the tape also asks for them every second, and the best bid and ask it streams several times a second
keep the book's edge current in between. Deribit's book comes whole, every level, and follows each
change, a tenth of a second apart, by the one each names as before it; after one is missed it
starts again. Its sizes are Deribit's: in dollars for a future settled in its coin, like
`deribit:BTC-PERPETUAL`, and in the coin for the others. OANDA's book is the few tiers each price
of its stream lists, each a price and how much OANDA offers there: nobody's orders rest in them, and
a whole book comes with each price. No source gives a book's past:
it starts when the tape does. Builder-deployed perpetuals, named as `hyperliquid:xyz:TSLA`, have
their tape and book too.

Apart from any tape, the prices of Yahoo's symbols and of Binance's spot ones come as they trade, one
connection each for all that's followed: Yahoo's stream sends a market's price every few seconds, two
or three seconds after it was that, and a stock's before and after its session marked as such;
Binance's is halfway between its best bid and ask, each time that changes. The accounts take them
([Trading](./trading.md)).

### What moves together

The app's Correlation pane compares the daily moves of every two symbols of the watchlist, over the
last 60, 120 or 250 days they have in common: 1 is always together, -1 always opposite. A daily
bar counts as the day it's over in, counted from noon UTC, so Asia's and the Pacific's days, over
before New York opens, are matched with the American day before, the one whose hours their move
overlaps the most, and a move goes from one day both were open to the next. Over 250 days to
December 2026, SPY and the Nikkei moved together 0.55 a day this way, as much as they did a week,
against 0.31 matched by date. Fewer than 20 days say nothing.

## The catalog

`catalog.db` is SQLite in WAL mode. Its tables:

| Table | Holds |
|---|---|
| `instruments` | Symbol, venue, asset class, currency, tick, lot, multiplier and name; one row per symbol and venue |
| `series` | For each instrument and interval stored: first and last bar, bar count, source and when it was updated |
| `runs` | Each backtest and live run: strategy, the command that ran it, its range, metrics and equity curve |
| `fills` | Each run's fills |
| `watchlist` | The Watchlist pane's symbols; a new catalog starts with some 85 markets, which the pane groups: indices, volatility, rates, currencies, metals, energy, agriculture, crypto, stocks |
| `alerts` | The Alerts pane's: a symbol, above or below a price, and when and where it fired |

## Symbols

| Written | Source | Example |
|---|---|---|
| `SYMBOL` | Yahoo Finance | `SPY`, `^GSPC`, `EURUSD=X`, `GC=F`, `BTC-USD` |
| `binance:SYMBOL` | Binance spot | `binance:BTCUSDT` |
| `binance-usdm:SYMBOL` | Binance USDⓈ-M futures | `binance-usdm:BTCUSDT` |
| `hyperliquid:COIN` | Hyperliquid perpetuals | `hyperliquid:BTC` |
| `alpaca:SYMBOL` | Alpaca: US stocks and ETFs | `alpaca:SPY` |
| `oanda:INSTRUMENT` | OANDA: FX, metals and CFDs | `oanda:EUR_USD`, `oanda:XAU_USD` |
| `ibkr:SYMBOL` | Interactive Brokers: US stocks | `ibkr:SPY` |
| `deribit:NAME` | Deribit: perpetuals, futures, options and the DVOL indices | `deribit:BTC-PERPETUAL`, `deribit:BTC-DVOL` |
| `binance-options:NAME` | Binance's options | `binance-options:BTC-261225-85000-C` |
| `dex:CHAIN:POOL` | A decentralized exchange's pool, by GeckoTerminal | `dex:solana:…` |
| `econ:COUNTRY.FIGURE` | A country's figure, a value a bar | `econ:US.CPI`, `econ:JP.JOBLESS` |
| `curve:COUNTRYMATURITY` | A government bond's yield, a value a bar | `curve:US10Y`, `curve:DE2Y` |
| `odds:TICKER`, `odds:SLUG` | A prediction market's chance of Yes, in percent: Kalshi's by its ticker, Polymarket's by its slug | `odds:KXGREENLAND-29` |
| `basket:NAME` | A weighted index of other symbols, [a basket](#baskets) | `basket:dollar`, `basket:big-tech` |

### Baskets

A basket is an index of up to 50 symbols, which charts, `bars`, `fetch` and backtests take like
any other. A project's `baskets/NAME.json` says what's in one, its name in small letters:

```json
{
  "name": "US and Japan",
  "start": "2015-01-01",
  "currency": "USD",
  "rebalance": "monthly",
  "members": {"SPY": 0.5, "^N225": 0.5}
}
```

Only `members` is needed: each symbol's weight, a number other than 0, less than 0 for one it's
short of. The basket starts at 100 on the first day all its members traded on, from `start` on.
It holds each member's weight of its value, and as cash what the weights leave: 0.6 of SPY alone
is 0.4 in cash. `rebalance` sets the weights back at the close of the first day of each `daily`,
`weekly`, `monthly`, `quarterly` or `yearly` period; by default, `never`. A `"geometric": true`
basket moves by each member's move to the power of its weight, as the US dollar index does. A
member priced in another currency is turned into the basket's, `USD` by default, at each day's
rate, also on the days only the rate moved; a pair of currencies goes in as it's quoted. Days line
up as they do in Correlation, so Tokyo's goes with the American day before. A basket's weeks are
its days', and its bars of less than a day start at its last daily level.

Quantika has five, which a project's file of the same name replaces:

| Basket | Members | Rebalance |
|---|---|---|
| `dollar` | The US dollar index's six currencies and weights, geometric: it stays 1.152 times ICE's, from 2004 | none |
| `big-tech` | AAPL, MSFT, NVDA, GOOGL, AMZN, META, TSLA and AVGO, an eighth each, from 2015 | quarterly |
| `crypto` | Half BTC, 30% ETH, 10% SOL and 10% XRP, from 2021 | monthly |
| `all-weather` | 30% SPY, 40% TLT, 15% IEF, 7.5% GLD, 7.5% DBC, from 2007 | yearly |
| `gold-silver` | Half GLD, half SLV, from 2007 | monthly |

A backtest takes a basket as it does any symbol, `--symbols basket:all-weather`, and an account of
virtual money [buys it as its members](./trading.md#baskets).

## The library

`quantika-cli library` lists some 7,400 markets Quantika knows, in fourteen categories: indices,
stocks, ETFs, bonds and rates, forex, commodities, futures, options, volatility, crypto, crypto
futures, crypto options, meme coins and the economy. Each is split by region: a country, with its
flag, or for commodities and futures a kind (metals, energy…), and for crypto a venue (Binance,
Hyperliquid, Deribit). Stocks are each country's largest; the venues' lists hold their busiest.
`--region`, `--find` and `--json` narrow it, and `library check` asks Yahoo and the venues for each
and says which don't answer. Every command takes their symbols, and any other.

`quantika-cli fetch --library CATEGORY [--region R]` brings a whole category's daily bars, or a
region's, four at a time, skipping those fetched in the last six hours. The Markets pane shows the
library by category and region as a list, a heat map of returns over a day to a year, or a map
sized by market value or trading. `quote`, `search` and `tickers VENUE` give prices now, symbols by
name, and all a venue trades with its funding and open interest.

A quote says when it was the price and whether its market trades. Yahoo's come live for currencies,
crypto and a few exchanges, and 10 to 20 minutes late for the others, with the time of the trade,
not the time they came. They're in what each market quotes: `GBp` is pence, `ZAc` and `USX` cents.
With `--json`, a future's quote names the contract it stands for now, `GCG27.CMX` for `GC=F`, and
the day it expires.

`quantika-cli bars SYMBOL --raw` prints a market's bars at the prices they traded at, in what it
quotes, and with `--json` the dividends and splits since `--from`, which other bars are adjusted for.

## Options, figures, curves, the calendar and news

None of these needs a key.

- **Options**: `quantika-cli options SYMBOL` gives a chain's expiries, with implied volatility and
  open interest, and with `--expiry` its contracts and their greeks: Deribit's for
  `deribit:BTC-PERPETUAL`, Binance's for `binance:BTCUSDT`, and Yahoo's for US stocks, funds and
  indices. Where a venue gives no greeks they're worked out by Black-Scholes. The Options pane
  shows a chain with its smile, and the Surface pane the implied volatility by strike and expiry
  in 3D.
- **Figures**: `quantika-cli economy` gives each country's central bank rate, inflation and house
  prices from the BIS, unemployment and 10-year yield from the OECD, and growth, debt and current
  account from the IMF. `econ:US.CPI` is one figure's history, which `fetch`, `bars` and charts
  take like any symbol.
- **Curves**: `quantika-cli curves` gives government bond yields by maturity, from the US Treasury,
  the ECB, the Bank of England, the Bundesbank, Japan's Ministry of Finance, China's interbank
  market, the Bank of Canada, the Reserve Bank of Australia and Norges Bank. `curve:US10Y` is one
  yield's history, and the Surface pane draws a curve's history in 3D.
- **Odds**: a prediction market's chance of its first answer, Yes for most, from 0 to 100, is a
  price: `odds:KXGREENLAND-29` is Kalshi's, by its ticker, as `quantika-cli world odds` lists
  some, and `odds:will-x-happen` Polymarket's, by the slug in its address. Kalshi's tickers are capitals,
  Polymarket's slugs aren't. Bars come by the minute, hour and day, and the others are made of
  those, so `fetch`, `bars`, charts, signals and backtests take them like any symbol. Where
  Polymarket is blocked, as from some countries and networks, only its list of markets answers:
  its slugs don't chart there, and Kalshi's tickers still do.
- **The calendar**: `quantika-cli calendar` is this week's releases, ForexFactory's, times in UTC,
  kept on disk for an hour, as it turns away those who ask more often.
- **News**: `quantika-cli news` gives headlines from Google News, the world's business, a
  country's or a search's from the last week, or Yahoo's for a symbol.
- **The world**: `quantika-cli world` places what happens on the map, each event dated by when
  it happened and credited, every layer kept in `world/` of the shared data and failing alone:
  - **wars**, the deaths of the last 90 days in UCDP's newest monthly file of events (Uppsala
    University), by province, asked again daily;
  - **reports read by machine** from GDELT's files of the last 12 hours: protests, assaults,
    fighting and mass violence placed at a town and told by 3 sites or more. Fighting is kept
    only where UCDP counts 25 deaths or the State Department says not to go, and even then a
    place can be misread;
  - **disasters** going on, GDACS's, every 10 minutes;
  - **ships a day through 28 straits**, IMF PortWatch's, against the same week a year ago and
    the 2019-24 average, a few days behind;
  - **travel warnings**, the US State Department's, levels 1 to 4;
  - **odds** of Kalshi's open questions that name a country, but for games and shows: the two of
    each country changed last that are traded, each with its most traded answer and as high as
    it's traded, asked again every six hours, which takes a minute or two as all Kalshi's
    questions are gone through. Each charts as its `odds:` symbol. A question is put on the
    country it names first: Georgia and New Mexico are taken for the US states.

  The country is found from where it happened, in Natural Earth's 1:110m borders, which draw
  who controls a place. What a place touches, a strait's or a country's markets and its own
  index and currency, is an exposure, never a forecast. The IMF asks to be asked before its
  counts are used commercially.
- **A country**: `quantika-cli country CODE` puts all of the above that's of one country on a
  page: its travel warning and deaths, its stock market and currency now, its figures, its
  curve where it has one, this week's releases of its currency or the euro, the odds of what's
  asked of it, its headlines and what it ships, grows or digs. CODE is ISO's two letters, or EU
  for the euro area. Each part is asked for on its own, so one that fails says why and the rest
  still come; `--json` gives each line's symbol and link.

## What `fetch` does

`quantika-cli fetch SYMBOL… [--interval 1d] [--from YYYY-MM-DD]` brings bars into the catalog,
from where the series ends, so running it again only adds what is new.

**Yahoo** history is fetched with `curl`. Daily and weekly series are fetched whole, from `--from`
or the start, and **replace** what was stored: a dividend adjusts every bar before it, so stored
history goes stale. Bars are split- and dividend-adjusted, gaps and duplicates are left out, and
so is the bar still forming. Prices quoted in pence, cents, agorot or fils (London, Johannesburg,
Chicago's grains, Tel Aviv, Kuwait) are converted to pounds, rand, dollars, shekels and dinars. A
currency's daily bar (`EURUSD=X`) closes where the next day opens: what Yahoo calls its close has
been its price as the day starts since about 2010. Daily currencies fetched with v0.22.0 or before
have it that way, so fetch them again. Intraday history only goes back as far as Yahoo keeps it:

| Interval | How far back |
|---|---|
| `1m` | 29 days |
| `5m`, `15m`, `30m` | 59 days |
| `1h` | 729 days |
| `1d`, `1wk` | all of it |

**Binance** history under an hour comes a month a file from
[data.binance.vision](https://data.binance.vision), Binance's archive, for the months before this
one; the rest comes from production's REST klines, 1000 bars a request, paced to stay inside the
request weight. A year of minutes takes under a minute, most of it this month's. Intraday series
start 30 days back the first time unless `--from` says otherwise. Each instrument's tick, lot and
currency come from the exchange's own description of it.

`quantika-cli fetch SYMBOL… --ticks --from YYYY-MM-DD [--to YYYY-MM-DD]` brings a Binance symbol's
trades, a day a file from the archive, into its [tick files](#tick-files), to replay. A day that
has a file already keeps it, as one a live run recorded does, and the archive has a day's file
the day after. Busy days are large: a day of BTCUSDT futures is a few million trades, over
100 MB.

**OANDA** history comes from its v20 candles, mid prices, 5000 a request, through the practice
account's token if `QUANTIKA_OANDA_PRACTICE_TOKEN` is set, else the live one's
([Live trading](./live.md#oanda)). Days start at midnight UTC and weeks on Mondays, as Binance's
do, and a bar's volume is how many prices it had. Intraday series start 30 days back the first
time. Tick, lot and currency come from the account's description of the instrument: the currency
is the quote's, `USD` for `EUR_USD`.
