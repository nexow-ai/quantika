//! `quantika-cli account`, `buy`, `sell`, `orders` and `close`: accounts of virtual money that
//! trade every market, for people and agents, on the command line and in the app.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, thread};

use quantika_broker::{
    Account, AccountKind, Broker, CURRENCIES, Challenge, Day, Dealer, Entry, Kind, Ledger, Look,
    Marks, Order, Product, Standing, Status, Store, Verdict, What, World, amount_text,
    opening_cash, price_text, qty_text, rate_symbol,
};
use quantika_core::time::{
    DAY, HOUR, fmt_date, fmt_rfc3339, fmt_span, fmt_ts, now, parse_date, weekday,
};
use quantika_core::{Money, Price, Qty, Side, Ts};
use quantika_data::options::Terms as Contract;
use quantika_data::{geo, yahoo};
use serde_json::{Value, json};

use crate::basket::{self, Basket};
use crate::commands::{later, span};
use crate::json_or_text;
use crate::past;
use crate::performance::{Performance, Record, index_bars, level, performance};
use crate::prices::{Desk, Market, known_as, market};
use crate::world::options;

pub const ACCOUNT_USAGE: &str = "account [NAME] [--json]
         What an account of virtual money has: its value, cash, margin, positions and orders.
         All the markets trade in one, with no commission, and the accounting is a broker's.
    open NAME [--currency EUR] [--cash 100000] [--kind margin|cash|challenge]
         A cash account pays for what it buys in full; a margin one borrows and sells short. A
         challenge is a margin one that's won by making 10%, with nothing left open, and lost by
         losing 5% in a day or 10% in all.
    open NAME --from YYYY-MM-DD
         An account in the past, one at a time: it's that day for it, nothing says what came
         after, and an order fills at the next price. Shares, funds, indices, currencies and coins.
    play [NAME] [1d|2w|3m|1y|YYYY-MM-DD]
         Goes on that long there, a day if it isn't said, and says what happened.
    list | statement [NAME] [--from YYYY-MM-DD] [--to YYYY-MM-DD]
    performance [NAME]          its return each month next to the S&P 500's, its deepest fall and
                                the positions it closed. Paying in or taking out isn't a return.
    records                     the same of every account there was, the best first
    deposit AMOUNT | withdraw AMOUNT | convert AMOUNT FROM TO [--account NAME]
    reset NAME | end NAME       ends it, its statement kept; reset opens another like it
    agents on|off [NAME]        lets commands and agents trade it, or no longer: the user types
                                a yes in Quantika, once for each account";
pub const ORDER_USAGE: &str =
    "buy|sell SYMBOL HOW-MANY [--as share|option|future|perpetual|cfd|coin|fx|outcome]
         [--limit P] [--stop P] [--trail P] [--sl P] [--tp P] [--until today|cancelled|YYYY-MM-DD]
         [--account NAME] [--json]
         Trades a share, a fund, an index, a future, a currency, a commodity or a coin, with
         virtual money: at the price now, or at P or better (--limit), or once it's at P (--stop)
         or P behind its best (--trail). --sl and --tp are the position's stop loss and take
         profit. HOW-MANY is 25, 5000 EUR, 10% of the account, risk 1% of it at the stop loss, or
         all that's held. P is a price, 3% away, or for --tp 2R: twice what the stop loss risks.
         A future trades in whole contracts: ES=F is the month that trades most, or the one held.
         So does an option, on 100 shares: AAPL 345C 2027-02-19, with its strike, C or P and its
         last day, which options AAPL lists. One can be sold without having it. odds:TICKER is a
         question's answer: buying it is a bet that it's right, and selling it that it's wrong.
         basket:NAME is each of a basket's members, at its own market and in its own currency, in
         its weight: 10000 USD or 10% of the account, at the price now.";
pub const ORDERS_USAGE: &str = "orders [--all] [--account NAME] [--json]
         The orders that wait, and with --all those that don't any more.
    cancel ID… | cancel --all
    change ID [--qty N] [--limit P] [--stop P] [--trail P] [--sl P] [--tp P] [--until DAY]";
pub const CLOSE_USAGE: &str = "close SYMBOL|--all [SYMBOL] [--as KIND] [--account NAME] [--json]
         Closes a position, or every one. With both, all that's on it: AAPL's shares, CFD and
         options. basket:NAME closes each of its members' positions, all of each.";

/// How the user is asked for a yes to what's in the words after "Type yes to". `Ok(false)` is
/// that they can't be asked now, for another question that's open, and an error that they said no.
pub type Ask<'a> = &'a dyn Fn(&str) -> Result<bool, String>;

/// Where there's nothing to list.
const NONE: &str = "No account yet: quantika-cli account open Main";

fn text<E: ToString>(err: E) -> String {
    err.to_string()
}

/// Which of `dir` and `past` has the account that `words` name, or if they name none, one that's
/// open: those of now come first, and of either those that are open.
fn place(dir: &Path, past: &Path, command: &str, words: &[String]) -> Result<PathBuf, String> {
    if !past.join("accounts.db").exists() {
        return Ok(dir.to_owned());
    }
    let accounts = |dir: &Path| {
        let store = Store::open(dir).and_then(|store| store.accounts());
        store.map_err(|err| format!("{}: {err}", dir.display()))
    };
    let (now, then) = (accounts(dir)?, accounts(past)?);
    let is =
        |one: &Account, word: &String| one.name.eq_ignore_ascii_case(word) || one.number == *word;
    let named: Vec<&String> = match command {
        "account" => {
            let all = [&now[..], &then[..]].concat();
            let of = |word: &&String| all.iter().any(|one| is(one, word));
            words.iter().filter(of).collect()
        }
        _ => {
            let after = words.windows(2).filter(|two| two[0] == "--account");
            after.map(|two| &two[1]).collect()
        }
    };
    let has = |all: &[Account], open: bool| {
        let mut all = all.iter().filter(|one| !open || one.ended.is_none());
        all.any(|one| named.is_empty() || named.iter().any(|word| is(one, word)))
    };
    let its_past = !has(&now, true) && (has(&then, true) || !has(&now, false) && has(&then, false));
    Ok(if its_past { past } else { dir }.to_owned())
}

/// Runs `command` on the accounts in `dir` for `who`, and returns what it says. One that changes
/// an account waits for its user's yes, which `ask` gets, unless they gave it before. With none
/// to ask it's the user themself, whose own keys are their yes, and only to what they press.
pub fn run(
    dir: &Path,
    command: &str,
    args: &[String],
    who: &str,
    ask: Option<Ask>,
) -> Result<String, String> {
    let (as_json, mut words) = json_or_text(args);
    let all = words.iter().any(|word| word == "--all");
    words.retain(|word| word != "--all");
    let (root, past) = (dir, past::folder(dir));
    let at = |dir: &Path| -> Result<Client, String> {
        Ok(Client {
            desk: Desk::open(dir)?,
            others: if dir == past { root } else { &past }.to_owned(),
            // A command says who runs it, and may say what isn't so.
            who: match who {
                "you" | "broker" if ask.is_some() => "command",
                who => who,
            },
            ask,
            as_json,
            all,
        })
    };
    if let ("account", Some("list" | "records")) = (command, words.first().map(String::as_str)) {
        let now = at(dir)?.account(&words)?;
        if !past.join("accounts.db").exists() {
            return Ok(now);
        }
        let then = at(&past)?.account(&words)?;
        return Ok(match as_json {
            true => {
                let rows = |said: &str| serde_json::from_str::<Vec<Value>>(said).map_err(text);
                Value::from([rows(&now)?, rows(&then)?].concat()).to_string()
            }
            false if now == NONE => format!("In the past:\n{then}"),
            false => format!("{now}\n\nIn the past:\n{then}"),
        });
    }
    let dir = match command == "account" && words.first().is_some_and(|word| word == "open") {
        true if words.iter().any(|word| word == "--from") => past.clone(),
        true => dir.to_owned(),
        false => place(dir, &past, command, &words)?,
    };
    let mut desk = at(&dir)?;
    match command {
        "account" => desk.account(&words),
        "buy" => desk.order(Side::Buy, &words),
        "sell" => desk.order(Side::Sell, &words),
        "orders" => desk.orders(&words),
        "close" => desk.close(&words),
        _ => Err(format!("no command {command}")),
    }
}

/// Whoever is at the desk.
struct Client<'a> {
    desk: Desk,
    /// Where the accounts are that aren't at this desk: those of now, or in the past.
    others: PathBuf,
    who: &'a str,
    ask: Option<Ask<'a>>,
    as_json: bool,
    /// Whether they said `--all`.
    all: bool,
}

