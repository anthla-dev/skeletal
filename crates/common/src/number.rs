const EXACT_DIGITS: usize = 60;

struct Decimal {
    digits: Vec<u8>,
    exponent: i32,
}

impl Decimal {
    fn read(scientific: &str) -> Self {
        let (mantissa, exponent) = scientific.split_once('e').unwrap_or((scientific, "0"));
        let digits = mantissa.bytes().filter(u8::is_ascii_digit).map(|digit| digit - b'0').collect();
        Self { digits, exponent: exponent.parse().unwrap_or(0) }
    }

    fn shortest(value: f64) -> Self {
        Self::read(&format!("{value:e}"))
    }

    fn exact(value: f64) -> Self {
        Self::read(&format!("{value:.EXACT_DIGITS$e}"))
    }

    fn round_half_up(mut self, kept: usize) -> Self {
        let up = self.digits.get(kept).is_some_and(|&next| next >= 5);
        self.digits.truncate(kept);
        if !up {
            return self;
        }
        for digit in self.digits.iter_mut().rev() {
            if *digit < 9 {
                *digit += 1;
                return self;
            }
            *digit = 0;
        }
        self.digits.insert(0, 1);
        self.digits.truncate(kept.max(1));
        self.exponent += 1;
        self
    }

    fn text(&self, range: impl Iterator<Item = usize>) -> String {
        range.map(|at| char::from(b'0' + self.digits.get(at).copied().unwrap_or(0))).collect()
    }
}

fn special(value: f64) -> Option<&'static str> {
    if value.is_nan() {
        Some("NaN")
    } else if value == f64::INFINITY {
        Some("Infinity")
    } else if value == f64::NEG_INFINITY {
        Some("-Infinity")
    } else if value == 0.0 {
        Some("0")
    } else {
        None
    }
}

pub fn show(value: f64) -> String {
    if let Some(name) = special(value) {
        return name.into();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let decimal = Decimal::shortest(value.abs());
    let count = decimal.digits.len();
    let point = decimal.exponent + 1;
    let whole = usize::try_from(point).unwrap_or(0);
    match point {
        1..=21 if count <= whole => format!("{sign}{}", decimal.text(0..whole)),
        1..=21 => format!("{sign}{}.{}", decimal.text(0..whole), decimal.text(whole..count)),
        -5..=0 => {
            format!("{sign}0.{}{}", "0".repeat(usize::try_from(-point).unwrap_or(0)), decimal.text(0..count))
        }
        _ => {
            let fraction = if count > 1 { format!(".{}", decimal.text(1..count)) } else { String::new() };
            format!("{sign}{}{fraction}e{:+}", decimal.text(0..1), decimal.exponent)
        }
    }
}

pub fn show_three_digits(value: f64) -> String {
    if special(value).is_some() {
        return show(value);
    }
    let rounded = Decimal::exact(value.abs()).round_half_up(3);
    let short = format!("{}e{}", rounded.text(0..3), rounded.exponent - 2);
    show(short.parse::<f64>().unwrap_or(value).copysign(value))
}

pub fn show_one_decimal(value: f64) -> String {
    let decimal = Decimal::exact(value.abs());
    let exponent = decimal.exponent;
    let Ok(kept) = usize::try_from(exponent + 2) else { return "0.0".into() };
    let Decimal { digits, exponent } = if value == 0.0 { decimal } else { decimal.round_half_up(kept) };
    let whole = usize::try_from(exponent + 1).unwrap_or(0);
    let rounded = Decimal { digits, exponent };
    let sign = if value < 0.0 { "-" } else { "" };
    match whole {
        0 if exponent == -1 => format!("{sign}0.{}", rounded.text(0..1)),
        0 => "0.0".into(),
        _ => format!("{sign}{}.{}", rounded.text(0..whole), rounded.text(whole..=whole)),
    }
}

#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn whole(value: f64) -> u32 {
    value.round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn a_whole_number_is_the_nearest_one_that_fits() {
        assert_eq!([2.4, 2.5, -7.0, f64::INFINITY, f64::NAN].map(whole), [2, 3, 0, u32::MAX, 0]);
    }

    #[test]
    fn numbers_look_as_they_do_in_javascript() {
        let shown = [
            (0.0, "0"),
            (-0.0, "0"),
            (1.0, "1"),
            (-17.0, "-17"),
            (1500.0, "1500"),
            (0.1, "0.1"),
            (2.5, "2.5"),
            (1e-6, "0.000001"),
            (1e-7, "1e-7"),
            (1.25e-7, "1.25e-7"),
            (1e20, "100000000000000000000"),
            (1e21, "1e+21"),
            (1.5e300, "1.5e+300"),
            (123_456.789, "123456.789"),
            (0.000_123, "0.000123"),
            (f64::INFINITY, "Infinity"),
            (f64::NEG_INFINITY, "-Infinity"),
            (f64::NAN, "NaN"),
            (5e-324, "5e-324"),
            (f64::MAX, "1.7976931348623157e+308"),
        ];
        for (value, text) in shown {
            assert_eq!(show(value), text);
        }
    }

    #[test]
    fn three_digits_round_the_exact_value_with_ties_away_from_zero() {
        let shown = [
            (1.125, "1.13"),
            (1.005, "1"),
            (0.099_999_999_999_999_64, "0.1"),
            (1234.5, "1230"),
            (9.995, "9.99"),
            (999.5, "1000"),
            (0.000_001_1, "0.0000011"),
            (1e-6, "0.000001"),
            (1.0e30, "1e+30"),
            (-1.125, "-1.13"),
            (f64::INFINITY, "Infinity"),
        ];
        for (value, text) in shown {
            assert_eq!(show_three_digits(value), text, "{value}");
        }
    }

    #[test]
    fn one_decimal_rounds_ties_up_as_to_fixed_does() {
        let shown = [
            (0.0, "0.0"),
            (0.25, "0.3"),
            (0.05, "0.1"),
            (0.04, "0.0"),
            (0.95, "0.9"),
            (0.96, "1.0"),
            (64.0, "64.0"),
            (95.0, "95.0"),
            (1.45, "1.4"),
            (9.96, "10.0"),
            (1024.75, "1024.8"),
            (-0.25, "-0.3"),
        ];
        for (value, text) in shown {
            assert_eq!(show_one_decimal(value), text, "{value}");
        }
    }

    proptest! {
        #[test]
        fn what_is_shown_reads_back_as_the_same_number(value in any::<f64>().prop_filter("finite", |v| v.is_finite())) {
            prop_assert_eq!(show(value).parse::<f64>().unwrap(), value);
        }

        #[test]
        fn three_digits_are_close(value in -1e12..1e12f64) {
            let shown = show_three_digits(value).parse::<f64>().unwrap();
            prop_assert!((shown - value).abs() <= value.abs() * 0.0051);
        }

        #[test]
        fn one_decimal_is_close(value in -1e9..1e9f64) {
            let shown = show_one_decimal(value).parse::<f64>().unwrap();
            prop_assert!((shown - value).abs() <= 0.050_001);
        }
    }
}
