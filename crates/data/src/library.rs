//! The library: the markets Quantika knows from the start, by category and then by region, for
//! finding one without knowing its symbol. They're in `library.tsv`. Any other symbol works too.

use std::collections::HashMap;
use std::sync::LazyLock;

/// What a market is, in the library's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    Indices,
    Stocks,
    Etfs,
    Bonds,
    Forex,
    Commodities,
    Futures,
    /// Options on stocks, funds and indices: each with its underlying's symbol.
    Options,
    Volatility,
    Crypto,
    CryptoFutures,
    /// Coins, and what else there is on their exchanges, with options: each by what they're on.
    CryptoOptions,
    Memes,
    /// Each country's figures: its rate, inflation, jobs, growth and debt.
    Economy,
}

impl Category {
    pub const ALL: [Category; 14] = [
        Category::Indices,
        Category::Stocks,
        Category::Etfs,
        Category::Bonds,
        Category::Forex,
        Category::Commodities,
        Category::Futures,
        Category::Options,
        Category::Volatility,
        Category::Crypto,
        Category::CryptoFutures,
        Category::CryptoOptions,
        Category::Memes,
        Category::Economy,
    ];

    /// What the table and the command line call it.
    pub fn key(self) -> &'static str {
        match self {
            Category::Indices => "indices",
            Category::Stocks => "stocks",
            Category::Etfs => "etfs",
            Category::Bonds => "bonds",
            Category::Forex => "forex",
            Category::Commodities => "commodities",
            Category::Futures => "futures",
            Category::Options => "options",
            Category::Volatility => "volatility",
            Category::Crypto => "crypto",
            Category::CryptoFutures => "crypto-futures",
            Category::CryptoOptions => "crypto-options",
            Category::Memes => "memes",
            Category::Economy => "economy",
        }
    }

    pub fn from_key(key: &str) -> Option<Category> {
        Category::ALL.into_iter().find(|c| c.key() == key)
    }

    /// Its icon and its name. The icons are one cell wide in any font that has them.
    pub fn title(self) -> (&'static str, &'static str) {
        match self {
            Category::Indices => ("∑", "Indices"),
            Category::Stocks => ("⌂", "Stocks"),
            Category::Etfs => ("∴", "ETFs"),
            Category::Bonds => ("%", "Bonds & rates"),
            Category::Forex => ("↔", "Forex"),
            Category::Commodities => ("◆", "Commodities"),
            Category::Futures => ("◎", "Futures"),
            Category::Options => ("Δ", "Options"),
            Category::Volatility => ("≋", "Volatility"),
            Category::Crypto => ("₿", "Crypto"),
            Category::CryptoFutures => ("∞", "Crypto futures"),
            Category::CryptoOptions => ("Θ", "Crypto options"),
            Category::Memes => ("☻", "Meme coins"),
            Category::Economy => ("¤", "Economy"),
        }
    }
}

/// A market of the library.
#[derive(Debug)]
pub struct Market {
    pub category: Category,
    /// Its country, or where a country says nothing its kind or its venue: see [`region`].
    pub region: &'static str,
    /// As the commands take it: Yahoo's, or a venue's with its prefix.
    pub symbol: &'static str,
    pub label: &'static str,
    pub name: &'static str,
    /// A stock's sector: `tech`. Empty for most others.
    pub sector: &'static str,
}

impl Market {
    fn parse(line: &'static str) -> Option<Market> {
        let mut fields = line.split('\t');
        let mut next = || fields.next();
        Some(Market {
            category: Category::from_key(next()?)?,
            region: next()?,
            symbol: next()?,
            label: next()?,
            name: next()?,
            sector: next().unwrap_or(""),
        })
    }

    /// Whether `words`, in lower case, are all in its label, symbol, name or region.
    fn has(&self, words: &[String]) -> bool {
        let text = format!(
            "{} {} {} {}",
            self.label,
            self.symbol,
            self.name,
            region(self.region).1
        )
        .to_lowercase();
        words.iter().all(|word| text.contains(word.as_str()))
    }
}

