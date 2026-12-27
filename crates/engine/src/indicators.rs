//! Indicators that update in O(1) per bar, allocating only when made.

/// Simple moving average of the last `n` values.
pub struct Sma {
    window: Vec<f64>,
    next: usize,
    sum: f64,
    filled: bool,
}

impl Sma {
    pub fn new(n: usize) -> Sma {
        Sma {
            window: vec![0.0; n.max(1)],
            next: 0,
            sum: 0.0,
            filled: false,
        }
    }

    pub fn update(&mut self, value: f64) {
        self.sum += value - self.window[self.next];
        self.window[self.next] = value;
        self.next += 1;
        if self.next == self.window.len() {
            self.next = 0;
            self.filled = true;
        }
    }

    /// `None` until `n` values have come.
    pub fn value(&self) -> Option<f64> {
        self.filled.then_some(self.sum / self.window.len() as f64)
    }
}

/// Exponential moving average with smoothing 2 / (n + 1), seeded with the first value.
pub struct Ema {
    alpha: f64,
    value: Option<f64>,
}

impl Ema {
    pub fn new(n: usize) -> Ema {
        Ema {
            alpha: 2.0 / (n.max(1) as f64 + 1.0),
            value: None,
        }
    }

    pub fn update(&mut self, value: f64) {
        self.value = Some(match self.value {
            Some(last) => last + self.alpha * (value - last),
            None => value,
        });
    }

    pub fn value(&self) -> Option<f64> {
        self.value
    }
}

/// Ehlers' Super Smoother: a two-pole low-pass filter that passes cycles longer than `period`
/// bars and cuts shorter ones, with less lag than an average as smooth. Seeded with the first
/// value.
pub struct LowPass {
    c1: f64,
    c2: f64,
    c3: f64,
    last: f64,
    /// The last two values out, newest first.
    out: Option<[f64; 2]>,
}

impl LowPass {
    pub fn new(period: usize) -> LowPass {
        let angle = std::f64::consts::SQRT_2 * std::f64::consts::PI / period.max(1) as f64;
        let a = (-angle).exp();
        let (c2, c3) = (2.0 * a * angle.cos(), -a * a);
        LowPass {
            c1: 1.0 - c2 - c3,
            c2,
            c3,
            last: 0.0,
            out: None,
        }
    }

    pub fn update(&mut self, value: f64) {
        let ([one, two], last) = match self.out {
            Some(out) => (out, self.last),
            None => ([value; 2], value),
        };
        let next = self.c1 * (value + last) / 2.0 + self.c2 * one + self.c3 * two;
        (self.out, self.last) = (Some([next, one]), value);
    }

    pub fn value(&self) -> Option<f64> {
        self.out.map(|[newest, _]| newest)
    }
}

/// Wilder's relative strength index of the last `n` changes, from 0, every change a fall, to
/// 100, every one a rise: their averages, seeded with the first `n`'s and smoothed by 1 / `n`.
pub struct Rsi {
    n: f64,
    last: Option<f64>,
    /// The changes so far, until there are `n`, and the average rise and fall.
    seen: usize,
    rise: f64,
    fall: f64,
}

impl Rsi {
    pub fn new(n: usize) -> Rsi {
        Rsi {
            n: n.max(1) as f64,
            last: None,
            seen: 0,
            rise: 0.0,
            fall: 0.0,
        }
    }

    pub fn update(&mut self, value: f64) {
        let Some(last) = self.last.replace(value) else {
            return;
        };
        let (rise, fall) = ((value - last).max(0.0), (last - value).max(0.0));
        self.seen += 1;
        // An average of the first `n`, then smoothed.
        let weight = (self.seen as f64).min(self.n);
        self.rise += (rise - self.rise) / weight;
        self.fall += (fall - self.fall) / weight;
    }

    /// `None` until `n` changes have come; 50 if none of them was one.
    pub fn value(&self) -> Option<f64> {
        if (self.seen as f64) < self.n {
            return None;
        }
        Some(match self.rise + self.fall {
            0.0 => 50.0,
            moved => 100.0 * self.rise / moved,
        })
    }
}

