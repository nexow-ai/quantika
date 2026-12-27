//! The app's side of the accounts of virtual money: it keeps them up with their markets, shows how
//! they are, and has them do what the user's keys ask and the commands that come from its
//! terminals.

use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::thread;
use std::time::Instant;

use quantika_broker::{Broker, Status, amount_text};
use quantika_core::time::fmt_date;
use quantika_data::oanda::Env;
use quantika_data::yahoo::format_price;
use quantika_run::{account, past, prices};
use ratatui::style::{Color, Style};
use ratatui::text::Span;
use serde_json::{Value, json};

use super::{App, Event};
use crate::accounts::{self, Changed, Held, Seen};
use crate::alerts;
use crate::control;
use crate::form::Form;
use crate::modal::Modal;
use crate::panes::{Account, Cmd, Pane, Words, ask_cash};
use crate::theme;

/// How much of what happened to the accounts a notice says.
const TOLD: usize = 3;
/// The Accounts popover's rows, after the accounts.
const OPEN: &str = "Open an account…";
const SHOW: &str = "Show it: positions, orders and statement";
const CASH: &str = "Pay into it, or take out…";
const AGENTS: &str = "Commands and agents may trade it";
const RESET: &str = "Start it again…";
const END: &str = "End it…";
const OANDA: [(Env, &str); 2] = [
    (Env::Practice, "OANDA's practice account"),
    (Env::Live, "OANDA's live account"),
];

/// Asks the user in the app for a yes to `what`: `Ok(false)` is that another prompt is open.
/// `pid` is the command that waits for it, if one does.
fn asked(tx: &SyncSender<Event>, pid: Option<u32>, what: &str) -> Result<bool, String> {
    let (told, yes) = mpsc::channel();
    let question = json!({"verb": "confirm", "question": format!("Type yes to {what}")});
    let quit = || "Quantika has quit".to_owned();
    tx.send(Event::Control(question, told))
        .map_err(|_| quit())?;
    let said = yes.recv().map_err(|_| quit())?;
    match said["error"].as_str() {
        Some(control::BUSY) => Ok(false),
        Some(why) => Err(why.to_owned()),
        // Whoever gave up waiting for the yes may have asked again.
        None if pid.is_some_and(|pid| !Path::new(&format!("/proc/{pid}")).exists()) => {
            Err("the command was stopped".to_owned())
        }
        None => Ok(true),
    }
}

impl App {
    /// Keeps the accounts up with their markets for as long as the app is open.
    pub fn watch_accounts(&mut self) {
        let ((tell, changed), (tell_then, changed_then)) = (mpsc::channel(), mpsc::channel());
        self.shared.accounts.changed = Changed(vec![tell, tell_then]);
        let (dir, tx) = (self.shared.accounts.dir.clone(), self.shared.tx.clone());
        let (past, tx_then) = (past::folder(&dir), tx.clone());
        thread::spawn(move || {
            let (mut had, mut broker) = (accounts::Read::default(), None);
            loop {
                if broker.is_none() && past.join("accounts.db").exists() {
                    broker = Broker::open(&past).ok();
                }
                if let Some(broker) = &mut broker
                    && broker.read().is_ok()
                {
                    let seen = accounts::look(broker, &[], &mut had);
                    if tx_then.send(Event::PastAccounts(Box::new(seen))).is_err() {
                        return;
                    }
                }
                match changed_then.recv_timeout(prices::PACE) {
                    Err(RecvTimeoutError::Disconnected) => return,
                    // One look does for all that came meanwhile.
                    _ => changed_then.try_iter().for_each(drop),
                }
            }
        });
        thread::spawn(move || {
            let mut had = accounts::Read::default();
            prices::tend(&dir, &changed, |broker, missing| {
                let seen = accounts::look(broker, missing, &mut had);
                tx.send(Event::Accounts(Box::new(seen))).is_ok()
            });
        });
    }

    /// Takes how the accounts are, those of now or those in the `past`, and tells what's new.
    pub(super) fn on_accounts(&mut self, seen: Seen, past: bool) {
        self.needs_draw = true;
        let accounts = &mut self.shared.accounts;
        let kept = match past {
            true => &mut accounts.then,
            false => &mut accounts.seen,
        };
        let had = kept.replace(seen);
        let news = match (&had, &kept) {
            (Some(had), Some(seen)) => accounts::news(had, seen),
            _ => Vec::new(),
        };
        if news.is_empty() {
            return;
        }
        let mut text = told(&news);
        if had.is_some_and(|had| had.missing == [prices::CATCHING]) {
            text = format!("While you were away: {text}");
        }
        if !past && self.shared.accounts.heralds() {
            alerts::notify_as("Quantika", &text);
        }
        self.to_terminal.push('\x07');
        self.alarms.push((Instant::now(), text));
    }