impl Client<'_> {
    fn broker(&mut self) -> &mut Broker {
        &mut self.desk.broker
    }

    fn dealer(&self, account: i64) -> Result<&Dealer, String> {
        (self.desk.broker.dealers())
            .find(|dealer| dealer.account.id == account)
            .ok_or_else(|| "That account has ended: `account list` shows them all".to_owned())
    }

    /// The open account called `name`, or the only one there is.
    fn pick(&self, name: Option<&str>) -> Result<Account, String> {
        let open: Vec<&Account> = self.desk.broker.dealers().map(|one| &one.account).collect();
        let named = |one: &&&Account| {
            name.is_some_and(|name| one.name.eq_ignore_ascii_case(name) || one.number == name)
        };
        match (name, &open[..]) {
            (_, []) => Err("there's no account yet: quantika-cli account open Main".into()),
            (None, [only]) => Ok((*only).clone()),
            _ => match open.iter().find(named) {
                Some(found) => Ok((*found).clone()),
                None => {
                    let names: Vec<&str> = open.iter().map(|one| one.name.as_str()).collect();
                    let which = name.map_or("which account".into(), |name| {
                        format!("no account {name} is open")
                    });
                    Err(format!("{which}: {}?", names.join(", ")))
                }
            },
        }
    }

    /// Asks the user for a yes to `what`, once they can be.
    fn yes(&self, what: &str) -> Result<(), String> {
        while !self.ask.map_or(Ok(true), |ask| ask(what))? {
            thread::sleep(Duration::from_secs(1));
        }
        Ok(())
    }

    /// Goes on if commands may trade `account`, or once its user says they may from now on.
    fn allowed(&mut self, account: i64) -> Result<(), String> {
        loop {
            let account = &self.dealer(account)?.account;
            let Some(ask) = self.ask else {
                return Ok(());
            };
            if account.agents {
                return Ok(());
            }
            let (id, name) = (account.id, account.name.clone());
            let what = format!(
                "let commands and agents trade {name}, an account of virtual money, from now on"
            );
            if ask(&what)? {
                return self.broker().let_agents(id, true).map_err(text);
            }
            // Another command may be asking just that.
            thread::sleep(Duration::from_secs(1));
            self.broker().read().map_err(text)?;
        }
    }

    /// The account called `name`, or the only one, once commands may trade it.
    fn entitled(&mut self, name: Option<&str>) -> Result<i64, String> {
        let account = self.pick(name)?.id;
        self.allowed(account)?;
        Ok(account)
    }

    fn account(&mut self, words: &[String]) -> Result<String, String> {
        let (verb, rest) = words
            .split_first()
            .map_or(("", words), |(verb, rest)| (verb.as_str(), rest));
        match verb {
            "open" => self.open(rest),
            "list" => self.list(),
            "deposit" | "withdraw" => {
                let (words, [name]) = options(rest, ["--account"], "account")?;
                let [amount] = words[..] else {
                    return Err(format!("{verb} how much? account {verb} 5000"));
                };
                let amount = Money::from_f64(over_zero(amount)?);
                let account = self.entitled(name)?;
                self.desk.refresh(&[])?;
                let amount = if verb == "deposit" { amount } else { -amount };
                let at = self.desk.now();
                self.broker().deposit(account, amount, at).map_err(text)?;
                self.show(account, Vec::new())
            }
            "convert" => {
                let (words, [name]) = options(rest, ["--account"], "account")?;
                let [amount, from, to] = words[..] else {
                    return Err("convert what? account convert 5000 EUR USD".into());
                };
                let amount = Money::from_f64(over_zero(amount)?);
                let (from, to) = (from.to_uppercase(), to.to_uppercase());
                let account = self.entitled(name)?;
                self.desk.refresh(&rates_of(&[&from, &to]))?;
                let at = self.desk.now();
                let taken =
                    (self.broker().convert(account, (&from, &to), amount, at)).map_err(text)?;
                let (given, taken) = (amount_text(amount, &from), amount_text(taken, &to));
                match self.as_json {
                    true => self.show(account, Vec::new()),
                    false => Ok(format!("Converted {given} to {taken}")),
                }
            }
            "play" => self.play(rest),
            "statement" => self.statement(rest),
            "performance" => self.performance(rest),
            "records" => self.records(),
            "reset" | "end" => {
                let [name] = rest else {
                    return Err(format!("{verb} which account? account {verb} Main"));
                };
                self.end(name, verb == "reset")
            }
            "agents" => {
                let (may, name) = match rest {
                    [on] => (on, None),
                    [on, name] => (on, Some(name.as_str())),
                    _ => return Err("account agents on, or off?".into()),
                };
                let account = match may.as_str() {
                    "on" => {
                        let account = self.entitled(name)?;
                        self.broker().let_agents(account, true).map_err(text)?;
                        account
                    }
                    "off" => {
                        let account = self.pick(name)?.id;
                        self.broker().let_agents(account, false).map_err(text)?;
                        account
                    }
                    _ => return Err("account agents on, or off?".into()),
                };
                self.show(account, Vec::new())
            }
            _ => {
                let (words, [name]) = options(words, ["--account"], "account")?;
                let name = match words[..] {
                    [] => name,
                    [name] => Some(name),
                    _ => return Err(format!("usage: quantika-cli {ACCOUNT_USAGE}")),
                };
                let account = self.pick(name)?.id;
                let missing = self.desk.refresh(&[])?;
                self.show(account, missing)
            }
        }
    }

    fn open(&mut self, words: &[String]) -> Result<String, String> {
        let Opening {
            name,
            currency,
            cash,
            kind,
            from,
        } = &opening(words)?;
        // Checked first: a yes to an account that can't be opened is a wasted one.
        let store = self.desk.broker.store();
        store.can_open(name, currency, *cash).map_err(text)?;
        if self.others.join("accounts.db").exists() {
            // A name is of one of all of them.
            let others = Store::open(&self.others);
            (others.and_then(|others| others.can_open(name, currency, *cash))).map_err(text)?;
        }
        if let Some(from) = *from {
            // What its currency was worth then, or nothing can be counted in it.
            for symbol in rates_of(&[currency]) {
                past::look(&symbol, from)?;
            }
        }
        let when = from.map_or(String::new(), |from| {
            format!(", from {} on", fmt_date(from))
        });
        self.yes(&format!(
            "open {name}, an account of virtual money that commands and agents may trade{when}"
        ))?;
        let broker = self.broker();
        let account = match *from {
            Some(from) => broker.open_past(name, currency, *kind, *cash, from),
            None => broker.open_account(name, currency, *kind, *cash, now()),
        };
        let account = account.map_err(text)?.id;
        let asked = self.ask.is_some();
        self.broker().let_agents(account, asked).map_err(text)?;
        let missing = self.desk.refresh(&[])?;
        self.show(account, missing)
    }

    /// Goes on in the past, and says what happened meanwhile.
    fn play(&mut self, words: &[String]) -> Result<String, String> {
        let clock = self.desk.now();
        let until = |word: &String| {
            let span = span(word).map(|span| later(clock, span));
            span.ok().or_else(|| parse_date(word))
        };
        let (to, name) = match words {
            [] => (None, None),
            [one] => (until(one), Some(one).filter(|one| until(one).is_none())),
            [name, long] => (until(long), Some(name)),
            _ => return Err("play how long? account play Main 2w".into()),
        };
        if let ([_, long], None) = (words, to) {
            return Err(format!("play {long}? 5d, 2w, 3m, 1y or a day: 2020-03-16"));
        }
        let account = self.entitled(name.map(String::as_str))?;
        let store = |desk: &Desk| {
            let entries = desk.broker.store().entries(account, 0);
            entries.map_err(text)
        };
        let last = store(&self.desk)?.last().map_or(0, |(id, _)| *id);
        self.desk.refresh(&[])?;
        self.desk.play(to.unwrap_or(clock + DAY))?;
        // Each night's interest would hide the rest.
        let nightly = |one: &Entry| one.what == What::Interest;
        let new =
            (store(&self.desk)?.into_iter()).filter(|(id, entry)| *id > last && !nightly(entry));
        let products = &self.desk.broker.world().products;
        let told =
            new.map(|(_, one)| format!("{}  {}", fmt_date(one.ts), entry_text(&one, products)));
        let told: Vec<String> = told.collect();
        if self.dealer(account).is_err() {
            let all = self.desk.broker.store().accounts().map_err(text)?;
            let over = all.into_iter().find(|one| one.id == account);
            let over = over.ok_or("the account is gone")?;
            let why = (over.verdict).map_or("it lost all it had", Verdict::text);
            return Err(format!("{}\n{} is over: {why}", told.join("\n"), over.name));
        }
        let shown = self.show(account, Vec::new())?;
        match self.as_json || told.is_empty() {
            true => Ok(shown),
            false => Ok(format!("{}\n\n{shown}", told.join("\n"))),
        }
    }

    /// Ends the account called `name`, and with `again` opens another like it.
    fn end(&mut self, name: &str, again: bool) -> Result<String, String> {
        let old = self.pick(Some(name))?;
        let what = match again {
            true => format!(
                "start {} again: this one ends, its statement kept, and another like it opens",
                old.name
            ),
            false => format!("end {} for good, its statement kept", old.name),
        };
        self.yes(&what)?;
        // What it's worth now goes on its last day.
        self.desk.refresh(&[])?;
        let at = self.desk.now();
        self.broker().end(old.id, at).map_err(text)?;
        let ended = format!("Ended {}: account statement {}", old.name, old.number);
        if !again {
            return Ok(ended);
        }
        let entries = self.desk.broker.store().entries(old.id, 0).map_err(text)?;
        let first = (entries.first()).and_then(|(_, deposit)| deposit.postings.first());
        let cash = first.map_or_else(|| opening_cash(&old.currency), |paid| paid.amount);
        let (name, currency, broker) = (&old.name, &old.currency, self.broker());
        let new = match old.clock {
            Some(_) => broker.open_past(name, currency, old.kind, cash, old.opened),
            None => broker.open_account(name, currency, old.kind, cash, now()),
        };
        let new = new.map_err(text)?.id;
        self.broker().let_agents(new, old.agents).map_err(text)?;
        self.show(new, Vec::new())
    }

    /// Every account there was, a line each.
    fn list(&mut self) -> Result<String, String> {
        self.desk.refresh(&[])?;
        let store = self.desk.broker.store();
        let (mut lines, mut rows) = (Vec::new(), Vec::new());
        for account in store.accounts().map_err(text)? {
            let worth = match account.ended {
                None => self.stands(account.id)?.equity,
                Some(_) => {
                    let days = store.days(account.id).map_err(text)?;
                    days.last()
                        .map_or(Money::ZERO, |(_, day)| day.equity.max(Money::ZERO))
                }
            };
            let until = match account.ended {
                Some(ended) => format!("to {}", fmt_date(ended)),
                None => "open".to_owned(),
            };
            lines.push(format!(
                "{:<16} {}  {:<6}  {:>20}  from {} {until}",
                account.name,
                account.number,
                account.kind.name(),
                amount_text(worth, &account.currency),
                fmt_date(account.opened),
            ));
            let mut row = account_json(&account);
            row["value"] = json!(worth.to_f64());
            rows.push(row);
        }
        match (self.as_json, lines.is_empty()) {
            (true, _) => Ok(Value::from(rows).to_string()),
            (false, true) => Ok(NONE.into()),
            (false, false) => Ok(lines.join("\n")),
        }
    }

    /// The account called `name`, or numbered so: of two, the one that's open, or the last to have
    /// ended.
    fn find(&self, name: &str) -> Result<Account, String> {
        let all = self.desk.broker.store().accounts().map_err(text)?;
        (all.into_iter())
            .find(|one| one.name.eq_ignore_ascii_case(name) || one.number == name)
            .ok_or_else(|| format!("no account {name}: `account list` shows them all"))
    }

    fn performance(&mut self, words: &[String]) -> Result<String, String> {
        let (names, [name]) = options(words, ["--account"], "performance")?;
        self.desk.refresh(&[])?;
        let account = match names.first().copied().or(name) {
            Some(name) => self.find(name)?,
            None => self.pick(None)?,
        };
        let record = Record::of(self.desk.broker.store(), account).map_err(text)?;
        let (did, missing) = compared(vec![record]);
        let Some((record, did)) = did.first() else {
            return Ok(String::new());
        };
        if self.as_json {
            return Ok(record_json(record, did).to_string());
        }
        let account = &record.account;
        let (closed, won) = record.closed;
        let mut rows = vec![["month", "made", "return", "S&P 500", "ahead"].map(str::to_owned)];
        rows.extend(did.months.iter().rev().map(|month| {
            let ahead = month.index.map(|index| month.grew - index);
            [
                fmt_date(month.start)[..7].to_owned(),
                signed(month.made, &account.currency),
                part(Some(month.grew)),
                part(month.index),
                ahead.map_or("–".to_owned(), |ahead| format!("{ahead:+.2}")),
            ]
        }));
        let fall = did.fall.map_or("none".to_owned(), |fall| {
            let (from, to) = (fmt_date(fall.from), fmt_date(fall.to));
            format!("{}, from {from} to {to}", part(Some(fall.part)))
        });
        let mut said = format!(
            "{}  {}  {}\nReturn        {}{}\nDeepest fall  {fall}\nClosed        \
             {closed} positions, {won} with a gain\n\n{}",
            account.name,
            account.number,
            days_text(record.open_for()),
            part(Some(did.made())),
            did.index_made().map_or(String::new(), |index| {
                let ahead = did.made() - index;
                format!("   S&P 500 {}, {}", part(Some(index)), ahead_text(ahead))
            }),
            table(&rows)
        );
        said += &missing.map_or(String::new(), |why| format!("\n\nNot compared: {why}"));
        Ok(said)
    }

    /// Every account there was, the one that made the most first.
    fn records(&mut self) -> Result<String, String> {
        self.desk.refresh(&[])?;
        let store = self.desk.broker.store();
        let all = store.accounts().map_err(text)?.into_iter();
        let all: Result<Vec<Record>, _> = all.map(|one| Record::of(store, one)).collect();
        let (mut did, missing) = compared(all.map_err(text)?);
        did.sort_by(|(_, a), (_, b)| b.made().total_cmp(&a.made()));
        if self.as_json {
            let rows = did.iter().map(|(record, did)| record_json(record, did));
            return Ok(rows.collect::<Value>().to_string());
        }
        if did.is_empty() {
            return Ok(NONE.into());
        }
        let columns = [
            "account",
            "number",
            "days",
            "return",
            "S&P 500",
            "ahead",
            "deepest fall",
            "closed",
            "won",
        ];
        let mut rows = vec![columns.map(str::to_owned)];
        rows.extend(did.iter().map(|(record, did)| {
            let ahead = did.index_made().map(|index| did.made() - index);
            let open = match (record.account.ended, record.account.verdict) {
                (None, _) => ", open",
                (_, Some(Verdict::Won)) => ", won",
                (_, Some(_)) => ", lost",
                _ => "",
            };
            [
                format!("{}{open}", record.account.name),
                record.account.number.clone(),
                record.open_for().to_string(),
                part(Some(did.made())),
                part(did.index_made()),
                ahead.map_or("–".to_owned(), |ahead| format!("{ahead:+.2}")),
                part(did.fall.map(|fall| fall.part)),
                record.closed.0.to_string(),
                record.closed.1.to_string(),
            ]
        }));
        let missing = missing.map_or(String::new(), |why| format!("\n\nNot compared: {why}"));
        Ok(table(&rows) + &missing)
    }

    fn stands(&self, account: i64) -> Result<Standing, String> {
        let dealer = self.dealer(account)?;
        dealer.standing(self.desk.broker.world()).map_err(text)
    }

    /// How `account` stands, with why anything is `missing`.
    fn show(&self, account: i64, missing: Vec<String>) -> Result<String, String> {
        let (dealer, world) = (self.dealer(account)?, self.desk.broker.world());
        let days = self.desk.broker.store().days(account).map_err(text)?;
        let stands = self.stands(account)?;
        let (today, percent) = today(&days, &stands, self.desk.now());
        let store = self.desk.broker.store();
        let goes = dealer
            .challenge(store, &stands, self.desk.now())
            .map_err(text)?;
        let least = goes.map(|goes| goes.least(stands.equity));
        if self.as_json {
            let mut said = account_json(&dealer.account);
            let float = |amount: Money| amount.to_f64();
            let cash = (dealer.book.of(Ledger::Cash)).map(|(_, of, has)| (of, float(has)));
            let more = json!({
                "value": float(stands.equity), "today": float(today), "today_percent": percent,
                "paid_in": float(stands.paid_in), "cash": cash.collect::<BTreeMap<_, _>>(),
                "margin_used": float(stands.used), "margin_ordered": float(stands.reserved),
                "available": float(stands.free()), "margin_level": stands.level(),
                "made": {"open": float(stands.open), "closed": float(stands.closed),
                    "income": float(stands.income), "currency": float(stands.currency)},
                "positions": positions_json(dealer, world, &stands, least),
                "orders": (dealer.orders.iter())
                    .map(|order| order_json(order, None, &dealer.account, world))
                    .collect::<Vec<_>>(),
                "missing": missing,
                "challenge": goes.map(|goes| json!({"to_go": float(goes.to_go),
                    "left_today": float(goes.today), "left_in_all": float(goes.in_all)})),
            });
            for (key, value) in more.as_object().into_iter().flatten() {
                said[key] = value.clone();
            }
            return Ok(said.to_string());
        }
        let account = &dealer.account;
        let currency = account.currency.as_str();
        let who = match account.agents {
            true => "commands and agents may trade it",
            false => "only you may trade it",
        };
        let cash: Vec<String> = (dealer.book.of(Ledger::Cash))
            .map(|(_, of, has)| amount_text(has, of))
            .collect();
        let bare = |amount| yahoo::format_price(amount, quantika_broker::places(currency));
        let mut said = format!(
            "{}  {}  {} account, {who}\n\
             Value      {}   today {} ({})   in all {}\n\
             Cash       {}\n\
             Margin     {} used, {} for orders, {} available",
            account.name,
            account.number,
            account.kind.name(),
            amount_text(stands.equity, currency),
            signed(today, currency),
            part(Some(percent)),
            signed(stands.equity - stands.paid_in, currency),
            cash.join("   "),
            bare(stands.used.to_f64()),
            bare(stands.reserved.to_f64()),
            bare(stands.free().to_f64()),
        );
        if let Some(level) = stands.level() {
            said += &format!(", level {:.0}%", level * 100.0);
            if level < 1.0 {
                said += "\nMARGIN CALL: only orders that close pass, and under 50% positions are \
                         closed for you";
            }
        }
        if let Some(clock) = world.clock {
            said += &format!("\nIn the past  it's {} UTC there", fmt_ts(clock));
        }
        if let Some(goes) = &goes {
            said += &format!("\nChallenge  {}", challenge_text(goes, stands.paid_in));
        }
        if !stands.lines.is_empty() {
            said += &format!("\n\n{}", positions_text(dealer, world, &stands, least));
        }
        if !dealer.orders.is_empty() {
            let orders = dealer.orders.iter();
            let lines: Vec<String> = orders.map(|order| order_line(order, None, world)).collect();
            said += &format!("\n\n{}", lines.join("\n"));
        }
        for why in missing {
            said += &format!("\nNot up to date: {why}");
        }
        Ok(said)
    }

    /// The entries of an account, ended or not, each with what it moved and what that left.
    fn statement(&mut self, words: &[String]) -> Result<String, String> {
        let (names, [from, to, name]) =
            options(words, ["--from", "--to", "--account"], "statement")?;
        let day = |given: Option<&str>| match given {
            Some(day) => {
                (parse_date(day).map(Some)).ok_or_else(|| format!("{day} isn't a YYYY-MM-DD date"))
            }
            None => Ok(None),
        };
        let (from, to) = (day(from)?.unwrap_or(0), day(to)?.map(|to| to + DAY));
        self.desk.refresh(&[])?;
        let store = self.desk.broker.store();
        let account = match names.first().copied().or(name) {
            Some(name) => self.find(name)?,
            None => self.pick(None)?,
        };
        let products = &self.desk.broker.world().products;
        let (mut lines, mut rows) = (Vec::new(), Vec::new());
        let entries = store.entries(account.id, 0).map_err(text)?;
        for (entry, cash) in moves(&entries) {
            if entry.ts < from || to.is_some_and(|to| entry.ts >= to) {
                continue;
            }
            let what = entry_text(entry, products);
            let mut moved: Vec<String> = (cash.iter())
                .map(|(of, amount, left)| {
                    let (amount, left) = (signed(*amount, of), amount_text(*left, of));
                    format!("{amount:>20} {left:>20}")
                })
                .collect();
            if moved.is_empty() {
                moved.push(String::new());
            }
            for (at, moved) in moved.iter().enumerate() {
                let (ts, what) = match at {
                    0 => (fmt_ts(entry.ts), what.as_str()),
                    _ => Default::default(),
                };
                lines.push(format!("{ts:<16}  {what:<44}{moved}").trim_end().to_owned());
            }
            let float = |of: &str, amount: Money| (of.to_owned(), json!(amount.to_f64()));
            let left = cash.iter().map(|(of, _, left)| float(of, *left));
            rows.push(json!({
                "time": fmt_rfc3339(entry.ts), "what": entry.what.name(), "text": what,
                "symbol": entry.product.and_then(|id| products.get(&id)).map(|one| &one.symbol),
                "order": entry.order, "price": entry.price.map(Price::to_f64),
                "made": gain(entry).map(|(made, _)| made.to_f64()),
                "left": left.collect::<serde_json::Map<_, _>>(),
                "cash": (cash.iter()).map(|(of, amount, _)| float(of, *amount))
                    .collect::<serde_json::Map<_, _>>(),
            }));
        }
        if self.as_json {
            return Ok(Value::from(rows).to_string());
        }
        let ended = account.ended.map_or(String::new(), |ended| {
            format!(", ended {}", fmt_date(ended))
        });
        lines.insert(
            0,
            format!(
                "{}  {}  opened {}{ended}. Times are in UTC.",
                account.name,
                account.number,
                fmt_date(account.opened)
            ),
        );
        Ok(lines.join("\n"))
    }

    /// The market `symbol`, as it was then for accounts in the past.
    fn market(&self, symbol: &str) -> Result<Market, String> {
        let found = market(symbol)?;
        match self.desk.broker.world().clock {
            Some(clock) => found.then(clock),
            None => Ok(found),
        }
    }

    fn order(&mut self, side: Side, words: &[String]) -> Result<String, String> {
        let wanted = Wanted::parse(side, words, self.all)?;
        if let Some(basket) = basket_of(&wanted.symbol)? {
            return self.basket(&wanted, &basket);
        }
        let (account, product, order) = self.drafted(&wanted)?;
        let at = self.desk.now();
        let placed = (self.broker().place(account, &product, order, at)).map_err(text)?;
        self.said(&[placed])
    }

    /// A basket's members, each an order of its own in the basket's weights, all drafted before
    /// any is sent, so that one that can't be stops them all.
    fn basket(&mut self, wanted: &Wanted, basket: &Basket) -> Result<String, String> {
        if wanted.terms != Terms::default() || wanted.way.is_some() || wanted.until.is_some() {
            return Err(
                "a basket trades at the price now, in each of its members' usual way".into(),
            );
        }
        let mut drafts = Vec::new();
        for (symbol, weight) in &basket.members {
            let size = match &wanted.size {
                Size::Worth(amount, currency) => {
                    Size::Worth(amount * weight.abs(), currency.clone())
                }
                Size::Part(part) => Size::Part(part * weight.abs()),
                _ => {
                    return Err(format!(
                        "how much of {}? 10000 USD or 10% of the account; close closes it",
                        wanted.symbol
                    ));
                }
            };
            // A member it's short of is sold as the basket's bought.
            let side = match (wanted.side, *weight < 0.0) {
                (side, false) => side,
                (Side::Buy, true) => Side::Sell,
                (Side::Sell, true) => Side::Buy,
            };
            let member = Wanted {
                side,
                symbol: symbol.clone(),
                size,
                ..wanted.clone()
            };
            drafts.push(
                self.drafted(&member)
                    .map_err(|why| format!("{symbol}: {why}"))?,
            );
        }
        let mut placed = Vec::new();
        for (account, product, order) in drafts {
            let at = self.desk.now();
            let sent = (self.broker().place(account, &product, order, at)).map_err(text);
            match sent {
                Ok(order) if order.status != Status::Rejected => placed.push(order),
                // ponytail: what went before one is refused stays, as a broker's would; told of,
                // not undone.
                refused => {
                    let why = refused.map_or_else(|why| why, |order| order.reason);
                    let went = match placed.is_empty() {
                        true => String::new(),
                        false => format!(". What went before it:\n{}", self.said(&placed)?),
                    };
                    return Err(format!("{}: {why}{went}", product.symbol));
                }
            }
        }
        self.said(&placed)
    }

    /// The account `wanted` is for, and the product and order it asks for there, with the prices
    /// it needs looked at.
    fn drafted(&mut self, wanted: &Wanted) -> Result<(i64, Product, Order), String> {
        let account = self.entitled(wanted.account.as_deref())?;
        let (dealer, world) = (self.dealer(account)?, self.desk.broker.world());
        // The month that's held is the one meant.
        let held = dealer.contract(world, &known_as(&wanted.symbol));
        let found = self.market(held.map_or(&wanted.symbol, |held| &held.symbol))?;
        // What it's paid in is looked at too: the account may have none of it yet.
        let product = &found.ways[0];
        let mut also = rates_of(&[product.pays_in(), wanted.size.currency().unwrap_or("USD")]);
        also.extend(product.underlying.clone());
        also.push(product.symbol.clone());
        let began = world.clock.map_or_else(now, |_| 0);
        let missing = self.desk.refresh(&also)?;
        for symbol in &also {
            if self
                .desk
                .mark(symbol)
                .is_none_or(|mark| mark.looked < began)
            {
                let why = missing.join("; ");
                return Err(format!("{symbol} can't be looked at now: {why}"));
            }
        }
        let (dealer, world) = (self.dealer(account)?, self.desk.broker.world());
        let (product, order) = wanted.draft(&found, dealer, world, self.who)?;
        Ok((account, product, order))
    }

    /// What the orders of `account` that filled did, by their ids.
    fn fills(&self, account: i64) -> Result<HashMap<i64, Entry>, String> {
        let entries = self.desk.broker.store().entries(account, 0);
        let entries = entries.map_err(text)?.into_iter();
        Ok(entries
            .filter_map(|(_, entry)| Some((entry.order?, entry)))
            .collect())
    }

    /// What came of `orders`, just sent or changed, one after another.
    fn said(&mut self, orders: &[Order]) -> Result<String, String> {
        if let Some(order) = orders.iter().find(|one| one.status == Status::Rejected) {
            return Err(order.reason.clone());
        }
        if self.as_json {
            return self.lines(orders, "");
        }
        self.desk.foresee();
        let world = self.desk.broker.world();
        let mut lines = Vec::new();
        for order in orders {
            let fills = self.fills(order.account)?;
            match fills.get(&order.id) {
                Some(fill) => lines.push(fill_text(fill, &world.products)),
                None => lines.push(order_line(order, None, world)),
            }
            if order.stop_loss.or(order.take_profit).is_some() && order.price.is_some() {
                let waiting = self.dealer(order.account)?.orders.iter();
                let exits = waiting.filter(|one| one.product == order.product && one.reduce);
                lines.extend(exits.map(|one| order_line(one, None, world)));
            }
        }
        Ok(lines.join("\n"))
    }

    /// A line each on `orders`, those of an account, or a JSON list of them.
    fn lines(&self, orders: &[Order], none: &str) -> Result<String, String> {
        let world = self.desk.broker.world();
        let filled = orders.iter().find(|one| one.status == Status::Filled);
        let fills = filled.map_or(Ok(HashMap::new()), |one| self.fills(one.account))?;
        if self.as_json {
            let accounts = self.desk.broker.store().accounts().map_err(text)?;
            let all = orders.iter().filter_map(|order| {
                let account = accounts.iter().find(|one| one.id == order.account)?;
                Some(order_json(order, fills.get(&order.id), account, world))
            });
            return Ok(Value::from_iter(all).to_string());
        }
        if orders.is_empty() {
            return Ok(none.to_owned());
        }
        let lines = (orders.iter()).map(|order| order_line(order, fills.get(&order.id), world));
        Ok(lines.collect::<Vec<_>>().join("\n"))
    }

    fn orders(&mut self, words: &[String]) -> Result<String, String> {
        match words
            .split_first()
            .map(|(verb, rest)| (verb.as_str(), rest))
        {
            Some(("cancel", rest)) => self.cancel(rest),
            Some(("change", rest)) => self.change(rest),
            _ => {
                let (names, [name]) = options(words, ["--account"], "orders")?;
                let account = self.pick(names.first().copied().or(name))?.id;
                self.desk.refresh(&[])?;
                let store = self.desk.broker.store();
                let orders = store.orders(account, self.all).map_err(text)?;
                self.lines(&orders, "No order waits")
            }
        }
    }

    /// The order with the id `given`, of an account that commands may trade.
    fn found(&mut self, given: &str) -> Result<Order, String> {
        let id = given.parse::<i64>();
        let id = id.map_err(|_| format!("{given} isn't an order's number"))?;
        let order = self.desk.broker.store().order(id).map_err(text)?;
        let order = order.ok_or_else(|| format!("there's no order {id}"))?;
        self.allowed(order.account)?;
        Ok(order)
    }

    fn cancel(&mut self, words: &[String]) -> Result<String, String> {
        let (ids, [name]) = options(words, ["--account"], "orders cancel")?;
        let orders = match (self.all, &ids[..]) {
            (true, []) => {
                let account = self.entitled(name)?;
                self.dealer(account)?.orders.clone()
            }
            (false, [_, ..]) => {
                let orders: Result<Vec<Order>, String> =
                    ids.iter().map(|id| self.found(id)).collect();
                orders?
            }
            _ => return Err("cancel which? orders cancel 12, or --all".into()),
        };
        let mut done = Vec::new();
        for order in orders {
            let at = self.desk.now();
            (self.broker().cancel(order.account, order.id, at))
                .map_err(|why| format!("order {}: {why}", order.id))?;
            done.extend(self.desk.broker.store().order(order.id).map_err(text)?);
        }
        self.lines(&done, "No order waits")
    }

    fn change(&mut self, words: &[String]) -> Result<String, String> {
        let named = [
            "--qty", "--limit", "--stop", "--trail", "--sl", "--tp", "--until",
        ];
        let (ids, [qty, limit, stop, trail, stop_loss, take_profit, until]) =
            options(words, named, "orders change")?;
        let [id] = ids[..] else {
            return Err("change which? orders change 12 --limit 340".into());
        };
        let terms = Terms {
            limit: Level::given(limit)?,
            stop: Level::given(stop)?,
            trail: Level::given(trail)?,
            stop_loss: Level::given(stop_loss)?,
            take_profit: Level::given(take_profit)?,
        };
        let qty = qty.map(over_zero).transpose()?;
        let old = self.found(id)?;
        let product = self.desk.broker.world().product(old.product);
        let product = product.map_err(text)?.clone();
        self.desk.refresh(std::slice::from_ref(&product.symbol))?;
        let last = self.desk.broker.world().marks.price(&product);
        let mut new = terms.order(old.clone(), last.map_err(text)?, product.decimals)?;
        new.qty = qty.map(Qty::from_f64).or(old.qty);
        if let Some(until) = until {
            let found = self.market(&product.symbol)?;
            new.until = days_end(until, found.zone, &found.look, self.desk.now())?;
        }
        let at = self.desk.now();
        let changed = (self.broker().change(old.account, old.id, &new, at)).map_err(text)?;
        self.said(&[changed])
    }

    fn close(&mut self, words: &[String]) -> Result<String, String> {
        let (symbols, [way, name]) = options(words, ["--as", "--account"], "close")?;
        let way = way.map(way_of).transpose()?;
        let symbol = match (self.all, &symbols[..]) {
            (true, []) => None,
            (_, [_, ..]) => Some(known_as(&symbols.join(" "))),
            _ => return Err(format!("usage: quantika-cli {CLOSE_USAGE}")),
        };
        // A basket's are its members'.
        let members = match symbol.as_deref().map(basket_of).transpose()?.flatten() {
            Some(basket) => basket
                .members
                .into_iter()
                .map(|(one, _)| known_as(&one))
                .collect(),
            None => Vec::from_iter(symbol.clone()),
        };
        let account = self.entitled(name)?;
        let world = self.desk.broker.world();
        let held: Vec<(Product, Side)> = (self.dealer(account)?.book.positions())
            .filter_map(|(id, held)| {
                let out = if held.qty > Qty::ZERO {
                    Side::Sell
                } else {
                    Side::Buy
                };
                Some((world.products.get(&id)?.clone(), out))
            })
            .filter(|(one, _)| way.is_none_or(|way| one.kind == way))
            .filter(|(one, _)| {
                let named = |symbol: &String| {
                    let known = [&one.symbol, &one.market()].contains(&symbol);
                    let on = self.all && one.underlying.as_ref() == Some(symbol);
                    known || on || one.title().eq_ignore_ascii_case(symbol)
                };
                symbol.is_none() || members.iter().any(named)
            })
            .collect();
        if held.is_empty() {
            return Err(match symbol {
                Some(symbol) => format!("there's no {symbol} to close"),
                None => "there's nothing to close".to_owned(),
            });
        }
        let symbols: Vec<String> = held.iter().map(|(one, _)| one.symbol.clone()).collect();
        self.desk.refresh(&symbols)?;
        let mut done = Vec::new();
        for (product, out) in held {
            let order = Order::new(out, None, self.who);
            let at = self.desk.now();
            let placed = self.broker().place(account, &product, order, at);
            done.push(placed.map_err(|why| format!("{}: {why}", product.symbol))?);
        }
        self.said(&done)
    }
}