/// How many standard deviations of the last `n` values the last of them is from their mean.
pub struct ZScore {
    window: Vec<f64>,
    next: usize,
    filled: bool,
    sum: f64,
    squares: f64,
}

impl ZScore {
    pub fn new(n: usize) -> ZScore {
        ZScore {
            window: vec![0.0; n.max(2)],
            next: 0,
            filled: false,
            sum: 0.0,
            squares: 0.0,
        }
    }

    pub fn update(&mut self, value: f64) {
        let old = self.window[self.next];
        // ponytail: running sums lose digits on prices far above their spread (a million and
        // cents); sum over the window in `value` if that's ever needed.
        self.sum += value - old;
        self.squares += value * value - old * old;
        self.window[self.next] = value;
        self.next = (self.next + 1) % self.window.len();
        self.filled |= self.next == 0;
    }

    /// `None` until `n` values have come, or while they're all the same.
    pub fn value(&self) -> Option<f64> {
        if !self.filled {
            return None;
        }
        let n = self.window.len() as f64;
        let mean = self.sum / n;
        let deviation = (self.squares / n - mean * mean).max(0.0).sqrt();
        let last = self.window[(self.next + self.window.len() - 1) % self.window.len()];
        (deviation > 1e-12 * mean.abs().max(1.0)).then_some((last - mean) / deviation)
    }
}

/// Wilder's average true range of the last `n` bars: how far a bar goes, gaps from the close
/// before it included, averaged like [`Rsi`]'s changes.
pub struct Atr {
    n: f64,
    close: Option<f64>,
    seen: usize,
    value: f64,
}

impl Atr {
    pub fn new(n: usize) -> Atr {
        Atr {
            n: n.max(1) as f64,
            close: None,
            seen: 0,
            value: 0.0,
        }
    }

    pub fn update(&mut self, high: f64, low: f64, close: f64) {
        let range = match self.close.replace(close) {
            Some(before) => high.max(before) - low.min(before),
            None => high - low,
        };
        self.seen += 1;
        self.value += (range - self.value) / (self.seen as f64).min(self.n);
    }

    /// `None` until `n` bars have come.
    pub fn value(&self) -> Option<f64> {
        ((self.seen as f64) >= self.n).then_some(self.value)
    }
}

/// The most of the last `n` values, or the least: a queue of those that could still be, so each
/// value is looked at about twice.
struct Extreme {
    n: usize,
    least: bool,
    seen: usize,
    /// Each one's place and value, the oldest first.
    could: std::collections::VecDeque<(usize, f64)>,
}

impl Extreme {
    fn new(n: usize, least: bool) -> Extreme {
        Extreme {
            n: n.max(1),
            least,
            seen: 0,
            could: std::collections::VecDeque::new(),
        }
    }

    fn update(&mut self, value: f64) {
        let beaten = |had: f64| {
            if self.least {
                had >= value
            } else {
                had <= value
            }
        };
        while self.could.back().is_some_and(|&(_, had)| beaten(had)) {
            self.could.pop_back();
        }
        self.could.push_back((self.seen, value));
        self.seen += 1;
        while self
            .could
            .front()
            .is_some_and(|&(at, _)| at + self.n < self.seen)
        {
            self.could.pop_front();
        }
    }

    /// `None` until `n` values have come.
    fn value(&self) -> Option<f64> {
        let (_, value) = self.could.front()?;
        (self.seen >= self.n).then_some(*value)
    }
}

/// Bollinger's bands: the average of the last `n` closes, and `k` of their standard deviations
/// under and over it.
pub struct Bollinger {
    window: Vec<f64>,
    next: usize,
    filled: bool,
    sum: f64,
    squares: f64,
    k: f64,
}

impl Bollinger {
    pub fn new(n: usize, k: f64) -> Bollinger {
        Bollinger {
            window: vec![0.0; n.max(1)],
            next: 0,
            filled: false,
            sum: 0.0,
            squares: 0.0,
            k,
        }
    }

