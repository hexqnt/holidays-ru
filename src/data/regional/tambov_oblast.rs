use crate::data::MonthDay;
use crate::raw_date::RawDate;
use crate::{DayFlags, Resolved};

const FIRST_YEAR: i32 = 2027;

// Приложение к Закону Тамбовской области от 04.08.2026 N 870-З, 2027–2053 годы.
const RADONITSA: [MonthDay; 27] = [
    MonthDay::new(5, 11), // 2027
    MonthDay::new(4, 25), // 2028
    MonthDay::new(4, 17), // 2029
    MonthDay::new(5, 7),  // 2030
    MonthDay::new(4, 22), // 2031
    MonthDay::new(5, 11), // 2032
    MonthDay::new(5, 3),  // 2033
    MonthDay::new(4, 18), // 2034
    MonthDay::new(5, 8),  // 2035
    MonthDay::new(4, 29), // 2036
    MonthDay::new(4, 14), // 2037
    MonthDay::new(5, 4),  // 2038
    MonthDay::new(4, 26), // 2039
    MonthDay::new(5, 15), // 2040
    MonthDay::new(4, 30), // 2041
    MonthDay::new(4, 22), // 2042
    MonthDay::new(5, 12), // 2043
    MonthDay::new(5, 3),  // 2044
    MonthDay::new(4, 18), // 2045
    MonthDay::new(5, 8),  // 2046
    MonthDay::new(4, 30), // 2047
    MonthDay::new(4, 14), // 2048
    MonthDay::new(5, 4),  // 2049
    MonthDay::new(4, 26), // 2050
    MonthDay::new(5, 16), // 2051
    MonthDay::new(4, 30), // 2052
    MonthDay::new(4, 22), // 2053
];

#[inline]
pub(crate) fn flags(date: RawDate) -> Resolved<DayFlags> {
    let Some(holiday) = usize::try_from(date.year - FIRST_YEAR)
        .ok()
        .and_then(|index| RADONITSA.get(index))
    else {
        return Resolved::Predict(DayFlags::EMPTY);
    };

    let is_holiday = date.month == holiday.month && date.day == holiday.day;
    // 10 мая 2027 года — федеральный выходной. В следующих годах сокращение применяется при объединении календарей, если накануне рабочий день.
    let is_eve =
        date.year != FIRST_YEAR && date.month == holiday.month && date.day + 1 == holiday.day;
    Resolved::Fact(
        DayFlags::EMPTY
            .with_if(is_holiday, DayFlags::HOLIDAY.with(DayFlags::DAY_OFF))
            .with_if(is_eve, DayFlags::SHORT_DAY),
    )
}
