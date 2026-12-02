use crate::data::{YearFact, flags_from_regional_year_fact, months};
use crate::raw_date::RawDate;
use crate::{DayFlags, Resolved};

/// Первый год, для которого есть региональные данные: Республика Тыва.
pub(crate) const FIRST_YEAR: i32 = 1999;

/// Региональный overlay-календарь: Республика Тыва, 1999 год.
pub(crate) const Y1999: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2000 год.
pub(crate) const Y2000: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2001 год.
pub(crate) const Y2001: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2002 год.
pub(crate) const Y2002: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2003 год.
pub(crate) const Y2003: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2004 год.
pub(crate) const Y2004: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2005 год.
pub(crate) const Y2005: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2006 год.
pub(crate) const Y2006: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2007 год.
pub(crate) const Y2007: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2008 год.
pub(crate) const Y2008: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2009 год.
pub(crate) const Y2009: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2010 год.
pub(crate) const Y2010: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2011 год.
pub(crate) const Y2011: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2012 год.
pub(crate) const Y2012: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2013 год.
pub(crate) const Y2013: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2014 год.
pub(crate) const Y2014: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2015 год.
pub(crate) const Y2015: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2016 год.
pub(crate) const Y2016: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2017 год.
pub(crate) const Y2017: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2018 год.
pub(crate) const Y2018: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2019 год.
pub(crate) const Y2019: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2020 год.
pub(crate) const Y2020: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2021 год.
pub(crate) const Y2021: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2022 год.
pub(crate) const Y2022: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2023 год.
pub(crate) const Y2023: YearFact = YearFact {
    holidays: months! {
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2024 год.
pub(crate) const Y2024: YearFact = YearFact {
    holidays: months! {
        // Постановление Верховного Хурала (парламента) Республики Тыва от 13.12.2023 N 2296 ПВХ-III: Шагаа.
        Feb: [10],
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Постановление Правительства Республики Тыва от 31.05.2024 N 275: Наадым.
        Jul: [19],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2025 год.
pub(crate) const Y2025: YearFact = YearFact {
    holidays: months! {
        // Постановление Верховного Хурала (парламента) Республики Тыва от 11.12.2024 N 192 ПВХ-IV: Шагаа.
        Mar: [1],
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции Республики Тыва.
        May: [6],
        // Постановление Правительства Республики Тыва от 17.04.2025 N 169: Наадым.
        Jul: [18],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Региональный overlay-календарь: Республика Тыва, 2026 год.
pub(crate) const Y2026: YearFact = YearFact {
    holidays: months! {
        // Постановление Верховного Хурала (парламента) Республики Тыва от 10.12.2025 N 566 ПВХ-IV: Шагаа.
        Feb: [18],
        // Постановление Верховного Хурала (парламента) Республики Тыва от 15.04.2026 N 742 ПВХ-IV: День Конституции Республики Тыва.
        May: [8],
        // Постановление Правительства Республики Тыва от 22.06.2026 N 266: Наадым.
        Jul: [24],
        // Закон Республики Тыва от 12.02.1999 N 143: День Республики Тыва.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

/// Подтверждённые региональные даты Тывы на 2027 год. Дата Наадыма устанавливается отдельно.
const Y2027: YearFact = YearFact {
    holidays: months! {
        // Постановление Верховного Хурала от 25.11.2026 N 946 ПВХ-IV: Шагаа.
        Feb: [7],
        // Закон Республики Тыва от 12.02.1999 N 143: День Конституции и День Республики.
        May: [6],
        Aug: [15],
    },
    extra_days_off: months! {
        Feb: [8],
        // Статья 1 Закона Республики Тыва N 143: перенос с воскресенья 15 августа.
        Aug: [16],
    },
    working_days: months! {},
    short_days: months! { May: [5] },
    transferred_days: months! {
        Feb: [7, 8],
        Aug: [15, 16],
    },
};

static YEARS: [YearFact; 28] = [
    Y1999, Y2000, Y2001, Y2002, Y2003, Y2004, Y2005, Y2006, Y2007, Y2008, Y2009, Y2010, Y2011,
    Y2012, Y2013, Y2014, Y2015, Y2016, Y2017, Y2018, Y2019, Y2020, Y2021, Y2022, Y2023, Y2024,
    Y2025, Y2026,
];

/// Прогноз регионального overlay-календаря по ежегодным фиксированным датам.
static PREDICT: YearFact = YearFact {
    holidays: months! {
        // ежегодный фиксированный праздник.
        May: [6],
        // ежегодный фиксированный праздник.
        Aug: [15],
    },
    extra_days_off: months! {},
    working_days: months! {},
    short_days: months! {},
    transferred_days: months! {},
};

#[inline]
pub(crate) fn flags(date: RawDate) -> Resolved<DayFlags> {
    if date.year == 2027 {
        let flags = flags_from_regional_year_fact(&Y2027, date);
        return if flags == DayFlags::EMPTY {
            Resolved::Predict(flags)
        } else {
            Resolved::Fact(flags)
        };
    }

    super::resolve(date, FIRST_YEAR, &YEARS, &PREDICT)
}