    pub fn update(&mut self, close: f64) {
        // ponytail: running sums, as ZScore's, lose digits far above the spread.
        let old = self.window[self.next];
        self.sum += close - old;
        self.squares += close * close - old * old;
        self.window[self.next] = close;
        self.next = (self.next + 1) % self.window.len();
        self.filled |= self.next == 0;
    }

    /// The lower band, the average and the upper band; `None` until `n` closes have come.
    pub fn value(&self) -> Option<[f64; 3]> {
        let n = self.window.len() as f64;
        let mean = self.sum / n;
        let wide = self.k * (self.squares / n - mean * mean).max(0.0).sqrt();
        self.filled.then_some([mean - wide, mean, mean + wide])
    }
}

/// Appel's MACD: how far the `fast` closes' [`Ema`] is over the `slow` one's, its own [`Ema`]
/// of `signal`, and how far it is over that.
pub struct Macd {
    fast: Ema,
    slow: Ema,
    signal: Ema,
    seen: usize,
    wait: usize,
}

impl Macd {
    pub fn new(fast: usize, slow: usize, signal: usize) -> Macd {
        Macd {
            fast: Ema::new(fast),
            slow: Ema::new(slow),
            signal: Ema::new(signal),
            seen: 0,
            wait: slow.max(fast),
        }
    }

    pub fn update(&mut self, close: f64) {
        self.fast.update(close);
        self.slow.update(close);
        self.seen += 1;
        if let (true, Some(fast), Some(slow)) =
            (self.seen >= self.wait, self.fast.value(), self.slow.value())
        {
            self.signal.update(fast - slow);
        }
    }

    /// The MACD, its signal and the histogram, the one less the other; `None` until `slow`
    /// closes have come.
    pub fn value(&self) -> Option<[f64; 3]> {
        let macd = self.fast.value()? - self.slow.value()?;
        let signal = self.signal.value().filter(|_| self.seen >= self.wait)?;
        Some([macd, signal, macd - signal])
    }
}

/// The volume-weighted average price since the start of each `span`, a day for one, of the bars'
/// typical prices: their high, low and close averaged.
pub struct Vwap {
    span: i64,
    started: Option<i64>,
    paid: f64,
    volume: f64,
    last: Option<f64>,
}

impl Vwap {
    /// `span` in the bars' time, `i64::MAX` for one from the first bar on.
    pub fn new(span: i64) -> Vwap {
        Vwap {
            span: span.max(1),
            started: None,
            paid: 0.0,
            volume: 0.0,
            last: None,
        }
    }

    pub fn update(&mut self, ts: i64, high: f64, low: f64, close: f64, volume: f64) {
        let start = ts.div_euclid(self.span);
        if self.started.replace(start) != Some(start) {
            (self.paid, self.volume) = (0.0, 0.0);
        }
        let typical = (high + low + close) / 3.0;
        self.paid += typical * volume;
        self.volume += volume;
        // Without volume yet, the typical price.
        self.last = Some(match self.volume > 0.0 {
            true => self.paid / self.volume,
            false => typical,
        });
    }

    pub fn value(&self) -> Option<f64> {
        self.last
    }
}

/// Donchian's channel: the lowest low and the highest high of the last `n` bars, and halfway.
pub struct Donchian {
    lows: Extreme,
    highs: Extreme,
}

impl Donchian {
    pub fn new(n: usize) -> Donchian {
        Donchian {
            lows: Extreme::new(n, true),
            highs: Extreme::new(n, false),
        }
    }

    pub fn update(&mut self, high: f64, low: f64) {
        self.highs.update(high);
        self.lows.update(low);
    }

    /// The low, the middle and the high; `None` until `n` bars have come.
    pub fn value(&self) -> Option<[f64; 3]> {
        let (low, high) = (self.lows.value()?, self.highs.value()?);
        Some([low, (low + high) / 2.0, high])
    }
}

/// Lane's stochastic: where the close is between the lowest low and the highest high of the last
/// `n` bars, from 0 to 100, its %K, and the [`Sma`] of the last `d` of those, its %D.
pub struct Stochastic {
    lows: Extreme,
    highs: Extreme,
    k: Option<f64>,
    d: Sma,
}