/// The basket `symbol` is, if it's `basket:NAME`.
fn basket_of(symbol: &str) -> Result<Option<Basket>, String> {
    match symbol.split_once(':') {
        Some((venue, name)) if venue.eq_ignore_ascii_case(basket::VENUE) => {
            Basket::named(name).map(Some)
        }
        _ => Ok(None),
    }
}

/// What the words after `buy` or `sell` ask for.
#[derive(Clone, Debug, PartialEq)]
pub struct Wanted {
    pub side: Side,
    pub symbol: String,
    pub size: Size,
    /// How it's to be held, if not in the usual way.
    pub way: Option<Kind>,
    pub terms: Terms,
    /// The day it's given up after.
    pub until: Option<String>,
    pub account: Option<String>,
}

impl Wanted {
    /// Reads `words`: with `all`, they said `--all`.
    pub fn parse(side: Side, words: &[String], all: bool) -> Result<Wanted, String> {
        let named = [
            "--as",
            "--limit",
            "--stop",
            "--trail",
            "--sl",
            "--tp",
            "--until",
            "--account",
        ];
        let (
            words,
            [
                way,
                limit,
                stop,
                trail,
                stop_loss,
                take_profit,
                until,
                account,
            ],
        ) = options(words, named, side.name())?;
        // An option's name is three words, if they aren't given as one.
        let option = words.get(..3).map(|three| three.join(" "));
        let option = option.filter(|name| Contract::named(name).is_some());
        let rest = if option.is_some() { 3 } else { 1 };
        let symbol = option.or_else(|| words.first().map(|word| (*word).to_owned()));
        let mut size = words
            .iter()
            .skip(rest)
            .copied()
            .collect::<Vec<_>>()
            .join(" ");
        if all {
            size = "all".to_owned();
        }
        let (Some(symbol), false) = (symbol, size.is_empty()) else {
            return Err(format!("usage: quantika-cli {ORDER_USAGE}"));
        };
        Ok(Wanted {
            side,
            symbol,
            size: Size::parse(&size)?,
            way: way.map(way_of).transpose()?,
            terms: Terms {
                limit: Level::given(limit)?,
                stop: Level::given(stop)?,
                trail: Level::given(trail)?,
                stop_loss: Level::given(stop_loss)?,
                take_profit: Level::given(take_profit)?,
            },
            until: until.map(str::to_owned),
            account: account.map(str::to_owned),
        })
    }