/// The regions, in the order they're shown: a country's code, which its flag comes from, or a
/// kind or a venue with an icon of its own; then its name.
const REGIONS: [(&str, &str, &str); 95] = [
    ("world", "🌐", "World"),
    ("US", "", "United States"),
    ("GB", "", "United Kingdom"),
    ("EU", "", "Euro area"),
    ("DE", "", "Germany"),
    ("FR", "", "France"),
    ("JP", "", "Japan"),
    ("CN", "", "China"),
    ("HK", "", "Hong Kong"),
    ("IN", "", "India"),
    ("TW", "", "Taiwan"),
    ("KR", "", "South Korea"),
    ("AU", "", "Australia"),
    ("NZ", "", "New Zealand"),
    ("CA", "", "Canada"),
    ("BR", "", "Brazil"),
    ("MX", "", "Mexico"),
    ("CH", "", "Switzerland"),
    ("IT", "", "Italy"),
    ("ES", "", "Spain"),
    ("NL", "", "Netherlands"),
    ("BE", "", "Belgium"),
    ("AT", "", "Austria"),
    ("PT", "", "Portugal"),
    ("IE", "", "Ireland"),
    ("SE", "", "Sweden"),
    ("NO", "", "Norway"),
    ("DK", "", "Denmark"),
    ("FI", "", "Finland"),
    ("IS", "", "Iceland"),
    ("PL", "", "Poland"),
    ("CZ", "", "Czechia"),
    ("HU", "", "Hungary"),
    ("RO", "", "Romania"),
    ("GR", "", "Greece"),
    ("TR", "", "Türkiye"),
    ("EE", "", "Estonia"),
    ("LV", "", "Latvia"),
    ("LT", "", "Lithuania"),
    ("BG", "", "Bulgaria"),
    ("HR", "", "Croatia"),
    ("SI", "", "Slovenia"),
    ("SK", "", "Slovakia"),
    ("RS", "", "Serbia"),
    ("MK", "", "North Macedonia"),
    ("LU", "", "Luxembourg"),
    ("CY", "", "Cyprus"),
    ("MT", "", "Malta"),
    ("UA", "", "Ukraine"),
    ("RU", "", "Russia"),
    ("KZ", "", "Kazakhstan"),
    ("SG", "", "Singapore"),
    ("MY", "", "Malaysia"),
    ("TH", "", "Thailand"),
    ("ID", "", "Indonesia"),
    ("PH", "", "Philippines"),
    ("VN", "", "Vietnam"),
    ("PK", "", "Pakistan"),
    ("BD", "", "Bangladesh"),
    ("LK", "", "Sri Lanka"),
    ("IL", "", "Israel"),
    ("SA", "", "Saudi Arabia"),
    ("AE", "", "UAE"),
    ("QA", "", "Qatar"),
    ("KW", "", "Kuwait"),
    ("BH", "", "Bahrain"),
    ("OM", "", "Oman"),
    ("JO", "", "Jordan"),
    ("ZA", "", "South Africa"),
    ("EG", "", "Egypt"),
    ("NG", "", "Nigeria"),
    ("KE", "", "Kenya"),
    ("MA", "", "Morocco"),
    ("DZ", "", "Algeria"),
    ("GH", "", "Ghana"),
    ("AR", "", "Argentina"),
    ("CL", "", "Chile"),
    ("CO", "", "Colombia"),
    ("PE", "", "Peru"),
    ("UY", "", "Uruguay"),
    ("CR", "", "Costa Rica"),
    ("metals", "◆", "Metals"),
    ("energy", "ϟ", "Energy"),
    ("grains", "♣", "Grains"),
    ("softs", "♠", "Softs"),
    ("livestock", "♞", "Livestock"),
    ("index", "∑", "Index futures"),
    ("rates", "%", "Rate futures"),
    ("currency", "↔", "Currency futures"),
    ("crypto", "₿", "Crypto futures"),
    ("binance", "❖", "Binance"),
    ("binance-usdm", "◇", "Binance perpetuals"),
    ("hyperliquid", "◍", "Hyperliquid"),
    ("deribit", "◐", "Deribit"),
    ("dex", "◌", "DEX"),
];

/// The countries' codes, and the euro area's, `EU`: the regions with a flag.
pub fn countries() -> impl Iterator<Item = &'static str> {
    (REGIONS.iter())
        .filter(|(_, icon, _)| icon.is_empty())
        .map(|(code, _, _)| *code)
}

/// A region's icon, a country's flag, and its name. One not known is its own name.
pub fn region(code: &str) -> (String, &str) {
    match REGIONS.iter().find(|region| region.0 == code) {
        Some((_, "", name)) => (flag(code), name),
        Some((_, icon, name)) => ((*icon).to_owned(), name),
        None => (String::new(), code),
    }
}

/// A country's flag, by its two-letter code: two letters of the emoji alphabet flags are made of.
pub fn flag(code: &str) -> String {
    (code.bytes())
        .filter_map(|letter| char::from_u32(0x1F1E6 + u32::from(letter.checked_sub(b'A')?)))
        .collect()
}