impl Stochastic {
    pub fn new(n: usize, d: usize) -> Stochastic {
        Stochastic {
            lows: Extreme::new(n, true),
            highs: Extreme::new(n, false),
            k: None,
            d: Sma::new(d),
        }
    }

    pub fn update(&mut self, high: f64, low: f64, close: f64) {
        self.highs.update(high);
        self.lows.update(low);
        if let (Some(low), Some(high)) = (self.lows.value(), self.highs.value()) {
            // Flat: halfway.
            let k = if high > low {
                100.0 * (close - low) / (high - low)
            } else {
                50.0
            };
            self.k = Some(k);
            self.d.update(k);
        }
    }

    /// %K and %D; `None` until both have enough bars.
    pub fn value(&self) -> Option<[f64; 2]> {
        Some([self.k?, self.d.value()?])
    }
}

/// Wilder's average directional index of the last `n` bars: how strong a trend is, from 0 to
/// 100, whichever way, with how much the highs rose (+DI) and the lows fell (-DI).
pub struct Adx {
    n: f64,
    before: Option<(f64, f64, f64)>,
    seen: usize,
    /// The true range's, the rise's and the fall's averages, smoothed by 1 / `n`.
    range: f64,
    rise: f64,
    fall: f64,
    trends: usize,
    adx: f64,
    di: [f64; 2],
}

impl Adx {
    pub fn new(n: usize) -> Adx {
        Adx {
            n: n.max(1) as f64,
            before: None,
            seen: 0,
            range: 0.0,
            rise: 0.0,
            fall: 0.0,
            trends: 0,
            adx: 0.0,
            di: [0.0; 2],
        }
    }

    pub fn update(&mut self, high: f64, low: f64, close: f64) {
        let Some((high_was, low_was, close_was)) = self.before.replace((high, low, close)) else {
            return;
        };
        let (up, down) = (high - high_was, low_was - low);
        let rise = if up > down && up > 0.0 { up } else { 0.0 };
        let fall = if down > up && down > 0.0 { down } else { 0.0 };
        let range = high.max(close_was) - low.min(close_was);
        self.seen += 1;
        let weight = (self.seen as f64).min(self.n);
        self.range += (range - self.range) / weight;
        self.rise += (rise - self.rise) / weight;
        self.fall += (fall - self.fall) / weight;
        if (self.seen as f64) < self.n || self.range <= 0.0 {
            return;
        }
        let di = [self.rise, self.fall].map(|moved| 100.0 * moved / self.range);
        let dx = match di[0] + di[1] {
            0.0 => 0.0,
            both => 100.0 * (di[0] - di[1]).abs() / both,
        };
        self.trends += 1;
        self.adx += (dx - self.adx) / (self.trends as f64).min(self.n);
        self.di = di;
    }

    /// The ADX, +DI and -DI; `None` until `n` directional moves have been averaged.
    pub fn value(&self) -> Option<[f64; 3]> {
        ((self.trends as f64) >= self.n).then_some([self.adx, self.di[0], self.di[1]])
    }
}

/// The supertrend: `k` [`Atr`]s of `n` bars under the middle of the bar in a rise, which only
/// rises, or over it in a fall, which only falls, until a close crosses it and it turns.
pub struct Supertrend {
    atr: Atr,
    k: f64,
    close: Option<f64>,
    /// The bands under and over, and whether it rises.
    bands: Option<(f64, f64, bool)>,
}

impl Supertrend {
    pub fn new(n: usize, k: f64) -> Supertrend {
        Supertrend {
            atr: Atr::new(n),
            k,
            close: None,
            bands: None,
        }
    }

