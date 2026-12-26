//! Accounts that trade every market with virtual money. An account is a journal: entries that
//! are never edited, each adding up to zero in every currency it touches. Its balances and its
//! positions are what they add up to ([`Book`]); what it's worth, its margin and how near it is to
//! being closed out come from those and the prices now ([`Standing`]).
//!
//! A [`Broker`] holds the accounts together. Orders wait in them for what the markets do, which
//! is told in one of two ways: a look at the prices now, or all that happened since the last one,
//! from history. Both do the same to an account.
//!
//! It's a perfect world: no commission, no slippage and no spread. The rest is as a broker's:
//! a balance in each currency, borrowed below zero, margin by what's held, interest every night
//! at each central bank's rate, dividends, splits, and a close-out when margin runs out.

use std::error::Error;

use quantika_core::Money;

/// An enum whose variants the database and the commands know by name.
macro_rules! named {
    ($(#[$meta:meta])* $name:ident { $($(#[$doc:meta])* $variant:ident = $text:literal,)+ }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $($(#[$doc])* $variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            pub fn name(self) -> &'static str {
                match self { $($name::$variant => $text),+ }
            }

            pub fn parse(name: &str) -> Option<$name> {
                $name::ALL.iter().copied().find(|one| one.name() == name)
            }
        }

        impl rusqlite::ToSql for $name {
            fn to_sql(&self, to: rusqlite::types::Assign) -> rusqlite::Result<()> {
                self.name().to_sql(to)
            }
        }

        impl rusqlite::types::FromSql for $name {
            fn column_result(
                value: rusqlite::types::ValueRef<'_>,
            ) -> rusqlite::types::FromSqlResult<$name> {
                $name::parse(value.as_str()?).ok_or(rusqlite::types::FromSqlError::InvalidType)
            }
        }
    };
}

mod book;
mod broker;
mod dealer;
mod futures;
mod margin;
mod orders;
mod prices;
mod product;
mod store;

pub use book::{Book, Entry, Ledger, Position, Posting, What};
pub use book::{amount_text, places, price_text, qty_text, rounded};
pub use broker::Broker;
pub use dealer::{Challenge, Dealer, Event, World};
pub use margin::{CLOSE_OUT, Line, Standing, Worst, night, standing};
pub use orders::{Order, Status};
pub use prices::{Look, Mark, Marks, is_dollar_coin, rate_symbol};
pub use product::{Kind, Product, coin_option, offered, option, outcome, perpetual};
pub use store::{Account, AccountKind, Day, Store, Verdict};

pub type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

/// The currencies an account can be in: those whose central bank sets a rate, as Singapore's
/// doesn't, the most traded first. Their first two letters are the country's.
pub const CURRENCIES: [&str; 27] = [
    "USD", "EUR", "GBP", "JPY", "CHF", "CAD", "AUD", "NZD", "CNY", "HKD", "SEK", "NOK", "DKK",
    "PLN", "CZK", "HUF", "RON", "TRY", "ILS", "ZAR", "MXN", "BRL", "CLP", "INR", "KRW", "THB",
    "IDR",
];

/// Why no account can be called `name`, or opened in `currency` with `cash`, if none can.
pub fn can_open(name: &str, currency: &str, cash: Money) -> Result<()> {
    if name.trim().is_empty() {
        return Err("an account needs a name".into());
    }
    if !CURRENCIES.contains(&currency) {
        return Err(format!("no accounts in {currency}: {}", CURRENCIES.join(", ")).into());
    }
    if cash <= Money::ZERO || cash >= Money::from_f64(dealer::MOST) {
        return Err("an account opens with some money in it".into());
    }
    Ok(())
}

/// What an account in `currency` opens with unless it's told: a round figure of it, worth from
/// 25,000 to 300,000 dollars.
pub fn opening_cash(currency: &str) -> Money {
    Money::from_f64(match currency {
        "IDR" => 1e9,
        "KRW" | "CLP" => 1e8,
        "JPY" | "HUF" | "INR" | "TRY" | "THB" => 1e7,
        "CNY" | "HKD" | "SEK" | "NOK" | "DKK" | "CZK" | "ZAR" | "MXN" => 1e6,
        _ => 1e5,
    })
}

#[cfg(test)]
mod tests;