    /// Runs the command on the accounts that `request` is, and answers with what it says. It runs
    /// here, on a thread of its own, as the sandbox of a Claude pane can't write them.
    pub(super) fn trade(&self, request: Value, answer: control::Answer) {
        let pid = (request["pid"].as_u64()).and_then(|pid| u32::try_from(pid).ok());
        let Some(pid) = pid.filter(|&pid| control::descends(pid, std::process::id())) else {
            return drop(answer.send(control::failed(control::NOT_MINE)));
        };
        let (dir, tx) = (self.shared.accounts.dir.clone(), self.shared.tx.clone());
        let changed = self.shared.accounts.changed.clone();
        thread::spawn(move || {
            let ask = |what: &str| asked(&tx, Some(pid), what);
            let word = |key: &str| request[key].as_str().unwrap_or_default();
            let args: Vec<String> = (request["args"].as_array().into_iter().flatten())
                .filter_map(|arg| arg.as_str().map(str::to_owned))
                .collect();
            let done = account::run(&dir, word("command"), &args, word("who"), Some(&ask));
            let _ = answer.send(match done {
                Ok(text) => json!({"ok": true, "text": text}),
                Err(why) => control::failed(&why),
            });
            changed.tell();
        });
    }

    /// Runs `all` on the accounts, one after another, and says `done`, or else what the last of
    /// them said. The user's own keys are their yes. Those that came through the socket are an
    /// agent's, which needs the account's as its commands do.
    pub(super) fn send(&mut self, done: String, all: Vec<Words>) {
        if all.is_empty() {
            return;
        }
        let who = match self.kwami_asks {
            Some(_) => "kwami",
            None if self.shared.from_socket => "command",
            None => "you",
        };
        self.traded = None;
        self.message = Some("Sending…".to_owned());
        let (dir, tx) = (self.shared.accounts.dir.clone(), self.shared.tx.clone());
        let changed = self.shared.accounts.changed.clone();
        thread::spawn(move || {
            let ask = |what: &str| asked(&tx, None, what);
            let ask = (who != "you").then_some(&ask as account::Ask);
            let mut said = Ok(String::new());
            for words in &all {
                said = account::run(&dir, &words[0], &words[1..], who, ask);
                if said.is_err() {
                    break;
                }
            }
            changed.tell();
            let _ = tx.send(match said {
                Ok(_) if !done.is_empty() => Event::Traded(Ok(done), false),
                said => Event::Traded(said, true),
            });
        });
    }

    /// Takes what came of what was sent. Of an order, or if it's refused, it `stays`.
    pub(super) fn on_traded(&mut self, said: Result<String, String>, stays: bool) {
        self.message = None;
        match said {
            Ok(said) if !stays => self.message = Some(said),
            said => self.traded = Some(said),
        }
        self.needs_draw = true;
    }

    /// What came of the last order, as it stands by now, in the color of how that is: filled,
    /// still waiting, or refused.
    pub(super) fn outcome(&self) -> Option<(Color, String)> {
        let said = match self.traded.as_ref()? {
            Ok(said) => said,
            Err(why) => return Some((theme::FALL, why.replace('\n', " · "))),
        };
        let current = self.shared.accounts.current();
        let now = |line: &str| {
            // Only those that didn't fill at once go by their number.
            let (id, _) = line.strip_prefix("Order ")?.split_once(':')?;
            let (id, (held, world)) = (id.parse::<i64>().ok()?, current?);
            let order = held.orders.iter().find(|one| one.id == id)?;
            let color = match order.status {
                Status::Working => theme::NOTE,
                Status::Filled => theme::RISE,
                Status::Rejected => theme::FALL,
                Status::Cancelled | Status::Expired => theme::MUTED,
            };
            Some((color, held.line(order, world)))
        };
        let as_sent = |line: &str| {
            let waits = line.starts_with("Order ");
            let color = if waits { theme::NOTE } else { theme::RISE };
            (color, line.to_owned())
        };
        let lines = said
            .lines()
            .map(|line| now(line).unwrap_or_else(|| as_sent(line)));
        let (colors, lines): (Vec<Color>, Vec<String>) = lines.unzip();
        Some((*colors.first()?, told(&lines)))
    }