    /// The order that is for `dealer`'s account in the market `found`, at the prices in `world`,
    /// sent by `who`, and what it's for.
    pub fn draft(
        &self,
        found: &Market,
        dealer: &Dealer,
        world: &World,
        who: &str,
    ) -> Result<(Product, Order), String> {
        let product = match self.way {
            Some(way) => found.ways.iter().find(|one| one.kind == way),
            None => usual(found, &dealer.account),
        };
        let mut product = (product.cloned()).ok_or_else(|| {
            let ways: Vec<&str> = found.ways.iter().map(|one| one.kind.name()).collect();
            format!("{} is held as {}", self.symbol, ways.join(" or "))
        })?;
        product.id = (world.products.values())
            .find(|one| one.symbol == product.symbol && one.kind == product.kind)
            .map_or(0, |one| one.id);

        let last = world.marks.price(&product).map_err(text)?;
        let order = Order::new(self.side, None, who);
        let mut order = self.terms.order(order, last, product.decimals)?;
        order.placed = world.now();
        let near = order.near().unwrap_or(last);
        let equity = dealer.standing(world).map_err(text)?.equity;
        let equity = (equity, dealer.account.currency.as_str());
        order.qty = (self.size).count(&product, near, order.stop_loss, equity, &world.marks)?;
        if let Some(until) = &self.until {
            order.until = days_end(until, found.zone, &found.look, order.placed)?;
        }
        if let (Some(most), Some(qty)) = (found.most, order.signed()) {
            // As a pool's coin is in dollars, so is what's in it.
            let held = dealer.book.position(product.id).qty;
            let more = (held + qty).abs() > held.abs();
            if more && product.value(held + qty, near).abs() > Money::from_f64(most) {
                let most = amount_text(Money::from_f64(most), "USD");
                return Err(format!("Its pool has {most} of it: nobody can hold more"));
            }
        }
        Ok((product, order))
    }
}

