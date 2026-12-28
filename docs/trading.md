# Trading with virtual money

Quantika's own accounts trade every market with virtual money, at real prices and with no
commission, and keep a broker's books: cash in each currency, margin, interest, dividends, splits,
stop losses and close-outs, on a statement that adds up to the cent. They need no key, and nothing
in them is real money. For orders at a real venue, see [Live trading](./live.md).

## Start

In the app, `Alt+D` adds the Trade desk to a project, and a new one has it beside Home: the
watchlist, a chart over your account, and an order. `Enter` in the Account pane opens an account, in a form
that's all filled in, so your first position is two `Enter`s and an order away. In a terminal:

```sh
quantika-cli account open Main --currency EUR --cash 100000
quantika-cli buy AAPL risk 1% --sl 3% --tp 2R
quantika-cli account
```

The order panel works by mouse and by keys. Click the type of order, how much (`5%` to `50%` of the
account, or `risk 1%` with a stop loss), and `−` or `+` to move a price. It says what the stop loses,
what the target makes and what the order changes in your account. Of the two large buttons, the lit
one sends the order that's shown, as `Enter` does, and the other changes its side.

The [panes](./app.md#trading) say what their keys do. This page is about how the accounts work.

## Accounts

- **Currency:** any of 27. The account's value, margin and results are in it.
- **Kind:** a margin account borrows, sells short, and trades futures, CFDs and currencies. A cash
  account pays in full for shares, funds, coins and options, and converts what it needs to on its own.
  [A challenge](#challenges) is a margin account to win or lose.
- **A balance in each currency:** buying Apple with euros leaves a margin account owing dollars, as at
  a broker. `c` in the Account pane converts, at the rate now.
- **Everywhere the same:** accounts belong to the computer, not to a project. Every window and command
  shows the same ones, kept in `accounts/accounts.db` in
  [Quantika's data folder](./data.md).
- **Nothing is wiped:** starting an account again ends it, its statement kept, and opens another like
  it.

## What trades

| Market | As | Margin |
|---|---|---|
| Shares and funds | `share` | 50% |
| | `cfd` | 20% |
| Coins, at Yahoo, a crypto exchange or a DEX pool | `coin` | 50% |
| Perpetuals at Binance, Hyperliquid and Deribit | `perpetual` | what the venue asks: 2% to 33%, and 5% at Binance |
| Major currencies' pairs | `fx` | 3.33% |
| Other pairs of the 27 currencies | `fx` | 5% |
| Major indices | `cfd` | 5% |
| Other indices | `cfd` | 10% |
| Futures: indices, commodities, bonds, currencies, coins | `future` | what its exchange asks: 1.6% on the euro, 6.7% on gold, 7.6% on the S&P 500, 22% on bitcoin |
| US shares', funds' and indices' options | `option` | bought, their price; sold, [what they could lose](#options) |
| Coins' options at Deribit and Binance | `option` | the same |
| Kalshi's and Polymarket's questions | `outcome` | [what can be lost](#questions) |
| Gold | `cfd` | 5% |
| Other commodities | `cfd` | 10% |
| Government bonds' futures | `cfd` | 3.33% |

CFDs' and currencies' are what the EU lets retail brokers offer, and futures' are of 26 December
2026. A share is yours; a CFD pays the difference in its price, so it ties up less and pays interest
every night. A pair with any other currency than the 27 is paid in full.

Write a pair as you like, `EURUSD`, `EUR/USD` or `eur usd`, and a coin's as `BTC-USD` or `BTC/USD`.

Not everything on a chart can be bought. Economic figures, bond yields and indices of volatility such
as the VIX are worked out, not traded, and India's exchanges forbid trading on their prices even with
virtual money.

## Futures

```sh
quantika-cli buy MES=F 1 --sl 1%        # one contract: 5 dollars for each point of the S&P 500
quantika-cli buy MES=F risk 1% --sl 1%  # as many as lose 1% of the account at the stop loss
quantika-cli buy GC=F 10 --as cfd       # ten ounces of gold, with nothing that expires
```

- **It's for a month.** `ES=F` buys the month that trades most, shown as `ESH27` if that's March 2027.
  Once you have one, `ES=F` is that one. To pick another, name it as Yahoo does: `ESM27.CME`.
- **One is worth many times its price:** 50 times the index for `ES=F`, 100 ounces for `GC=F`, 1,000
  barrels for `CL=F`. The order says how much before you send it. They trade whole; the micro ones,
  such as `MES=F` and `MGC=F`, are a tenth.
- **It's settled every night:** at 00:00 UTC what it made that day moves to your cash, or out of it, in
  the contract's currency. Its price already has the interest in it, so it pays none.
- **It expires.** Quantika tells you five days before. As its last day ends it's closed at its last
  price, in cash, and what you ordered of it is cancelled: nobody delivers any barrels.
- **A CFD on a future doesn't.** Five days before its month expires it moves to the next, and so do its
  orders, by the difference between the two months' prices. Nothing is made or lost by that, and the
  statement says `Rolled`.

## Options

```sh
quantika-cli options AAPL                         # what there is, with prices and greeks
quantika-cli buy AAPL 345C 2027-02-19 2           # two calls at 345 that end on 19 February
quantika-cli sell SPY 700P 2027-02-19 1           # a put sold without having it
```

In the app, `b` on a contract of the Options pane fills in its order.

- **One is on 100 shares,** or a hundred times an index, so it costs a hundred times its price. They
  trade whole. What you can lose with one you buy is what you paid.
- **Its price is the middle of its bid and ask,** 15 to 20 minutes late, as an option can go days
  without a trade.
- **What you sell ties up what it could lose** if what it's on moved 20% either way, or 15% for the
  broad indices and their funds, now or when the first of them ends. All you have on the same thing
  counts together: shares cover the calls you sell on them, and a spread needs no more than what's
  between its strikes. Selling what covers another needs the margin that one asks alone.
- **On its last day** Quantika says what will become of it. One on a share or fund that ends worth a
  cent or more is exercised: a call buys 100 shares at its strike and a put sells them, and if you
  sold it, you're the other side. One on an index is paid in cash, and so is a cash account's. The
  rest end worth nothing.
- **Nobody is exercised early,** where a real one can be, most often before a dividend.
- **On coins,** `deribit:BTC-26MAR27-50000-C` or `binance-options:BTC-270326-50000-C`, they trade at any
  hour at their venue's mark and in parts of one. They end at 08:00 UTC and are paid at the price the
  venue settles them at, a few minutes later. Deribit's on bitcoin and ether count in dollars here,
  as its perpetuals do.
- `SPX`, `NDX`, `RUT`, `DJX` and `VIX` contracts trade until the day before theirs, and `SPXW`,
  `NDXP` and `RUTW` until their own.

## Perpetuals

```sh
quantika-cli buy binance-usdm:BTCUSDT 0.1 --sl 3%
quantika-cli sell hyperliquid:xyz:TSLA 1000 USDC    # Tesla, at any hour
quantika-cli buy deribit:ETH-PERPETUAL risk 1% --sl 5%
```

- **It's a contract that never expires,** on a coin or, at some venues, on a share or a commodity. It
  costs nothing to open but its margin, and pays what its price changes by once you close it.
- **Funding** keeps its price near that of what it's on. Every hour, or every eight for most of
  Binance's, those who hold it pay each other a part of its value: longs pay shorts while it trades
  higher, and shorts pay longs while it trades lower. The order shows what was last paid, and yours
  is in the statement at the rates the venue published. It takes the place of interest.
- **Its price is the venue's mark,** the one it closes positions by, and it's live.
- **It's paid in the venue's coin,** USDT or USDC, which your account holds at its own price. Deribit
  pays bitcoin's and ether's in the coin itself: here they count in dollars.

## Questions

```sh
quantika-cli buy odds:KXFED-27DEC-T4.00 100      # that it happens
quantika-cli sell odds:KXFED-27DEC-T4.00 100     # that it doesn't
```

- **Each contract pays a dollar if its answer is right,** and nothing if it isn't. Its price is its
  chance in percent, so one at 40 costs 40 cents.
- **Selling without having it bets against it:** at 40 it ties up the other 60 cents and makes 40 if
  the answer is wrong. Nobody loses more than that, either way.
- **Its price is the middle of its bid and ask,** or its last trade while nobody is on one side.
- **It's paid once the venue calls it final,** which can take from minutes to days after what it asks
  happens. Orders on it are cancelled then.

## Orders

| Type | Fills |
|---|---|
| Market | At the price as you send it |
| Limit | At its price or better |
| Stop | At the market's price, once it reaches the stop |
| Stop limit | At the limit or better, once it reaches the stop |
| Trailing stop | As a stop, which follows the best price since you sent it |

- **There's one price for each market:** no spread, no slippage, and any size fills whole.
- **Where prices come late,** 15 minutes at most exchanges, an order fills once the feed gets to the
  moment you sent it, at that moment's price. Nobody buys at a price they know is old.
- **Where a market is shut,** an order waits for the first price of its next session. If the market
  opens past your stop or limit, it fills at that opening price. Until then it's in the Account pane's
  Orders with when it should fill, such as `Fills Mon 14:30 UTC, in 21 h 50 min`.
- **The stop loss and the take profit** belong to the position. There's one of each, for all of it, and
  when one fills the other is cancelled.
- **Quantity** can be units (`25`), money (`5000 EUR`), a part of the account (`10%`), or what you'd
  lose at the stop loss (`risk 1%`).

Quantika looks at the prices every five seconds while it's open. Those of Yahoo's markets and of
`binance:` ones also come live as they trade, and it takes them once a second: Binance's at once,
Yahoo's two or three seconds after, a few seconds apart. Only a market that's open and not delayed
takes them, and only those of its regular session. Closed, it misses nothing: on opening, it goes
through each market's bars since, minute by minute for the last four weeks, and says what filled
while you were away.

## Baskets

```sh
quantika-cli buy basket:crypto 10000 USD   # 5,000 dollars of BTC-USD, 3,000 of ETH-USD, …
quantika-cli sell basket:dollar 10%        # a tenth of the account against the US dollar index
quantika-cli close basket:crypto
```

A [basket](./data.md#baskets) is bought as its members, each at its own market, in its own currency
and in the usual way to hold it, with an order of its own. Each gets its weight of the money or of the
part of the account: 0.5 of 10,000 dollars is 5,000 dollars of it, in euros if it's priced in them.
One the basket is short of is sold as the basket is bought, and bought back as it's sold. What the
weights leave stays in cash.

- **At the price now:** a basket's order has no limit, stop, stop loss or take profit.
- **All or none are sent:** each order is worked out first, so one that can't be stops them all. One
  that's refused once sent, for want of margin, leaves those before it, and Quantika says which.
- **`close basket:NAME`** closes each member's whole position, as much of it as is held, whether or not
  it came with the basket.
- **In the order panel,** a basket's symbol sends the order as it's typed, with no preview.

## Margin

What an account can lose is what it's worth: its cash, what it owns and its contracts' results.
Each position ties up a part of that, its margin, and so does each currency you owe. Orders that
wait to open something reserve theirs.

- At **100%** of the account's value in margin, only orders that close pass.
- At **200%**, the position that has lost the most is closed, then the next, until it's under that.
  One whose market is shut is closed as it opens. Options you sold close together with all you
  have on the same thing, so none is left without what covers it.
- **Close-out,** next to each position and in the order panel, is the price at which that happens if
  nothing else moves. An option's is a price of what it's on.
- An account never owes anyone. If a gap takes it under zero, the broker bears the rest and the
  account is over.

## Challenges

```sh
quantika-cli account open Attempt --kind challenge
```

A challenge is a margin account with a goal, as firms that fund traders set one:

- **It's won** by making 10% of what it began with, once nothing is left open.
- **It's lost** by losing 5% of that in a day, or 10% in all. What's open counts at its price now. A
  day starts at 00:00 UTC, with what the account was worth then.
- **Losing it closes everything** at once, at the last price where a market is shut, and the account
  ends. The close-out price next to each position is where that happens.
- **There's no deadline,** and nothing is paid in or taken out. Once it's over, another can be opened
  by the same name, and [the records](#performance) keep them all.

## The past

```sh
quantika-cli account open Crash --from 2020-02-14
quantika-cli buy AAPL 10% --sl 10% --account Crash
quantika-cli account play Crash 1w      # or 5d, 3m, 1y, or until a day: 2020-03-16
```

An account can start on an old day and trade from there, not knowing what came after. Its clock only
moves when you play it, a bar or a year at a time, in the [Replay pane](./app.md#research) or with
`account play`:

- **An order fills at the next bar's open.** Stops and limits look at each bar's high and low, and a
  gap fills at the open. When one bar reaches both the stop loss and the target, the stop loss counts.
- **Bars are of an hour** for the last two years and of a day before, as Yahoo keeps no shorter ones
  for longer. A challenge's limits are looked at as each bar opens and closes.
- **Prices are as they were:** a share that was split since costs what it did then, and is split on its
  day. Dividends come on theirs, and interest is each night's official rate of the time.
- **What trades:** shares, funds, indices and currencies, as far back as Yahoo has them, and coins,
  Binance's too. What expires has no prices left from then, so there are no futures, options,
  perpetuals or questions.
- **It never goes back.** One account is in the past at a time: end it to start from another day. Its
  records are kept apart from those of now, as you may remember what happened.

## Performance

```sh
quantika-cli account performance        # each month, next to the S&P 500
quantika-cli account records            # every account you had, the best first
```

- **Return** is what each unit of the account's money made. Paying in or taking out isn't a gain or
  a loss: what comes in counts from the start of its day, and what goes out until the end of it.
- **The S&P 500** counts with its dividends, in the account's currency and over the same days, from
  the close before it was opened.
- **The deepest fall** is from the most it had been worth, as a day ended, to the least it was since,
  at any moment.
- **A position closed** counts once none of it is left, with its dividends, funding and nightly
  settlements in what it made.

## Interest, dividends and splits

- **Interest** comes at 00:00 UTC, weekends included, at each currency's official central bank
  rate, with no markup. Cash earns it and what you owe pays it. A CFD pays it on its whole value, or
  earns it if it's short, and a currency pair earns one currency's and pays the other's. A CFD on a
  future has it in its price.
- **Dividends** come whole on the day the share goes without, with no tax taken. A short position
  owes them.
- **Splits** change how many shares you have and your orders' prices, and not what they're worth.

## Who may trade

Your own keys in Quantika's panes always do. Anything else needs your yes, typed once for each
account: a command, Claude or another agent, Kwami, a widget's program, [a strategy that runs
live](./live.md#an-account-of-virtual-money). You can take it back in the
footer's account list or with `quantika-cli account agents off`, and each order says who sent it. The
yes is for virtual money only: real money [asks every time](./live.md).

## Limits

- An order on a late feed takes as long as the feed to fill, though at the right price.
- When a shut market opens is a guess, from its last session or, for currencies and futures, their
  usual hours. It doesn't know holidays.
- CFDs on indices get no dividends, as no free source has them. Those on shares do.
- A future that expired while Quantika was closed settles at the last price it saw of it, as Yahoo
  drops those that are over.
- Nobody keeps what options did, nor gives what questions did everywhere, so their stops and limits
  only work while Quantika is open. Until its next price, an option is valued by what it's on, at the
  volatility it had.
- Options settle at the last price of what they're on as their last day ends, not at an official
  one. Those that a real exchange settles at the next morning's opening can differ by more.
- A share's split closes the options on it at their last price. An exchange would change them.
- Selling options, a jump in volatility isn't in the margin until it's in their prices.
- Binance's margin on a perpetual is a new account's, 20 to 1, whatever the coin, and venues ask more
  of large positions, which isn't counted.
- Coins' futures with a date, as Binance's and Deribit's of March, can't be traded yet.
- Futures' margins are a part of their value, from one day. Exchanges set an amount for each contract
  and raise it in rough markets.
- The past only has what's still listed today. Those that went under since are missing, which makes
  picking a winner then easier than it was.
- A share that's no longer listed can't be sold. Ending the account, or starting it again, is the way
  out.
- With one price for any size, thinly traded shares are easier to trade here than they are.