    /// Goes to the order ticket, for the market selected in the focused pane if there's one.
    pub(super) fn open_ticket(&mut self) {
        if self.home_shown() {
            return self.on_trade_desk(Cmd::Order);
        }
        let market = self.pane().view.market(&self.shared);
        let ticket = self.show(json!({"pane": "ticket", "symbol": market}), true);
        let areas = self.layout.areas(self.main);
        let area = areas.into_iter().find(|(id, _)| Some(*id) == ticket);
        // Alt+Z goes back to the panes it was too small among.
        self.zoom |= area.is_some_and(|(_, area)| area.width < 56 || area.height < 22);
    }

    /// Asks for the account to open, in a form that's all filled in.
    pub(super) fn open_account(&mut self) {
        let held = self.shared.accounts.open();
        let taken = held.map(|one| one.name().to_owned()).collect();
        self.modal = Some(Modal::Form(Box::new(Form::account(taken))));
    }

    /// Opens the account that the form's `words` are, and shows it.
    pub(super) fn opened_account(&mut self, words: Words) {
        let name = words[2].clone();
        let past = words.iter().any(|word| word == "--from");
        self.send(format!("Opened {name}"), vec![words]);
        // One an agent asks for waits for a yes that may not come.
        if !self.shared.from_socket {
            self.pick_account(&name);
        }
        match past {
            true => self.show_past(),
            false => drop(self.show(json!({"pane": "account"}), true)),
        }
    }

    /// Shows the replay of the past that its account trades, on the market selected in the focused
    /// pane if there's none yet.
    fn show_past(&mut self) {
        let market = self.pane().view.market(&self.shared);
        let market = market.unwrap_or_else(|| "SPY".to_owned());
        self.show(
            json!({"pane": "replay", "past": true, "symbol": market}),
            true,
        );
    }

    /// Has the app show the account called `name` from now on.
    fn pick_account(&mut self, name: &str) {
        self.traded = None;
        self.shared.accounts.name = name.to_owned();
        self.save_setting("account", json!(name));
        if let Some(pane) = self.panes.get_mut(&self.focus)
            && let Some(account) = pane.is_mut::<Account>()
        {
            account.env = None;
        }
    }

    /// The Accounts popover's rows.
    pub(super) fn account_rows(&self) -> Vec<String> {
        let accounts = &self.shared.accounts;
        let mut rows: Vec<String> = (accounts.open())
            .map(|one| {
                let worth = amount_text(one.stands.equity, one.currency());
                let clock = one.dealer.account.clock;
                format!(
                    "{}  {:<14} {worth:>20}{}",
                    one.dealer.account.number,
                    one.name(),
                    clock.map_or(String::new(), |clock| format!("  in {}", fmt_date(clock)))
                )
            })
            .collect();
        let oanda = OANDA.iter().filter(|(env, _)| env.has_token());
        rows.extend(oanda.map(|(_, row)| (*row).to_owned()));
        rows.push(OPEN.to_owned());
        if accounts.current().is_some() {
            rows.extend([SHOW, CASH, AGENTS, RESET, END].map(str::to_owned));
        }
        rows
    }

    /// Whether what the Accounts popover's row `item` names is so, if it's that kind of row.
    pub(super) fn is_account_set(&self, item: &str) -> Option<bool> {
        let (held, _) = self.shared.accounts.current()?;
        let account = &held.dealer.account;
        match item {
            AGENTS => Some(account.agents),
            _ if item.starts_with("QK-") => Some(item.starts_with(&account.number)),
            _ => None,
        }
    }