/// What a market is held as in `account` unless its user says: the usual way, or in a cash account
/// one that's owned.
pub(crate) fn usual<'a>(found: &'a Market, account: &Account) -> Option<&'a Product> {
    let cash = account.kind == AccountKind::Cash;
    (found.ways.iter())
        .find(|one| !cash || one.kind.owned())
        .or(found.ways.first())
}

/// The account that the words after `account open` ask for.
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    pub name: String,
    pub currency: String,
    /// What it opens with.
    pub cash: Money,
    pub kind: AccountKind,
    /// The day it starts on, if that's in the past.
    pub from: Option<Ts>,
}

pub fn opening(words: &[String]) -> Result<Opening, String> {
    let named = ["--currency", "--cash", "--kind", "--from"];
    let (names, [currency, cash, kind, from]) = options(words, named, "account open")?;
    let [name] = names[..] else {
        return Err("open an account called what? account open Main".into());
    };
    let currency = currency.map_or_else(|| home_currency().into(), str::to_uppercase);
    let cash = match cash {
        Some(cash) => Money::from_f64(over_zero(cash)?),
        None => opening_cash(&currency),
    };
    let kind = match kind {
        Some(kind) => AccountKind::parse(kind)
            .ok_or_else(|| format!("no kind {kind}: an account is margin, cash or challenge"))?,
        None => AccountKind::Margin,
    };
    quantika_broker::can_open(name, &currency, cash).map_err(text)?;
    let day = |day| parse_date(day).filter(|day| *day <= now() - DAY);
    let from = (from.map(|from| day(from).ok_or("--from is a day in the past: 2020-02-03")))
        .transpose()?;
    Ok(Opening {
        name: name.trim().to_owned(),
        currency,
        cash,
        kind,
        from,
    })
}

/// The symbols that say what `currencies` are worth.
pub(crate) fn rates_of(currencies: &[&str]) -> Vec<String> {
    let mut symbols: Vec<String> = (currencies.iter())
        .filter(|currency| **currency != "USD")
        .map(|currency| rate_symbol(currency).0)
        .collect();
    symbols.dedup();
    symbols
}

fn number(text: &str) -> Result<f64, String> {
    let number = text.parse::<f64>().ok().filter(|number| number.is_finite());
    number.ok_or_else(|| match text.contains(',') {
        true => format!("{text}: write it without commas, 1250.50"),
        false => format!("{text} isn't a number"),
    })
}

/// How a market is held, by its name: `cfd`.
fn way_of(name: &str) -> Result<Kind, String> {
    Kind::parse(name).ok_or_else(|| format!("no --as {name}: share, future, cfd…"))
}

fn over_zero(text: &str) -> Result<f64, String> {
    match number(text)? {
        number if number > 0.0 => Ok(number),
        _ => Err(format!("{text} isn't over 0")),
    }
}

/// How many to trade, as it's typed.
#[derive(Clone, Debug, PartialEq)]
pub enum Size {
    /// `25`
    Units(f64),
    /// `5000 EUR` worth.
    Worth(f64, String),
    /// `10%` of what the account is worth.
    Part(f64),
    /// `risk 1%`: as many as lose that part of the account at the stop loss.
    Risk(f64),
    /// `all` that's held.
    All,
}

impl Size {
    pub fn parse(given: &str) -> Result<Size, String> {
        let words: Vec<&str> = given.split_whitespace().collect();
        let percent = |part: &str| over_zero(part.strip_suffix('%').unwrap_or(part));
        let letters = |word: &str| word.chars().all(|c| c.is_ascii_alphabetic());
        match words[..] {
            ["all"] => Ok(Size::All),
            ["risk", part] => Ok(Size::Risk(percent(part)?)),
            [part] if part.ends_with('%') => Ok(Size::Part(percent(part)?)),
            [units] => Ok(Size::Units(over_zero(units)?)),
            [amount, currency] if letters(currency) => {
                Ok(Size::Worth(over_zero(amount)?, currency.to_uppercase()))
            }
            _ => Err("how many? 25, 5000 EUR, 10%, risk 1% or all".into()),
        }
    }

    /// The currency it's in, if it's of one.
    pub fn currency(&self) -> Option<&str> {
        match self {
            Size::Worth(_, currency) => Some(currency),
            _ => None,
        }
    }

    /// How many of `product` that is at `price`, with its stop loss at `stop`, for an account
    /// that's worth `equity`. None is all that's held.
    pub fn count(
        &self,
        product: &Product,
        price: Price,
        stop: Option<Price>,
        (equity, own): (Money, &str),
        marks: &Marks,
    ) -> Result<Option<Qty>, String> {
        let part = |percent: &f64| equity * (percent / 100.0);
        let (amount, currency, each) = match self {
            Size::All => return Ok(None),
            Size::Units(units) => return Ok(Some(Qty::from_f64(*units))),
            Size::Worth(amount, currency) => (Money::from_f64(*amount), currency.as_str(), price),
            Size::Part(percent) => (part(percent), own, price),
            Size::Risk(percent) => {
                let stop = stop.ok_or("risk goes with a stop loss, where it's lost: --sl")?;
                (part(percent), own, price - stop)
            }
        };
        let paid = marks.convert(amount, currency, product.pays_in());
        let each = product.value(Qty::from_f64(1.0), each).to_f64().abs();
        let qty = product.round(paid.map_err(text)?.to_f64() / each);
        match qty > Qty::ZERO {
            true => Ok(Some(qty)),
            false => Err(format!(
                "{} is less than the least of it",
                amount_text(amount, currency)
            )),
        }
    }
}

/// A price as it's typed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Level {
    /// `340.5`
    At(f64),
    /// `3%` from the price it goes with.
    Away(f64),
    /// `2R`: so many times as far as the stop loss.
    Times(f64),
}

impl Level {
    pub fn parse(given: &str) -> Result<Level, String> {
        let (last, rest) = (given.chars().last(), given.len().saturating_sub(1));
        match last {
            // Which side it goes is clear, so -3% and 3% are the same.
            Some('%') => {
                let away = given[..rest].trim_start_matches(['-', '+']);
                Ok(Level::Away(over_zero(away)?))
            }
            Some('R' | 'r') => Ok(Level::Times(over_zero(&given[..rest])?)),
            _ => Ok(Level::At(number(given)?)),
        }
    }

    fn given(given: Option<&str>) -> Result<Option<Level>, String> {
        given.map(Level::parse).transpose()
    }

    /// The price that is, over `near` or under it, where the stop loss is `risk` away. Those
    /// that are worked out have the market's `decimals`.
    pub fn price(
        self,
        near: Price,
        over: bool,
        risk: Option<Price>,
        decimals: usize,
    ) -> Result<Price, String> {
        let away = match self {
            Level::At(price) => return Ok(Price::from_f64(price)),
            Level::Away(percent) => near.to_f64().abs() * percent / 100.0,
            Level::Times(times) => {
                let risk = risk.ok_or("R is what the stop loss risks: --tp 2R goes with --sl")?;
                risk.to_f64().abs() * times
            }
        };
        let price = near.to_f64() + if over { away } else { -away };
        let tick = Price(10_i64.pow(9 - decimals.min(9) as u32));
        Ok(Price::from_f64(price).round_to(tick))
    }
}

/// An order's prices, as they're typed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Terms {
    pub limit: Option<Level>,
    pub stop: Option<Level>,
    pub trail: Option<Level>,
    pub stop_loss: Option<Level>,
    pub take_profit: Option<Level>,
}

impl Terms {
    /// `order` with those of its prices that are given, for a market that's at `last`.
    pub fn order(&self, mut order: Order, last: Price, decimals: usize) -> Result<Order, String> {
        let buy = order.side == Side::Buy;
        let price = |level: Level, near, over, risk| level.price(near, over, risk, decimals);
        if let Some(limit) = self.limit {
            order.limit = Some(price(limit, last, !buy, None)?);
        }
        if let Some(stop) = self.stop {
            (order.stop, order.trail) = (Some(price(stop, last, buy, None)?), None);
        }
        if let Some(trail) = self.trail {
            let behind = match trail {
                Level::At(behind) => Price::from_f64(behind),
                _ => price(trail, last, true, None)? - last,
            };
            (order.trail, order.stop) = (Some(behind), None);
        }
        let near = order.near().unwrap_or(last);
        if let Some(stop) = self.stop_loss {
            order.stop_loss = Some(price(stop, near, !buy, None)?);
        }
        if let Some(target) = self.take_profit {
            let risk = order.stop_loss.map(|stop| near - stop);
            order.take_profit = Some(price(target, near, buy, risk)?);
        }
        Ok(order)
    }
}

/// When an order that's good until `given` is given up: as that day ends where its market is,
/// `zone` ahead of UTC. None is never.
pub fn days_end(given: &str, zone: Ts, look: &Look, now: Ts) -> Result<Option<Ts>, String> {
    let day = |ts: Ts| (ts + zone).div_euclid(DAY) * DAY;
    let last = match given {
        "cancelled" => return Ok(None),
        "today" => {
            // With its session over, or none that day, it's good for the next. A holiday's isn't
            // known of, but none goes on into its evening.
            let mut last = day(now);
            let weekend = |day| matches!(weekday(day), "Sat" | "Sun");
            let evening = now + zone - last >= 18 * HOUR;
            if !look.open && (evening || day(look.at) == last) {
                last += DAY;
            }
            while !look.open && weekend(last) {
                last += DAY;
            }
            last
        }
        date => parse_date(date)
            .ok_or_else(|| format!("until {date}? today, cancelled or a YYYY-MM-DD date"))?,
    };
    Ok(Some(last + DAY - zone))
}