static LIBRARY: LazyLock<Vec<Market>> = LazyLock::new(|| {
    (include_str!("library.tsv").lines())
        .filter(|line| !line.starts_with('#'))
        .filter_map(Market::parse)
        .collect()
});

/// The first with each symbol: what has options is a market of its own before that.
static BY_SYMBOL: LazyLock<HashMap<&str, &Market>> =
    LazyLock::new(|| LIBRARY.iter().rev().map(|m| (m.symbol, m)).collect());

/// All of it: category by category, in each region the most important first.
pub fn all() -> &'static [Market] {
    &LIBRARY
}

/// The market a symbol is of.
pub fn find(symbol: &str) -> Option<&'static Market> {
    BY_SYMBOL.get(symbol).copied()
}

/// The regions `category` has markets of, in the order they're shown.
pub fn regions(category: Category) -> Vec<&'static str> {
    let has = |code: &str| {
        (LIBRARY.iter()).any(|market| market.category == category && market.region == code)
    };
    (REGIONS.iter().map(|region| region.0))
        .filter(|code| has(code))
        .collect()
}

/// The markets of `category`, of all if it's `None`, and of `region`, likewise, that have every
/// word of `text`.
pub fn search(
    category: Option<Category>,
    region: Option<&str>,
    text: &str,
) -> impl Iterator<Item = &'static Market> {
    let words: Vec<String> = (text.to_lowercase().split_whitespace())
        .map(str::to_owned)
        .collect();
    LIBRARY.iter().filter(move |market| {
        category.is_none_or(|category| market.category == category)
            && region.is_none_or(|region| market.region == region)
            && (words.is_empty() || market.has(&words))
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn every_line_of_the_table_is_a_market_once_in_its_category() {
        let lines = (include_str!("library.tsv").lines()).filter(|line| !line.starts_with('#'));
        let mut symbols = HashSet::new();
        for line in lines {
            let market = Market::parse(line).unwrap_or_else(|| panic!("{line}"));
            let known = REGIONS.iter().any(|region| region.0 == market.region);
            assert!(known, "a region of {line}");
            let once = symbols.insert((market.category, market.symbol));
            assert!(once, "{} twice", market.symbol);
            for text in [market.symbol, market.label, market.name] {
                assert!(!text.is_empty() && text.trim() == text, "{line}");
            }
        }
        assert_eq!(symbols.len(), all().len());
    }

    #[test]
    fn two_markets_of_a_region_are_never_called_the_same() {
        let mut labels = HashSet::new();
        for market in all() {
            let called = (market.category, market.region, market.label);
            assert!(labels.insert(called), "{called:?} twice");
        }
    }

    #[test]
    fn every_category_has_markets_and_every_country_a_flag() {
        for category in Category::ALL {
            assert_eq!(Category::from_key(category.key()), Some(category));
            assert!(!regions(category).is_empty(), "{category:?}");
        }
        assert_eq!(Category::from_key("nfts"), None);
        assert_eq!(region("JP"), ("🇯🇵".to_owned(), "Japan"));
        assert_eq!(region("metals"), ("◆".to_owned(), "Metals"));
        assert_eq!(region("XX"), (String::new(), "XX"));
        for (code, icon, _) in REGIONS {
            let country = code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase());
            assert_eq!(country, icon.is_empty(), "{code}: a flag or an icon");
        }
    }

    #[test]
    fn a_market_is_found_by_its_symbol_or_by_words() {
        let toyota = find("7203.T").unwrap();
        assert_eq!((toyota.category, toyota.region), (Category::Stocks, "JP"));
        assert!(find("NOTHING").is_none());
        let found = |category, region, text| -> Vec<&str> {
            search(category, region, text).map(|m| m.symbol).collect()
        };
        assert!(found(None, None, "toyota japan").contains(&"7203.T"));
        assert_eq!(found(None, Some("JP"), "nikkei 300"), ["^N300"]);
        assert_eq!(found(Some(Category::Indices), Some("NZ"), ""), ["^NZ50"]);
        assert!(found(Some(Category::Forex), None, "toyota").is_empty());
        // Bitcoin's perpetual is a future, and what bitcoin's options are on.
        let bitcoin = "deribit:BTC-PERPETUAL";
        assert_eq!(find(bitcoin).unwrap().category, Category::CryptoFutures);
        assert!(found(Some(Category::CryptoOptions), None, "bitcoin").contains(&bitcoin));
    }

    #[test]
    fn regions_come_in_the_order_they_are_shown() {
        let of = regions(Category::Commodities);
        assert_eq!(of, ["metals", "energy", "grains", "softs", "livestock"]);
        assert_eq!(regions(Category::Stocks)[..3], ["US", "GB", "DE"]);
    }
}