    /// Does what the Accounts popover's row `item` says.
    pub(super) fn account_row(&mut self, item: &str) {
        self.modal = None;
        if item == OPEN {
            return self.open_account();
        }
        if let Some(&(env, _)) = OANDA.iter().find(|(_, row)| *row == item) {
            let pane = self.panes.get_mut(&self.focus);
            return match pane.and_then(Pane::is_mut::<Account>) {
                Some(account) => account.env = Some(env),
                None => self.run(Cmd::Account(env)),
            };
        }
        let picked =
            (self.shared.accounts.open()).find(|one| item.starts_with(&one.dealer.account.number));
        let picked = picked.map(|one| (one.name().to_owned(), one.dealer.account.clock));
        if let Some((name, clock)) = picked {
            self.pick_account(&name);
            if clock.is_some() {
                self.show_past();
            }
            return;
        }
        let Some((held, _)) = self.shared.accounts.current() else {
            return;
        };
        let (name, number) = (held.name(), held.dealer.account.number.clone());
        let words = |words: &[&str]| -> Words {
            let words = [&["account"], words, &[&number]].concat();
            words.into_iter().map(str::to_owned).collect()
        };
        let sure = |question: String, all: Words| {
            Cmd::AskTrade(question, None, Box::new(move |_| Ok(vec![all.clone()])))
        };
        let cmd = match item {
            SHOW => Cmd::Show(json!({"pane": "account"})),
            CASH => ask_cash(held),
            AGENTS if held.dealer.account.agents => Cmd::Trade(
                format!("Only you may trade {name} now"),
                vec![words(&["agents", "off"])],
            ),
            AGENTS => Cmd::Trade(
                format!("Commands and agents may trade {name} from now on"),
                vec![words(&["agents", "on"])],
            ),
            RESET => sure(
                format!(
                    "Start {name} again? This one ends, its statement kept, for another like it"
                ),
                words(&["reset"]),
            ),
            END => sure(
                format!("End {name} for good? Its statement is kept, by its number {number}"),
                words(&["end"]),
            ),
            _ => return,
        };
        self.run(cmd);
    }

    /// The account the app shows, for the footer, on up to `room` columns.
    pub(super) fn account_strip(&self, room: usize) -> Vec<Span<'static>> {
        let muted = Style::new().fg(theme::MUTED);
        let ways = match self.shared.accounts.current() {
            Some((held, _)) => strips(held),
            None if self.shared.accounts.is_reading() => Vec::new(),
            None => vec![vec![Span::styled(" $ Open an account", muted)]],
        };
        let width = |spans: &Vec<Span>| spans.iter().map(Span::width).sum::<usize>();
        let fits = ways.into_iter().find(|spans| width(spans) <= room);
        fits.unwrap_or_default()
    }
}

/// The first of `lines`, and how many more there are.
fn told(lines: &[String]) -> String {
    let mut text = lines[..lines.len().min(TOLD)].join(" · ");
    if lines.len() > TOLD {
        text += &format!(" · and {} more, in Account", lines.len() - TOLD);
    }
    text
}

/// How `held` stands, from the longest way to say it to the shortest.
fn strips(held: &Held) -> Vec<Vec<Span<'static>>> {
    let (stands, currency) = (&held.stands, held.currency());
    let muted = Style::new().fg(theme::MUTED);
    let (_, part) = account::today(&held.days, stands, held.now());
    let (arrow, style) = match part {
        _ if part < 0.0 => ("▼", Style::new().fg(theme::FALL)),
        _ if part > 0.0 => ("▲", Style::new().fg(theme::RISE)),
        _ => ("", muted),
    };
    let whole = format_price(stands.equity.to_f64(), 0);
    let clock = held.dealer.account.clock;
    let name = match clock {
        Some(clock) => format!(" {} in {}", held.name(), fmt_date(clock)),
        None => format!(" {}", held.name()),
    };
    let name = Span::styled(name, muted);
    let worth = Span::raw(format!(" {}", amount_text(stands.equity, currency)));
    let round = Span::raw(format!(" {whole} {currency}"));
    let day = Span::styled(format!(" {arrow}{:.2}%", part.abs()), style);
    let mut margin = Vec::new();
    if let Some(level) = stands.level() {
        let style = match level {
            _ if level < 1.0 => Style::new().fg(theme::FALL),
            _ if level < 1.33 => Style::new().fg(theme::NOTE),
            _ => muted,
        };
        margin.push(Span::styled(
            format!("  margin {:.0}%", 100.0 / level),
            style,
        ));
    }
    let mut long = vec![name, worth.clone(), day.clone()];
    long.extend(margin.clone());
    // Margin that runs out shows for as long as there's room for anything.
    margin.retain(|one| one.style != muted);
    let short = |worth| [vec![worth, day.clone()], margin.clone()].concat();
    vec![long, short(worth), short(round)]
}
