use jiff::civil::{Date, Weekday};

/// US Thanksgiving: the fourth Thursday of November.
pub fn thanksgiving(year: i32) -> Date {
    let year = i16::try_from(year).expect("a year that fits a calendar date");
    jiff::civil::date(year, 11, 1).nth_weekday_of_month(4, Weekday::Thursday).expect("November has four Thursdays")
}

/// This year's Thanksgiving, or next year's once this year's has passed.
pub fn next_thanksgiving(today: Date) -> Date {
    let this_year = thanksgiving(i32::from(today.year()));
    if today <= this_year {
        this_year
    } else {
        thanksgiving(i32::from(today.year()) + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_dates() {
        assert_eq!(thanksgiving(2020), jiff::civil::date(2020, 11, 26));
        assert_eq!(thanksgiving(2021), jiff::civil::date(2021, 11, 25));
        assert_eq!(thanksgiving(2024), jiff::civil::date(2024, 11, 28));
        assert_eq!(thanksgiving(2025), jiff::civil::date(2025, 11, 27));
        assert_eq!(thanksgiving(2026), jiff::civil::date(2026, 11, 26));
    }

    #[test]
    fn rolls_to_next_year() {
        let after = jiff::civil::date(2026, 11, 27);
        assert_eq!(next_thanksgiving(after), thanksgiving(2027));
        let day_of = jiff::civil::date(2026, 11, 26);
        assert_eq!(next_thanksgiving(day_of), day_of);
    }
}