/// `amount` with its sign, up or down: `+33.50 USD`.
pub fn signed(amount: Money, currency: &str) -> String {
    let sign = if amount > Money::ZERO { "+" } else { "" };
    format!("{sign}{}", amount_text(amount, currency))
}

/// What an account that `stands` so made since the day of `ts` began, and in percent of what it
/// was then: `days` are those it was open.
pub fn today(days: &[(Ts, Day)], stands: &Standing, ts: Ts) -> (Money, f64) {
    let midnight = ts.div_euclid(DAY) * DAY;
    let before = days.iter().rev().find(|(day, _)| *day < midnight);
    let made = |equity: Money, paid_in: Money| equity - paid_in;
    let was = before.map_or(Money::ZERO, |(_, day)| made(day.equity, day.paid_in));
    let change = made(stands.equity, stands.paid_in) - was;
    let from = (stands.equity - change).to_f64();
    let part = match from > 0.0 {
        true => change.to_f64() / from * 100.0,
        false => 0.0,
    };
    (change, part)
}

/// A line on `order`: what it waits for, or what it came to, which for one that filled is `fill`.
pub fn order_line(order: &Order, fill: Option<&Entry>, world: &World) -> String {
    let Some(product) = world.products.get(&order.product) else {
        return String::new();
    };
    let status = order.status.name();
    let status = format!("{}{}", status[..1].to_uppercase(), &status[1..]);
    let mut line = match fill {
        Some(fill) => format!("Order {}: {}", order.id, fill_text(fill, &world.products)),
        None => format!("Order {}: {}", order.id, order_text(order, product)),
    };
    line += &match order.done {
        Some(done) => format!(". {status} {} UTC", fmt_ts(done)),
        None => format!(". {}", waits_for(order, product, world)),
    };
    if !order.reason.is_empty() {
        line += &format!(": {}", order.reason);
    }
    line
}

/// What `order` for `product` asks for: `buy 25 AAPL at 340.00 or less`.
pub fn order_text(order: &Order, product: &Product) -> String {
    let price = |price: Price| price_text(price, product.decimals);
    let better = match order.side {
        Side::Buy => "or less",
        Side::Sell => "or more",
    };
    let when = match (order.trail, order.stop, order.limit) {
        (Some(trail), None, _) => format!("{} behind its best price", price(trail)),
        (Some(trail), Some(stop), _) => {
            format!(
                "{} behind its best price, now {}",
                price(trail),
                price(stop)
            )
        }
        (None, Some(stop), None) => format!("once it's at {}", price(stop)),
        (None, Some(stop), Some(limit)) => {
            format!("once it's at {}, at {} {better}", price(stop), price(limit))
        }
        (None, None, Some(limit)) => format!("at {} {better}", price(limit)),
        (None, None, None) => "at the next price".to_owned(),
    };
    let qty = order.qty.map_or("all".to_owned(), qty_text);
    let mut text = format!("{} {qty} {} {when}", order.side.name(), product.title());
    for (what, level) in [
        ("stop loss", order.stop_loss),
        ("take profit", order.take_profit),
    ] {
        if let Some(level) = level {
            text += &format!(", {what} {}", price(level));
        }
    }
    if let Some(until) = order.until {
        text += &format!(", until {} UTC", fmt_ts(until));
    }
    text
}

/// What `order` for `product`, which isn't filled, waits for by now, or by when it is in `world`.
pub fn waits_for(order: &Order, product: &Product, world: &World) -> String {
    let look = (world.marks.0.get(&product.symbol)).map_or_else(Look::default, |mark| mark.look);
    let (now, past) = (world.now(), world.clock.is_some());
    let clock = |ts: Ts| fmt_ts(ts)[11..].to_owned();
    let last = look.price.to_f64();
    let opens = world.opens.get(&product.symbol).copied();
    let at = |at: Ts| format!("{} {} UTC", weekday(at), clock(at));
    match (order.near(), look.open || past) {
        (Some(near), open) => {
            let away = (near.to_f64() - last).abs() / last.abs() * 100.0;
            let shut = match opens {
                _ if open => String::new(),
                Some(opens) if opens > now => format!(", shut until {}", at(opens)),
                _ => ", and its market is shut".to_owned(),
            };
            format!("{away:.2}% away{shut}")
        }
        (None, false) => match opens {
            Some(opens) if opens > now => {
                format!("Fills {}, in {}", at(opens), fmt_span(opens - now))
            }
            // Its prices take a while to come, or it's a holiday.
            Some(_) => "Fills at its first price since it opened".to_owned(),
            None => "Fills when its market opens".to_owned(),
        },
        (None, true) if past => "Fills at the next bar's open".to_owned(),
        (None, true) if look.delay > 0 => format!(
            "Fills at the price of {}, known at about {} UTC",
            clock(order.placed),
            clock((order.placed + look.delay).max(now))
        ),
        (None, true) => "Fills at the next price".to_owned(),
    }
}

/// Cash that an entry moved: in which currency, how much, and what that left of it.
pub type Moved<'a> = (&'a str, Money, Money);

/// Each of `entries`, all of an account's from its first, with the cash it moved.
pub fn moves(entries: &[(i64, Entry)]) -> Vec<(&Entry, Vec<Moved<'_>>)> {
    let mut has: HashMap<&str, Money> = HashMap::new();
    let moved = entries.iter().map(|(_, entry)| {
        let mut cash: BTreeMap<&str, Money> = BTreeMap::new();
        for posting in (entry.postings.iter()).filter(|one| one.ledger == Ledger::Cash) {
            *has.entry(&posting.currency).or_default() += posting.amount;
            *cash.entry(&posting.currency).or_default() += posting.amount;
        }
        let cash = cash.into_iter().map(|(of, amount)| (of, amount, has[of]));
        (entry, cash.collect())
    });
    moved.collect()
}

/// What an entry was for: `Bought 25 AAPL at 343.76`.
pub fn entry_text(entry: &Entry, products: &HashMap<i64, Product>) -> String {
    let product = entry.product.and_then(|id| products.get(&id));
    let title = product.map_or(String::new(), Product::title);
    let moved = |ledger| {
        (entry.postings.iter())
            .filter(move |one| one.ledger == ledger)
            .map(|one| (one.currency.as_str(), one.amount))
    };
    let qty: Qty = (entry.postings.iter()).fold(Qty::ZERO, |sum, one| sum + one.qty);
    let decimals = product.map_or(2, |one| one.decimals);
    let price = price_text(entry.price.unwrap_or_default(), decimals);
    let cash = moved(Ledger::Cash).map(|(_, amount)| amount).next();
    let owed = cash.is_some_and(|amount| amount < Money::ZERO);
    match entry.what {
        What::Deposit => "Paid in".to_owned(),
        What::Withdrawal => "Taken out".to_owned(),
        What::Conversion => {
            let currency = |up: bool| {
                (moved(Ledger::Cash).find(|(_, amount)| (*amount > Money::ZERO) == up))
                    .map_or("", |(currency, _)| currency)
            };
            format!("Converted {} to {}", currency(false), currency(true))
        }
        What::Fill => {
            let verb = if qty > Qty::ZERO { "Bought" } else { "Sold" };
            format!("{verb} {} {title} at {price}", qty_text(qty))
        }
        What::Roll => {
            let sign = if qty > Qty::ZERO { "+" } else { "-" };
            format!("Rolled: {sign}{} {title} at {price}", qty_text(qty))
        }
        What::Settlement => format!("Settled {title} at {price}"),
        What::Expiry if entry.price == Some(Price::ZERO) => format!("{title} ended"),
        What::Expiry => format!("{title} ended, worth {price}"),
        What::Exercise => {
            let verb = if qty > Qty::ZERO { "Bought" } else { "Sold" };
            format!("{verb} {} {title} at {price}, by an option", qty_text(qty))
        }
        What::Dividend if owed => format!("Dividend owed on {title}, sold short"),
        What::Dividend => format!("Dividend of {title}"),
        What::Split => {
            let (more, qty) = (qty > Qty::ZERO, qty_text(qty));
            format!(
                "Split of {title}: {qty} {}",
                if more { "more" } else { "fewer" }
            )
        }
        What::Interest => {
            let on = match product {
                Some(_) => title,
                None => (entry.postings.first()).map_or(String::new(), |one| one.currency.clone()),
            };
            match owed {
                true => format!("Interest owed on {on}"),
                false => format!("Interest on {on}"),
            }
        }
        What::Funding if owed => format!("Funding paid on {title}"),
        What::Funding => format!("Funding from {title}"),
        What::WriteOff => "Written off by the broker".to_owned(),
    }
}

/// What a fill did: [`entry_text`], what it was worth, and what it made if it closed anything.
pub fn fill_text(entry: &Entry, products: &HashMap<i64, Product>) -> String {
    let mut text = entry_text(entry, products);
    let Some(product) = entry.product.and_then(|id| products.get(&id)) else {
        return text;
    };
    let qty: Qty = (entry.postings.iter()).fold(Qty::ZERO, |sum, one| sum + one.qty);
    let worth = product.value(qty, entry.price.unwrap_or_default()).abs();
    text += &format!(", {}", amount_text(worth, product.pays_in()));
    if let Some((made, currency)) = gain(entry) {
        let verb = if made < Money::ZERO { "lost" } else { "made" };
        text += &format!(": {verb} {}", amount_text(made.abs(), currency));
    }
    text
}

/// What the positions that an entry closed made, below zero for a loss, and in which currency.
pub fn gain(entry: &Entry) -> Option<(Money, &str)> {
    let mut postings = entry.postings.iter();
    let gain = postings.find(|one| one.ledger == Ledger::Gain)?;
    Some((-gain.amount, &gain.currency))
}

/// A line's result in percent of what it cost.
pub fn percent(line: &quantika_broker::Line) -> f64 {
    let cost = (line.value - line.result).to_f64().abs();
    match cost > 0.0 {
        true => line.result.to_f64() / cost * 100.0,
        false => 0.0,
    }
}

/// How long before a future expires its holder is told.
const SOON: Ts = 5 * DAY;

/// What there is to know of the `qty` that `account` has of `product`, if that's a future
/// that expires within days or an option that does today.
pub fn expires_soon(account: &Account, product: &Product, qty: Qty) -> Option<String> {
    let (title, last) = (product.title(), product.last_day()?);
    let left = last - account.night;
    match product.kind {
        Kind::Future if left <= SOON => {
            let at = fmt_date(last);
            Some(format!(
                "{title} expires on {at}: it's settled at its last price then"
            ))
        }
        Kind::Option if left <= 0 => {
            let ends = at_expiry(account, product, qty);
            Some(format!("{title} ends today: {ends}"))
        }
        _ => None,
    }
}

/// What becomes of `qty` of the option `product`, below zero for those sold, once it expires.
pub fn at_expiry(account: &Account, product: &Product, qty: Qty) -> String {
    let on = product.underlying.as_deref().unwrap_or_default();
    if product.on_coin() {
        return "it's paid what it's worth at its venue's price at 08:00 UTC".to_owned();
    }
    match product.terms() {
        Some(terms) if !on.starts_with('^') && account.kind != AccountKind::Cash => {
            let way = if terms.call { "over" } else { "under" };
            let verb = match terms.call == (qty >= Qty::ZERO) {
                true => "buys",
                false => "sells",
            };
            let shares = Qty(qty.0.abs() * i128::from(product.size) / 1_000_000);
            let (strike, shares) = (terms.strike, qty_text(shares));
            format!("if {on} closes {way} {strike}, it {verb} {shares} at that")
        }
        _ => format!("it's paid what it's worth as {on} closes"),
    }
}