    pub fn update(&mut self, high: f64, low: f64, close: f64) {
        self.atr.update(high, low, close);
        let was = self.close.replace(close);
        let Some(atr) = self.atr.value() else {
            return;
        };
        let middle = (high + low) / 2.0;
        let (under, over) = (middle - self.k * atr, middle + self.k * atr);
        self.bands = Some(match (self.bands, was) {
            (Some((under_was, over_was, rises)), Some(was)) => {
                let under = if under > under_was || was < under_was {
                    under
                } else {
                    under_was
                };
                let over = if over < over_was || was > over_was {
                    over
                } else {
                    over_was
                };
                let rises = match rises {
                    true => close >= under,
                    false => close > over,
                };
                (under, over, rises)
            }
            _ => (under, over, close >= middle),
        });
    }

    /// Its line, and whether it rises; `None` until `n` bars have come.
    pub fn value(&self) -> Option<(f64, bool)> {
        let (under, over, rises) = self.bands?;
        Some((if rises { under } else { over }, rises))
    }
}

/// How much traded at each of `rows` prices between the lowest low and the highest high of some
/// bars, each bar's volume spread evenly over its range; the row where the most traded, the
/// point of control; and the rows around it where 70% of it traded, its value area.
#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub low: f64,
    pub high: f64,
    /// The lowest row first.
    pub rows: Vec<f64>,
    pub control: usize,
    /// The lowest and the highest row of the value area.
    pub area: (usize, usize),
}

