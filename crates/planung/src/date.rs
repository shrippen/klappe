//! The calendar of the schedule's dates (`2027-03-15`).

/// Days since 1970-01-01 (a Thursday) of the proleptic Gregorian calendar, after
/// H. Hinnant's `days_from_civil`.
fn days_of(date: &str) -> Option<i64> {
    let mut parts = date.split('-').map(|p| p.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = of_era * 365 + of_era / 4 - of_era / 100 + of_year;

    Some(era * 146_097 + day_of_era - 719_468)
}

/// The inverse of `days_of`.
fn date_of(days: i64) -> String {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let of_year = day_of_era - (365 * of_era + of_era / 4 - of_era / 100);
    let shifted = (5 * of_year + 2) / 153;
    let day = of_year - (153 * shifted + 2) / 5 + 1;
    let month = (shifted + 2) % 12 + 1;
    let year = of_era + era * 400 + i64::from(month <= 2);

    format!("{year:04}-{month:02}-{day:02}")
}

/// The day after `date`.
pub(crate) fn next_date(date: &str) -> Option<String> {
    days_of(date).map(|d| date_of(d + 1))
}

pub(crate) fn is_weekend(date: &str) -> bool {
    const WEEK: i64 = 7;
    /// Saturday and Sunday, counted from the Thursday of day 0.
    const WEEKEND: [i64; 2] = [2, 3];

    days_of(date).is_some_and(|d| WEEKEND.contains(&d.rem_euclid(WEEK)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_next_day_crosses_months_years_and_leap_days() {
        let next = |d| next_date(d).unwrap_or_default();

        assert_eq!(next("2027-12-31"), "2028-01-01");
        assert_eq!(next("2028-02-28"), "2028-02-29");
        assert_eq!(next("2027-02-28"), "2027-03-01");
    }

    #[test]
    fn saturday_and_sunday_are_the_weekend() {
        let days = ["2027-03-05", "2027-03-06", "2027-03-07", "2027-03-08"];

        assert_eq!(days.map(is_weekend), [false, true, true, false]);
    }
}