/// Where the margin of `dealer`'s account runs out, or it's worth no more than `least`, if only
/// what `product` follows moves, as it's shown: an option's is a price of what it's on.
pub fn close_out(
    dealer: &Dealer,
    world: &World,
    product: &Product,
    least: Option<Money>,
) -> Option<String> {
    let (market, price) = dealer.closes_at(world, product.id, least)?;
    let decimals = match market == product.symbol {
        true => product.decimals,
        false => quantika_data::decimals(price.to_f64()),
    };
    Some(yahoo::format_price(price.to_f64(), decimals))
}

fn positions_text(
    dealer: &Dealer,
    world: &World,
    stands: &Standing,
    least: Option<Money>,
) -> String {
    let currency = &dealer.account.currency;
    let mut rows = vec![[
        "position".to_owned(),
        "how many".into(),
        "entry".into(),
        "now".into(),
        format!("value, {currency}"),
        "result".into(),
        String::new(),
        "close-out".into(),
    ]];
    for line in &stands.lines {
        let Some(product) = world.products.get(&line.product) else {
            continue;
        };
        let price = |price: Price| price_text(price, product.decimals);
        let bare =
            |amount: Money| yahoo::format_price(amount.to_f64(), quantika_broker::places(currency));
        let entry = product.average(dealer.book.position(line.product));
        // An average has more digits than anything trades with.
        let entry = yahoo::format_price(entry.to_f64(), product.decimals);
        let short = if line.qty < Qty::ZERO { "-" } else { "" };
        rows.push([
            product.title(),
            format!("{short}{}", qty_text(line.qty)),
            entry,
            price(line.price),
            bare(line.value),
            bare(line.result),
            part(Some(percent(line))),
            close_out(dealer, world, product, least).unwrap_or("–".into()),
        ]);
    }
    table(&rows)
}