/// The [`Profile`] of `bars`, `None` without any volume.
pub fn profile(bars: &[quantika_core::Bar], rows: usize) -> Option<Profile> {
    let rows = rows.max(1);
    let low = bars
        .iter()
        .map(|bar| bar.low.to_f64())
        .fold(f64::INFINITY, f64::min);
    let high = bars
        .iter()
        .map(|bar| bar.high.to_f64())
        .fold(f64::NEG_INFINITY, f64::max);
    let tall = (high - low) / rows as f64;
    let row = |price: f64| match tall > 0.0 {
        true => (((price - low) / tall) as usize).min(rows - 1),
        false => 0,
    };
    let mut volume = vec![0.0; rows];
    for bar in bars {
        let (from, to) = (bar.low.to_f64(), bar.high.to_f64());
        let traded = bar.volume.to_f64();
        let (first, last) = (row(from), row(to));
        for (at, row_volume) in volume.iter_mut().enumerate().take(last + 1).skip(first) {
            // The part of the bar's range in the row.
            let (bottom, top) = (low + at as f64 * tall, low + (at + 1) as f64 * tall);
            let part = match to > from {
                true => (to.min(top) - from.max(bottom)).max(0.0) / (to - from),
                false => 1.0 / (last - first + 1) as f64,
            };
            *row_volume += traded * part;
        }
    }
    let total: f64 = volume.iter().sum();
    if total.is_nan() || total <= 0.0 {
        return None;
    }
    let control = (0..rows).fold(
        0,
        |best, at| if volume[at] > volume[best] { at } else { best },
    );
    let (mut area, mut inside) = ((control, control), volume[control]);
    while inside < total * 0.7 {
        let under = area.0.checked_sub(1).map(|at| volume[at]);
        let over = (area.1 + 1 < rows).then(|| volume[area.1 + 1]);
        match (under, over) {
            (Some(under), Some(over)) if under > over => {
                (area.0, inside) = (area.0 - 1, inside + under)
            }
            (_, Some(over)) => (area.1, inside) = (area.1 + 1, inside + over),
            (Some(under), None) => (area.0, inside) = (area.0 - 1, inside + under),
            (None, None) => break,
        }
    }
    Some(Profile {
        low,
        high,
        rows: volume,
        control,
        area,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sma_waits_for_its_window_then_slides() {
        let mut sma = Sma::new(3);
        sma.update(1.0);
        sma.update(2.0);
        assert_eq!(sma.value(), None);
        sma.update(3.0);
        assert_eq!(sma.value(), Some(2.0));
        sma.update(10.0);
        assert_eq!(sma.value(), Some(5.0));
    }

    #[test]
    fn ema_starts_at_the_first_value() {
        let mut ema = Ema::new(3);
        ema.update(10.0);
        assert_eq!(ema.value(), Some(10.0));
        ema.update(20.0);
        assert_eq!(ema.value(), Some(15.0));
    }

    #[test]
    fn sma_of_a_zero_window_is_the_last_value() {
        let mut sma = Sma::new(0);
        sma.update(4.0);
        assert_eq!(sma.value(), Some(4.0));
        sma.update(7.0);
        assert_eq!(sma.value(), Some(7.0));
    }

    #[test]
    fn ema_converges_to_a_constant_input() {
        let mut ema = Ema::new(10);
        ema.update(0.0);
        for _ in 0..500 {
            ema.update(50.0);
        }
        assert!((ema.value().unwrap() - 50.0).abs() < 1e-9);
    }

    #[test]
    fn rsi_averages_rises_against_falls_then_smooths() {
        let mut rsi = Rsi::new(2);
        for close in [1.0, 2.0] {
            rsi.update(close);
            assert_eq!(rsi.value(), None);
        }
        // Rises of 1 and 1: all rises.
        rsi.update(3.0);
        assert_eq!(rsi.value(), Some(100.0));
        // A fall of 1: rises (1 + 0) / 2, falls (0 + 1) / 2.
        rsi.update(2.0);
        assert_eq!(rsi.value(), Some(50.0));
        // Another: rises 0.25, falls 0.75.
        rsi.update(1.0);
        assert_eq!(rsi.value(), Some(25.0));
        let mut flat = Rsi::new(3);
        for _ in 0..5 {
            flat.update(7.0);
        }
        assert_eq!(flat.value(), Some(50.0));
    }

    #[test]
    fn z_score_is_the_last_value_s_distance_from_the_window_s_mean() {
        let mut z = ZScore::new(3);
        z.update(1.0);
        z.update(2.0);
        assert_eq!(z.value(), None);
        // Mean 2, deviation √(2/3).
        z.update(3.0);
        let expected = 1.0 / (2.0f64 / 3.0).sqrt();
        assert!((z.value().unwrap() - expected).abs() < 1e-12);
        z.update(4.0);
        assert!((z.value().unwrap() - expected).abs() < 1e-9);
        z.update(1.0);
        // 3, 4, 1: mean 8/3, deviation √(14/9).
        let expected = (1.0 - 8.0 / 3.0) / (14.0f64 / 9.0).sqrt();
        assert!((z.value().unwrap() - expected).abs() < 1e-9);
        for _ in 0..3 {
            z.update(5.0);
        }
        assert_eq!(z.value(), None, "no spread, no distance");
    }

    #[test]
    fn atr_counts_gaps_from_the_close_before() {
        let mut atr = Atr::new(2);
        atr.update(10.0, 8.0, 9.0);
        assert_eq!(atr.value(), None);
        atr.update(11.0, 9.0, 10.0);
        assert_eq!(atr.value(), Some(2.0));
        // A gap up: from the close before, 10, to the high, 15.
        atr.update(15.0, 12.0, 14.0);
        assert_eq!(atr.value(), Some(3.5));
    }

    #[test]
    fn low_pass_keeps_the_trend_and_cuts_the_wiggle() {
        let mut low = LowPass::new(10);
        assert_eq!(low.value(), None);
        low.update(7.0);
        assert_eq!(low.value(), Some(7.0));
        // A constant passes as it is.
        for _ in 0..10 {
            low.update(7.0);
        }
        assert!((low.value().unwrap() - 7.0).abs() < 1e-9);
        // 0, 10, 0, 10…: the shortest cycle there is, all cut, leaving its middle.
        for at in 0..400 {
            low.update(if at % 2 == 0 { 0.0 } else { 10.0 });
        }
        assert!(
            (low.value().unwrap() - 5.0).abs() < 1e-6,
            "{:?}",
            low.value()
        );
    }

    #[test]
    fn bands_and_channels_go_round_the_last_bars() {
        let mut bands = Bollinger::new(3, 2.0);
        for close in [5.0, 1.0, 2.0] {
            assert_eq!(bands.value(), None);
            bands.update(close);
        }
        bands.update(3.0);
        let [low, middle, high] = bands.value().unwrap();
        let wide = 2.0 * (2.0f64 / 3.0).sqrt();
        assert!((middle - 2.0).abs() < 1e-12 && (high - middle - wide).abs() < 1e-12);
        assert!((middle - low - wide).abs() < 1e-12);

        let mut channel = Donchian::new(3);
        for (high, low) in [(1.0, 0.5), (3.0, 2.0), (2.0, 1.0)] {
            channel.update(high, low);
        }
        assert_eq!(channel.value(), Some([0.5, 1.75, 3.0]));
        channel.update(5.0, 4.0);
        channel.update(4.0, 3.0);
        assert_eq!(channel.value(), Some([1.0, 3.0, 5.0]), "the oldest gone");
    }

    #[test]
    fn macd_waits_for_its_slow_average_and_is_nothing_on_flat_prices() {
        let mut macd = Macd::new(2, 3, 2);
        for _ in 0..2 {
            macd.update(10.0);
            assert_eq!(macd.value(), None);
        }
        macd.update(10.0);
        assert_eq!(macd.value(), Some([0.0, 0.0, 0.0]));
        macd.update(20.0);
        let [line, signal, histogram] = macd.value().unwrap();
        assert!(
            line > signal && signal > 0.0 && histogram > 0.0,
            "{line} {signal}"
        );
    }

    #[test]
    fn vwap_weighs_by_volume_and_starts_again_each_span() {
        let mut vwap = Vwap::new(100);
        vwap.update(0, 11.0, 9.0, 10.0, 1.0);
        vwap.update(50, 21.0, 19.0, 20.0, 3.0);
        assert_eq!(vwap.value(), Some(17.5));
        vwap.update(100, 31.0, 29.0, 30.0, 0.0);
        assert_eq!(vwap.value(), Some(30.0), "a new day, no volume yet");
    }

    #[test]
    fn a_stochastic_says_where_the_close_is_in_the_range() {
        let mut stochastic = Stochastic::new(3, 2);
        stochastic.update(10.0, 0.0, 5.0);
        stochastic.update(10.0, 0.0, 5.0);
        stochastic.update(10.0, 0.0, 10.0);
        assert_eq!(stochastic.value(), None, "%D waits for two %Ks");
        stochastic.update(10.0, 0.0, 0.0);
        assert_eq!(stochastic.value(), Some([0.0, 50.0]));
    }

    #[test]
    fn a_steady_rise_trends_strongly_up_and_a_crash_turns_the_supertrend() {
        let (mut adx, mut trend) = (Adx::new(5), Supertrend::new(3, 2.0));
        for day in 0..40 {
            let low = 100.0 + day as f64;
            adx.update(low + 2.0, low, low + 1.5);
            trend.update(low + 2.0, low, low + 1.5);
        }
        let [strength, up, down] = adx.value().unwrap();
        assert!(strength > 90.0 && up > down, "{strength} {up} {down}");
        let (line, rises) = trend.value().unwrap();
        assert!(rises && line < 141.5, "{line}");
        trend.update(120.0, 100.0, 101.0);
        let (line, rises) = trend.value().unwrap();
        assert!(!rises && line > 101.0, "{line}");
    }

    #[test]
    fn a_profile_puts_the_volume_where_it_traded_and_70_percent_around_the_most() {
        use quantika_core::{Bar, Price, Qty};
        let bar = |low: f64, high: f64, volume: f64| Bar {
            low: Price::from_f64(low),
            high: Price::from_f64(high),
            volume: Qty::from_f64(volume),
            ..Bar::default()
        };
        // One across 0 to 10, a unit a row, and 9 more between 4 and 5.
        let profile = profile(&[bar(0.0, 10.0, 10.0), bar(4.0, 5.0, 9.0)], 10).unwrap();
        assert_eq!((profile.low, profile.high, profile.control), (0.0, 10.0, 4));
        assert!((profile.rows[4] - 10.0).abs() < 1e-9 && (profile.rows[0] - 1.0).abs() < 1e-9);
        // 70% of 19: the 10 at 4, then a unit a row, over before under where they're even.
        assert_eq!(profile.area, (4, 8));
        assert_eq!(super::profile(&[bar(1.0, 2.0, 0.0)], 24), None);
    }
}
