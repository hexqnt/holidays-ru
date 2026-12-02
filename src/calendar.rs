use crate::raw_date::RawDate;
use crate::{DayFlags, Resolved, official, predict_mod};
use core::marker::PhantomData;

mod sealed {
    pub trait Sealed {}
}

/// Федеральный производственный календарь РФ.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Federal;

impl Calendar for Federal {
    const IS_COMPLETE: bool = true;

    #[inline]
    fn flags_ymd(year: i32, month: u8, day: u8) -> Option<Resolved<DayFlags>> {
        RawDate::from_ymd(year, month, day).map(federal_flags_raw)
    }
}

impl sealed::Sealed for Federal {}

/// Полный производственный календарь с региональными исключениями.
///
/// Тип объединяет федеральный календарь с региональным overlay-календарём `R`.
/// В отличие от самого `R`, результат содержит полную информацию о рабочих и
/// нерабочих днях, поэтому может использоваться во всех функциях для
/// диапазонов дат.
///
/// # Пример
///
/// ```rust
/// use holidays_ru::{FederalWithRegion, regions};
///
/// type Tatarstan = FederalWithRegion<regions::Tatarstan>;
///
/// let Some(flags) = holidays_ru::flags_ymd::<Tatarstan>(2026, 11, 6) else {
///     return;
/// };
/// let flags = flags.value();
/// assert!(flags.is_day_off());
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct FederalWithRegion<R: RegionalCalendar>(PhantomData<fn() -> R>);

impl<R: RegionalCalendar> sealed::Sealed for FederalWithRegion<R> {}

impl<R: RegionalCalendar> Calendar for FederalWithRegion<R> {
    const IS_COMPLETE: bool = true;

    #[inline]
    fn flags_ymd(year: i32, month: u8, day: u8) -> Option<Resolved<DayFlags>> {
        let federal = Federal::flags_ymd(year, month, day)?;
        let region = R::flags_ymd(year, month, day)?;

        Some(match (federal, region) {
            (Resolved::Fact(federal), Resolved::Fact(region)) => {
                Resolved::Fact(federal.with_overlay(region))
            }
            (federal, region) => Resolved::Predict(federal.value().with_overlay(region.value())),
        })
    }
}

/// Типизированный источник календарных данных.
///
/// Реализации этого trait предоставляются крейтом. Пользователь выбирает
/// календарь через marker-тип, например [`Federal`] или [`regions::Tatarstan`].
pub trait Calendar: sealed::Sealed {
    /// `true`, если календарь содержит полную информацию о рабочих и нерабочих днях.
    const IS_COMPLETE: bool;

    /// Возвращает [`DayFlags`] для даты, заданной годом, месяцем и днём.
    fn flags_ymd(year: i32, month: u8, day: u8) -> Option<Resolved<DayFlags>>;
}

/// Типизированный источник региональных overlay-данных.
///
/// Такой календарь содержит только региональные исключения и должен
/// объединяться с [`Federal`] для получения полного производственного
/// календаря. Для этого используйте [`FederalWithRegion`],
/// [`crate::flags_with_region_ymd`] или, при включённой фиче `chrono` либо
/// `time`, [`crate::flags_with_region`].
pub trait RegionalCalendar: Calendar {}

#[inline]
pub(crate) fn federal_flags_raw(date: RawDate) -> Resolved<DayFlags> {
    if let Some(flags) = official::flags(date) {
        Resolved::Fact(flags)
    } else {
        Resolved::Predict(predict_mod::flags(date))
    }
}

macro_rules! region_marker {
    ($name:ident, $module:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
        pub struct $name;

        impl super::sealed::Sealed for $name {}

        impl super::Calendar for $name {
            const IS_COMPLETE: bool = false;

            #[inline]
            fn flags_ymd(
                year: i32,
                month: u8,
                day: u8,
            ) -> Option<crate::Resolved<crate::DayFlags>> {
                let date = crate::raw_date::RawDate::from_ymd(year, month, day)?;
                Some(crate::data::regional::$module::flags(date))
            }
        }

        impl super::RegionalCalendar for $name {}
    };
}

/// Marker-типы региональных overlay-календарей.
pub mod regions {
    region_marker!(Adygea, adygea, "Республика Адыгея.");
    region_marker!(AltaiRepublic, altai_republic, "Республика Алтай.");
    region_marker!(Bashkortostan, bashkortostan, "Республика Башкортостан.");
    region_marker!(Buryatia, buryatia, "Республика Бурятия.");
    region_marker!(Dagestan, dagestan, "Республика Дагестан.");
    region_marker!(Ingushetia, ingushetia, "Республика Ингушетия.");
    region_marker!(
        KabardinoBalkaria,
        kabardino_balkaria,
        "Кабардино-Балкарская Республика."
    );
    region_marker!(Kalmykia, kalmykia, "Республика Калмыкия.");
    region_marker!(
        KarachayCherkessia,
        karachay_cherkessia,
        "Карачаево-Черкесская Республика."
    );
    region_marker!(Crimea, crimea, "Республика Крым.");
    region_marker!(Mordovia, mordovia, "Республика Мордовия.");
    region_marker!(
        NorthOssetiaAlania,
        north_ossetia_alania,
        "Республика Северная Осетия - Алания."
    );
    region_marker!(Tatarstan, tatarstan, "Республика Татарстан.");
    region_marker!(
        Tuva,
        tuva,
        "Республика Тыва. На 2027 год подтверждённые региональные даты возвращаются как `Resolved::Fact`. Для остальных дат возвращается `Resolved::Predict`, пока в календарь не внесена дата Наадыма."
    );
    region_marker!(Chechnya, chechnya, "Чеченская Республика.");
    region_marker!(Chuvashia, chuvashia, "Чувашская Республика - Чувашия.");
    region_marker!(ZabaykalskyKrai, zabaykalsky_krai, "Забайкальский край.");
    region_marker!(KrasnodarKrai, krasnodar_krai, "Краснодарский край.");
    region_marker!(StavropolKrai, stavropol_krai, "Ставропольский край.");
    region_marker!(BelgorodOblast, belgorod_oblast, "Белгородская область.");
    region_marker!(BryanskOblast, bryansk_oblast, "Брянская область.");
    region_marker!(IrkutskOblast, irkutsk_oblast, "Иркутская область.");
    region_marker!(OmskOblast, omsk_oblast, "Омская область.");
    region_marker!(PenzaOblast, penza_oblast, "Пензенская область.");
    region_marker!(SaratovOblast, saratov_oblast, "Саратовская область.");
    region_marker!(TambovOblast, tambov_oblast, "Тамбовская область.");
}