/// `rows` in columns, the first to the left and the others to the right.
fn table<const N: usize>(rows: &[[String; N]]) -> String {
    let width = |at: usize| rows.iter().map(|row| row[at].chars().count()).max();
    let lines = rows.iter().map(|row| {
        let cells = row.iter().enumerate().map(|(at, cell)| {
            let width = width(at).unwrap_or(0);
            match at {
                0 => format!("{cell:<width$}"),
                _ => format!("{cell:>width$}"),
            }
        });
        cells.collect::<Vec<_>>().join("  ").trim_end().to_owned()
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// The order that is the stop loss of what `dealer`'s account holds of `product`, or else its
/// take profit.
pub fn exit(dealer: &Dealer, product: i64, stop: bool) -> Option<&Order> {
    dealer.orders.iter().find(|order| {
        let exit = order.product == product && order.qty.is_none() && order.waits();
        exit && order.is_stop() == stop
    })
}

fn positions_json(
    dealer: &Dealer,
    world: &World,
    stands: &Standing,
    least: Option<Money>,
) -> Vec<Value> {
    let exit = |product, stop| {
        let order = exit(dealer, product, stop);
        order.and_then(Order::near).map(Price::to_f64)
    };
    (stands.lines.iter())
        .filter_map(|line| {
            let product = world.products.get(&line.product)?;
            let entry = product.average(dealer.book.position(line.product));
            Some(json!({
                "symbol": product.symbol, "kind": product.kind.name(), "name": product.name,
                "quoted_in": product.currency, "qty": line.qty.to_f64(),
                "entry": entry.to_f64(), "price": line.price.to_f64(),
                "value": line.value.to_f64(), "result": line.result.to_f64(),
                "result_percent": percent(line), "margin": line.margin.to_f64(),
                "stop_loss": exit(line.product, true), "take_profit": exit(line.product, false),
                "expires": product.expires.map(fmt_date), "underlying": product.underlying,
                "close_out": dealer.closes_at(world, line.product, least).map(|(market, price)| {
                    json!({"symbol": market, "price": price.to_f64()})
                }),
            }))
        })
        .collect()
}

/// How each of `records` did, against the S&P 500 where its prices come, or why they didn't.
fn compared(records: Vec<Record>) -> (Vec<(Record, Performance)>, Option<String>) {
    let currencies: Vec<&str> = (records.iter())
        .map(|one| one.account.currency.as_str())
        .collect();
    let first = records.iter().map(|one| one.account.opened).min();
    let (bars, missing) = match first.map(|first| index_bars(&currencies, first)) {
        Some(Ok(bars)) => (bars, None),
        Some(Err(why)) => (Default::default(), Some(why)),
        None => Default::default(),
    };
    let did = records.into_iter().map(|record| {
        let level = level(
            |symbol| bars.get(symbol).map(Vec::as_slice),
            &record.account,
        );
        let did = performance(&record.days, level);
        (record, did)
    });
    (did.collect(), missing)
}

/// A return, `+1.37%`.
pub fn part(percent: Option<f64>) -> String {
    let Some(percent) = percent else {
        return "–".to_owned();
    };
    let text = format!("{percent:+.2}%");
    if text == "-0.00%" {
        "+0.00%".to_owned()
    } else {
        text
    }
}

/// How a challenge that began with `began` goes: `7.20% to go, 3.10% left to lose today and 8.40%
/// in all`.
pub fn challenge_text(goes: &Challenge, began: Money) -> String {
    let part = |amount: Money| amount.to_f64() / began.to_f64() * 100.0;
    let to_go = match goes.to_go > Money::ZERO {
        true => format!("{:.2}% to go", part(goes.to_go)),
        false => "made: it's won once all is closed".to_owned(),
    };
    format!(
        "{to_go}, {:.2}% left to lose today and {:.2}% in all",
        part(goes.today.min(goes.in_all)),
        part(goes.in_all)
    )
}

pub fn days_text(days: i64) -> String {
    format!("{days} day{}", if days == 1 { "" } else { "s" })
}

/// How a return compares with the S&P 500's, `points` over it.
pub fn ahead_text(points: f64) -> String {
    let way = if points < 0.0 { "behind" } else { "ahead of" };
    format!("{:.2} points {way} it", points.abs())
}

fn record_json(record: &Record, did: &Performance) -> Value {
    let mut row = account_json(&record.account);
    let months = did.months.iter().map(|month| {
        json!({"month": fmt_date(month.start)[..7], "made": month.made.to_f64(),
            "return": month.grew, "sp500": month.index})
    });
    row["return"] = json!(did.made());
    row["sp500"] = json!(did.index_made());
    row["fall"] = json!(did.fall.map(|fall| {
        json!({"percent": fall.part, "from": fmt_date(fall.from), "to": fmt_date(fall.to)})
    }));
    (row["closed"], row["won"]) = (json!(record.closed.0), json!(record.closed.1));
    row["months"] = months.collect();
    row
}

fn account_json(account: &Account) -> Value {
    json!({"account": account.name, "number": account.number, "currency": account.currency,
        "kind": account.kind.name(), "opened": fmt_rfc3339(account.opened),
        "ended": account.ended.map(fmt_rfc3339), "agents": account.agents,
        "verdict": account.verdict.map(Verdict::name), "clock": account.clock.map(fmt_rfc3339)})
}

fn order_json(order: &Order, fill: Option<&Entry>, account: &Account, world: &World) -> Value {
    let product = world.products.get(&order.product);
    let price = |price: Option<Price>| price.map(Price::to_f64);
    let made = fill.and_then(gain).map(|(made, _)| made.to_f64());
    json!({"id": order.id, "account": account.name,
        "symbol": product.map(|one| &one.symbol), "kind": product.map(|one| one.kind.name()),
        "side": order.side.name(), "qty": order.qty.map(Qty::to_f64),
        "limit": price(order.limit), "stop": price(order.stop), "trail": price(order.trail),
        "stop_loss": price(order.stop_loss), "take_profit": price(order.take_profit),
        "until": order.until.map(fmt_rfc3339), "closes": order.reduce, "who": order.who,
        "placed": fmt_rfc3339(order.placed), "status": order.status.name(),
        "reason": order.reason, "price": price(order.price), "made": made,
        "done": order.done.map(fmt_rfc3339)})
}

/// The currency of the country this computer is set to, if accounts can be in it, or dollars.
pub fn home_currency() -> &'static str {
    let set = (["LC_ALL", "LC_MONETARY", "LANG"].iter())
        .filter_map(|name| env::var(name).ok())
        .find(|set| !set.is_empty());
    currency_of(&set.unwrap_or_default())
}

/// The currency of the country in a `locale`, `es_ES.UTF-8`.
fn currency_of(locale: &str) -> &'static str {
    let name = locale.split(['.', '@']).next().unwrap_or_default();
    let country = name.split_once('_').map_or("", |(_, country)| country);
    let pair = geo::currency(country).unwrap_or_default();
    let mut others = CURRENCIES.iter().filter(|one| **one != "USD");
    others.find(|one| pair.contains(**one)).unwrap_or(&"USD")
}

#[cfg(test)]
mod tests {
    use quantika_broker::Mark;
    use quantika_core::AssetClass;
    use quantika_core::time::{MINUTE, parse_rfc3339};

    use super::*;

    fn p(price: f64) -> Price {
        Price::from_f64(price)
    }

    fn at(time: &str) -> Ts {
        parse_rfc3339(time).unwrap()
    }

    fn product(symbol: &str, class: AssetClass, currency: &str) -> Product {
        let ways = quantika_broker::offered(symbol, class, (currency, 2), symbol);
        ways.unwrap().remove(0)
    }

    fn marks() -> Marks {
        let mut marks = Marks::default();
        for (symbol, price) in [("EUR=X", 0.8), ("GBP=X", 0.75)] {
            let mut mark = Mark::default();
            mark.look.price = p(price);
            marks.0.insert(symbol.to_owned(), mark);
        }
        marks
    }

    #[test]
    fn how_many_is_a_number_an_amount_or_a_part_of_the_account() {
        let size = |given: &str| Size::parse(given).unwrap();
        assert_eq!(size("25"), Size::Units(25.0));
        assert_eq!(size("5000 eur"), Size::Worth(5000.0, "EUR".into()));
        assert_eq!(size(" risk  1% "), Size::Risk(1.0));
        for not in ["", "0", "-5", "1,000", "ten", "5 6", "risk", "nan", "1 2 3"] {
            assert!(Size::parse(not).is_err(), "{not}");
        }

        let (apple, marks) = (product("AAPL", AssetClass::Equity, "USD"), marks());
        let count = |given: &str, price: f64, stop: Option<f64>| {
            let equity = (Money::from_f64(100_000.0), "EUR");
            let qty = size(given).count(&apple, p(price), stop.map(p), equity, &marks);
            qty.map(|qty| qty.map(Qty::to_f64))
        };
        assert_eq!(count("0.5", 343.76, None), Ok(Some(0.5)));
        assert_eq!(count("all", 343.76, None), Ok(None));
        // 5,000 EUR are 6,250 dollars, and a tenth of the account 12,500.
        assert_eq!(count("5000 EUR", 343.76, None), Ok(Some(18.0)));
        assert_eq!(count("10%", 343.76, None), Ok(Some(36.0)));
        assert_eq!(count("100 USD", 343.76, None), Ok(Some(0.2909)));
        // 1,250 dollars at 11.90 lost on each.
        assert_eq!(count("risk 1%", 340.0, Some(328.1)), Ok(Some(105.0)));
        assert!(count("risk 1%", 340.0, None).is_err());
        assert!(count("0.01 USD", 343.76, None).is_err());

        // In pence, 100 to a pound.
        let shell = product("SHEL.L", AssetClass::Equity, "GBp");
        let equity = (Money::from_f64(100_000.0), "EUR");
        // One is worth 50 times the index, and there's no part of one.
        let future = Product {
            size: 50_000_000,
            kind: Kind::Future,
            ..apple.clone()
        };
        let count =
            |given: &str| size(given).count(&future, p(7494.25), Some(p(7484.25)), equity, &marks);
        assert_eq!(count("risk 1%"), Ok(Some(Qty::from_f64(2.0))));
        assert!(count("10%").is_err());
        let qty = size("1000 GBP").count(&shell, p(2741.5), None, equity, &marks);
        assert_eq!(qty, Ok(Some(Qty::from_f64(36.0))));
    }

    #[test]
    fn a_price_is_itself_so_far_from_another_or_times_what_is_risked() {
        assert!(Level::parse("").is_err());
        assert!(Level::parse("0%").is_err());
        assert!(Level::parse("R").is_err());
        let level = |given: &str| Some(Level::parse(given).unwrap());
        let made = |side, terms: Terms| {
            let order = terms.order(Order::new(side, None, "you"), p(343.76), 2);
            order.unwrap()
        };
        let buy = Terms {
            limit: level("340"),
            stop_loss: level("-3.5%"),
            take_profit: level("2R"),
            ..Terms::default()
        };
        let order = made(Side::Buy, buy);
        let prices = (order.limit, order.stop_loss, order.take_profit);
        assert_eq!(prices, (Some(p(340.0)), Some(p(328.1)), Some(p(363.8))));
        // The other way round for a sale, from the price now with none of its own.
        let short = Terms { limit: None, ..buy };
        let order = made(Side::Sell, short);
        let prices = (order.stop_loss, order.take_profit);
        assert_eq!(prices, (Some(p(355.79)), Some(p(319.7))));
        let trail = Terms {
            trail: level("5%"),
            ..Terms::default()
        };
        assert_eq!(made(Side::Sell, trail).trail, Some(p(17.19)));
        let no_stop = Terms {
            take_profit: level("2R"),
            ..Terms::default()
        };
        let order = no_stop.order(Order::new(Side::Buy, None, "you"), p(1.0), 2);
        assert!(order.unwrap_err().contains("--sl"));
    }

    #[test]
    fn today_ends_where_the_market_is_after_a_session_that_is_still_to_come() {
        let (new_york, tokyo) = (-5 * HOUR, 9 * HOUR);
        let until = |given: &str, zone, open, last: &str, now: &str| {
            let look = Look {
                open,
                at: at(last),
                ..Look::default()
            };
            let until = days_end(given, zone, &look, at(now)).unwrap();
            until.map(fmt_ts).unwrap_or_default()
        };
        // 2026-12-21 was a Monday.
        let (monday, friday) = ("2026-12-21T16:00:00Z", "2026-12-18T21:00:00Z");
        let open = until("today", new_york, true, monday, monday);
        assert_eq!(open, "2026-12-22 05:00");
        let before = until("today", new_york, false, friday, "2026-12-21T10:00:00Z");
        assert_eq!(before, "2026-12-22 05:00");
        let after = "2026-12-21T21:00:00Z";
        let after = until("today", new_york, false, after, "2026-12-21T23:00:00Z");
        assert_eq!(after, "2026-12-23 05:00");
        let saturday = until("today", new_york, false, friday, "2026-12-19T12:00:00Z");
        assert_eq!(saturday, "2026-12-22 05:00");
        let friday_night = until("today", new_york, false, friday, "2026-12-18T22:00:00Z");
        assert_eq!(friday_night, "2026-12-22 05:00");
        // Christmas, a Friday, as it gets dark.
        let eve = "2026-12-24T18:00:00Z";
        let holiday = until("today", new_york, false, eve, "2026-12-26T00:30:00Z");
        assert_eq!(holiday, "2026-12-29 05:00");
        let coin = "2026-12-19T12:00:00Z";
        assert_eq!(until("today", 0, true, coin, coin), "2026-12-20 00:00");
        let day = until("2026-12-24", tokyo, true, monday, monday);
        assert_eq!(day, "2026-12-24 15:00");
        assert_eq!(until("cancelled", 0, true, monday, monday), "");
        assert!(days_end("soon", 0, &Look::default(), 0).is_err());
    }

    #[test]
    fn an_order_says_what_it_asks_for_and_what_it_waits_for() {
        let apple = product("AAPL", AssetClass::Equity, "USD");
        let said = |side, change: &dyn Fn(&mut Order)| {
            let mut order = Order::new(side, Some(Qty::from_f64(1250.0)), "you");
            change(&mut order);
            order_text(&order, &apple)
        };
        let limit = said(Side::Buy, &|order| {
            (order.limit, order.stop_loss) = (Some(p(340.0)), Some(p(328.105)));
        });
        assert_eq!(limit, "buy 1,250 AAPL at 340.00 or less, stop loss 328.105");
        let stop = said(Side::Sell, &|order| {
            (order.qty, order.stop) = (None, Some(p(330.0)));
        });
        assert_eq!(stop, "sell all AAPL once it's at 330.00");
        let both = said(Side::Buy, &|order| {
            (order.stop, order.limit) = (Some(p(350.0)), Some(p(352.0)));
        });
        assert!(both.ends_with("once it's at 350.00, at 352.00 or less"));

        let ts = now();
        let clock = |ts: Ts| fmt_ts(ts)[11..].to_owned();
        let mut look = Look {
            price: p(343.76),
            at: ts - 15 * MINUTE,
            delay: 15 * MINUTE,
            open: true,
            day: None,
        };
        let mut world = World::default();
        let waits = |world: &mut World, look: Look, order: &Order| {
            let mark = Mark {
                look,
                ..Mark::default()
            };
            world.marks.0.insert("AAPL".to_owned(), mark);
            waits_for(order, &apple, world)
        };
        let mut order = Order::new(Side::Buy, None, "you");
        order.placed = ts;
        let (sent, known) = (clock(ts), clock(ts + 15 * MINUTE));
        assert_eq!(
            waits(&mut world, look, &order),
            format!("Fills at the price of {sent}, known at about {known} UTC")
        );
        let limit = Order {
            limit: Some(p(340.0)),
            ..order.clone()
        };
        assert_eq!(waits(&mut world, look, &limit), "1.09% away");
        // Shut, it says when it opens, if that's known and still to come.
        look.open = false;
        let shut = "Fills when its market opens";
        assert_eq!(waits(&mut world, look, &order), shut);
        assert_eq!(
            waits(&mut world, look, &limit),
            "1.09% away, and its market is shut"
        );
        let opens = ts + 21 * HOUR + 50 * MINUTE + MINUTE / 2;
        world.opens.insert("AAPL".to_owned(), opens);
        let at = format!("{} {} UTC", weekday(opens), clock(opens));
        assert_eq!(
            waits(&mut world, look, &order),
            format!("Fills {at}, in 21 h 50 min")
        );
        assert_eq!(
            waits(&mut world, look, &limit),
            format!("1.09% away, shut until {at}")
        );
        world.opens.insert("AAPL".to_owned(), ts);
        assert_eq!(
            waits(&mut world, look, &order),
            "Fills at its first price since it opened"
        );
        // The past goes on when it's played, whatever the hour.
        world.clock = Some(ts);
        assert_eq!(
            waits(&mut world, look, &order),
            "Fills at the next bar's open"
        );
    }

    #[test]
    fn an_option_is_named_in_three_words_or_one_and_says_how_it_ends() {
        let wanted = |words: &str| {
            let words: Vec<String> = words.split(' ').map(str::to_owned).collect();
            Wanted::parse(Side::Buy, &words, false).map(|one| (one.symbol, one.size))
        };
        let two = Size::Units(2.0);
        let named = wanted("AAPL 345C 2027-02-19 2").unwrap();
        assert_eq!(named, ("AAPL 345C 2027-02-19".into(), two.clone()));
        let symbol = "AAPL270219C00345000";
        assert_eq!(
            wanted(&format!("{symbol} 2")).unwrap(),
            (symbol.into(), two)
        );
        assert!(wanted("AAPL 345C 2027-02-19").is_err(), "how many?");

        let option = |symbol: &str, on: &str| quantika_broker::option(symbol, on, "USD").unwrap();
        let (call, put) = (
            option(symbol, "AAPL"),
            option("AAPL270219P00345000", "AAPL"),
        );
        let index = option("SPXW270219C07430000", "^SPX");
        let mut account = Account {
            id: 1,
            number: String::new(),
            name: "Main".into(),
            currency: "EUR".into(),
            kind: AccountKind::Margin,
            opened: 0,
            ended: None,
            verdict: None,
            clock: None,
            agents: false,
            night: at("2027-02-18T00:00:00Z"),
        };
        for (product, qty, ends) in [
            (&call, 2.0, "if AAPL closes over 345, it buys 200 at that"),
            (&call, -1.0, "if AAPL closes over 345, it sells 100 at that"),
            (&put, 1.0, "if AAPL closes under 345, it sells 100 at that"),
            (&put, -1.0, "if AAPL closes under 345, it buys 100 at that"),
            (&index, 1.0, "it's paid what it's worth as ^SPX closes"),
        ] {
            assert_eq!(at_expiry(&account, product, Qty::from_f64(qty)), ends);
        }
        let one = Qty::from_f64(1.0);
        assert_eq!(expires_soon(&account, &call, one), None);
        account.night += DAY;
        let soon = expires_soon(&account, &call, one).unwrap();
        assert!(
            soon.starts_with("AAPL 345C 2027-02-19 ends today: if AAPL"),
            "{soon}"
        );
        account.kind = AccountKind::Cash;
        assert!(at_expiry(&account, &call, one).starts_with("it's paid"));
    }

    #[test]
    fn todays_change_leaves_out_what_was_paid_in() {
        let money = Money::from_f64;
        let day = |equity: f64, paid_in: f64| Day {
            equity: money(equity),
            low: money(equity),
            paid_in: money(paid_in),
        };
        let days = [(0, day(101_000.0, 100_000.0)), (3 * DAY, day(1.0, 1.0))];
        let stands = Standing {
            equity: money(152_020.0),
            paid_in: money(150_000.0),
            ..Standing::default()
        };
        let (made, part) = today(&days, &stands, 3 * DAY + HOUR);
        assert_eq!(made, money(1_020.0));
        assert!((part - 1_020.0 / 1_510.0).abs() < 1e-9, "{part}");
        // Opened today, all it made is today's.
        assert_eq!(today(&days, &stands, HOUR).0, money(2_020.0));
    }

    #[test]
    fn an_account_opens_in_the_currency_of_its_country() {
        let of = [
            "es_ES.UTF-8",
            "bg_BG",
            "en_GB.UTF-8",
            "de_CH@x",
            "ja_JP.UTF-8",
        ];
        assert_eq!(of.map(currency_of), ["EUR", "EUR", "GBP", "CHF", "JPY"]);
        let dollars = ["en_US.UTF-8", "C.UTF-8", "", "en_SG", "ar_SA"];
        assert_eq!(dollars.map(currency_of), ["USD"; 5]);
    }
}
