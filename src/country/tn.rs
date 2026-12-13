//! Tunisia
use super::*;

/// Generate holiday map for Tunisia.
#[allow(unused_mut, unused_variables)]
pub fn build(
    years: &Option<&std::ops::Range<Year>>,
) -> Result<HashMap<Year, BTreeMap<NaiveDate, Holiday>>> {
    let mut map = HashMap::new();

    build_year(
        years,
        2001,
        vec![
            (NaiveDate::from_ymd_res(2001, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2001, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2001, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2001, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2001, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2001, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2001, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2001, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2001, 3, 26)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2001, 6, 4)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2001, 12, 16)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2001, 12, 17)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2001, 12, 18)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2001, 3, 4)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2001, 3, 5)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2001, 3, 6)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2001, 3, 7)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2002,
        vec![
            (NaiveDate::from_ymd_res(2002, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2002, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2002, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2002, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2002, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2002, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2002, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2002, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2002, 3, 15)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2002, 5, 24)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2002, 12, 5)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2002, 12, 6)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2002, 12, 7)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2002, 2, 21)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2002, 2, 22)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2002, 2, 23)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2002, 2, 24)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2003,
        vec![
            (NaiveDate::from_ymd_res(2003, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2003, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2003, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2003, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2003, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2003, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2003, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2003, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2003, 3, 4)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2003, 5, 13)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2003, 11, 25)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2003, 11, 26)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2003, 11, 27)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2003, 2, 10)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2003, 2, 11)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2003, 2, 12)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2003, 2, 13)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2004,
        vec![
            (NaiveDate::from_ymd_res(2004, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2004, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2004, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2004, 4, 9)?, "عيد الشهداء"),
            (
                NaiveDate::from_ymd_res(2004, 5, 1)?,
                "عيد العمال; عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2004, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2004, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2004, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2004, 2, 21)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2004, 11, 14)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2004, 11, 15)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2004, 11, 16)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2004, 1, 31)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2004, 2, 1)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2004, 2, 2)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2004, 2, 3)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2005,
        vec![
            (NaiveDate::from_ymd_res(2005, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2005, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2005, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2005, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2005, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2005, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2005, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2005, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2005, 2, 10)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2005, 4, 21)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2005, 11, 3)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2005, 11, 4)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2005, 11, 5)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2005, 1, 20)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2005, 1, 21)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2005, 1, 22)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2005, 1, 23)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2006,
        vec![
            (NaiveDate::from_ymd_res(2006, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2006, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2006, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2006, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2006, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2006, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2006, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2006, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2006, 1, 31)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2006, 4, 10)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2006, 10, 23)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2006, 10, 24)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2006, 10, 25)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2006, 1, 9)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2006, 12, 30)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2006, 1, 10)?, "عيد الأضحى (تقديري)"),
            (NaiveDate::from_ymd_res(2006, 12, 31)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2006, 1, 11)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2006, 1, 12)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2007,
        vec![
            (
                NaiveDate::from_ymd_res(2007, 1, 1)?,
                "رأس السنة الميلادية; عطلة عيد الأضحى (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2007, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2007, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2007, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2007, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2007, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2007, 8, 13)?, "عيد المرأة"),
            (
                NaiveDate::from_ymd_res(2007, 10, 15)?,
                "عطلة عيد الفطر (تقديري); عيد الجلاء",
            ),
            (
                NaiveDate::from_ymd_res(2007, 1, 20)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2007, 3, 31)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2007, 10, 13)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2007, 10, 14)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2007, 12, 19)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2007, 12, 20)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2007, 12, 21)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2007, 1, 2)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2007, 12, 22)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2008,
        vec![
            (NaiveDate::from_ymd_res(2008, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2008, 1, 14)?, "عيد الثورة والشباب"),
            (
                NaiveDate::from_ymd_res(2008, 3, 20)?,
                "عيد الاستقلال; عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2008, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2008, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2008, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2008, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2008, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2008, 1, 10)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2008, 12, 29)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2008, 10, 1)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2008, 10, 2)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2008, 10, 3)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2008, 12, 7)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2008, 12, 8)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2008, 12, 9)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2008, 12, 10)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2009,
        vec![
            (NaiveDate::from_ymd_res(2009, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2009, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2009, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2009, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2009, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2009, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2009, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2009, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2009, 12, 18)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2009, 3, 9)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2009, 9, 20)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2009, 9, 21)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2009, 9, 22)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2009, 11, 26)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2009, 11, 27)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2009, 11, 28)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2009, 11, 29)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2010,
        vec![
            (NaiveDate::from_ymd_res(2010, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2010, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2010, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2010, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2010, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2010, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2010, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2010, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2010, 12, 7)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2010, 2, 26)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2010, 9, 10)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2010, 9, 11)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2010, 9, 12)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2010, 11, 15)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2010, 11, 16)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2010, 11, 17)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2010, 11, 18)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2011,
        vec![
            (NaiveDate::from_ymd_res(2011, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2011, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2011, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2011, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2011, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2011, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2011, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2011, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2011, 11, 26)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2011, 2, 15)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2011, 8, 30)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2011, 8, 31)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2011, 9, 1)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2011, 11, 5)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2011, 11, 6)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2011, 11, 7)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2011, 11, 8)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2012,
        vec![
            (NaiveDate::from_ymd_res(2012, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2012, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2012, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2012, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2012, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2012, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2012, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2012, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2012, 11, 15)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2012, 2, 4)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2012, 8, 19)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2012, 8, 20)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2012, 8, 21)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2012, 10, 25)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2012, 10, 26)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2012, 10, 27)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2012, 10, 28)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2013,
        vec![
            (NaiveDate::from_ymd_res(2013, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2013, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2013, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2013, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2013, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2013, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2013, 8, 13)?, "عيد المرأة"),
            (
                NaiveDate::from_ymd_res(2013, 10, 15)?,
                "عيد الأضحى (تقديري); عيد الجلاء",
            ),
            (
                NaiveDate::from_ymd_res(2013, 11, 4)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2013, 1, 24)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2013, 8, 8)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2013, 8, 9)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2013, 8, 10)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2013, 10, 14)?, "يوم عرفة (تقديري)"),
            (
                NaiveDate::from_ymd_res(2013, 10, 16)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2013, 10, 17)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2014,
        vec![
            (NaiveDate::from_ymd_res(2014, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2014, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2014, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2014, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2014, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2014, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2014, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2014, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2014, 10, 25)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2014, 1, 13)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2014, 7, 28)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2014, 7, 29)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2014, 7, 30)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2014, 10, 3)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2014, 10, 4)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2014, 10, 5)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2014, 10, 6)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2015,
        vec![
            (NaiveDate::from_ymd_res(2015, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2015, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2015, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2015, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2015, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2015, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2015, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2015, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2015, 10, 14)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2015, 1, 3)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2015, 12, 23)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2015, 7, 17)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2015, 7, 18)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2015, 7, 19)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2015, 9, 22)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2015, 9, 23)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2015, 9, 24)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2015, 9, 25)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2016,
        vec![
            (NaiveDate::from_ymd_res(2016, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2016, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2016, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2016, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2016, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2016, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2016, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2016, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2016, 10, 2)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2016, 12, 11)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2016, 7, 6)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2016, 7, 7)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2016, 7, 8)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2016, 9, 10)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2016, 9, 11)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2016, 9, 12)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2016, 9, 13)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2017,
        vec![
            (NaiveDate::from_ymd_res(2017, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2017, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2017, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2017, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2017, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2017, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2017, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2017, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2017, 9, 21)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2017, 11, 30)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2017, 6, 25)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2017, 6, 26)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2017, 6, 27)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2017, 8, 31)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2017, 9, 1)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2017, 9, 2)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2017, 9, 3)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2018,
        vec![
            (NaiveDate::from_ymd_res(2018, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2018, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2018, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2018, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2018, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2018, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2018, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2018, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2018, 9, 11)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2018, 11, 20)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2018, 6, 15)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2018, 6, 16)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2018, 6, 17)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2018, 8, 20)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2018, 8, 21)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2018, 8, 22)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2018, 8, 23)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2019,
        vec![
            (NaiveDate::from_ymd_res(2019, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2019, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2019, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2019, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2019, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2019, 7, 25)?, "عيد الجمهورية"),
            (
                NaiveDate::from_ymd_res(2019, 8, 13)?,
                "عطلة عيد الأضحى (تقديري); عيد المرأة",
            ),
            (NaiveDate::from_ymd_res(2019, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2019, 8, 31)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2019, 11, 9)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2019, 6, 4)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2019, 6, 5)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2019, 6, 6)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2019, 8, 10)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2019, 8, 11)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2019, 8, 12)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2020,
        vec![
            (NaiveDate::from_ymd_res(2020, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2020, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2020, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2020, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2020, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2020, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2020, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2020, 10, 15)?, "عيد الجلاء"),
            (
                NaiveDate::from_ymd_res(2020, 8, 20)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2020, 10, 29)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2020, 5, 24)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2020, 5, 25)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2020, 5, 26)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2020, 7, 30)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2020, 7, 31)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2020, 8, 1)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2020, 8, 2)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2021,
        vec![
            (NaiveDate::from_ymd_res(2021, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2021, 1, 14)?, "عيد الثورة والشباب"),
            (NaiveDate::from_ymd_res(2021, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2021, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2021, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2021, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2021, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2021, 10, 15)?, "عيد الجلاء"),
            (NaiveDate::from_ymd_res(2021, 12, 17)?, "عيد الثورة"),
            (
                NaiveDate::from_ymd_res(2021, 8, 9)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2021, 10, 18)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2021, 5, 13)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2021, 5, 14)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2021, 5, 15)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2021, 7, 19)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2021, 7, 20)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2021, 7, 21)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2021, 7, 22)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2022,
        vec![
            (NaiveDate::from_ymd_res(2022, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2022, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2022, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2022, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2022, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2022, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2022, 10, 15)?, "عيد الجلاء"),
            (NaiveDate::from_ymd_res(2022, 12, 17)?, "عيد الثورة"),
            (
                NaiveDate::from_ymd_res(2022, 7, 30)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2022, 10, 8)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2022, 5, 2)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2022, 5, 3)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2022, 5, 4)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2022, 7, 8)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2022, 7, 9)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2022, 7, 10)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2022, 7, 11)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2023,
        vec![
            (NaiveDate::from_ymd_res(2023, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2023, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2023, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2023, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2023, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2023, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2023, 10, 15)?, "عيد الجلاء"),
            (NaiveDate::from_ymd_res(2023, 12, 17)?, "عيد الثورة"),
            (
                NaiveDate::from_ymd_res(2023, 7, 19)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2023, 9, 27)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2023, 4, 21)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2023, 4, 22)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2023, 4, 23)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2023, 6, 27)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2023, 6, 28)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2023, 6, 29)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2023, 6, 30)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2024,
        vec![
            (NaiveDate::from_ymd_res(2024, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2024, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2024, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2024, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2024, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2024, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2024, 10, 15)?, "عيد الجلاء"),
            (NaiveDate::from_ymd_res(2024, 12, 17)?, "عيد الثورة"),
            (
                NaiveDate::from_ymd_res(2024, 7, 7)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2024, 9, 15)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2024, 4, 10)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2024, 4, 11)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2024, 4, 12)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2024, 6, 15)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2024, 6, 16)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2024, 6, 17)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2024, 6, 18)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2025,
        vec![
            (NaiveDate::from_ymd_res(2025, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2025, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2025, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2025, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2025, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2025, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2025, 10, 15)?, "عيد الجلاء"),
            (NaiveDate::from_ymd_res(2025, 12, 17)?, "عيد الثورة"),
            (
                NaiveDate::from_ymd_res(2025, 6, 26)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2025, 9, 4)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2025, 3, 30)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2025, 3, 31)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2025, 4, 1)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2025, 6, 5)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2025, 6, 6)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2025, 6, 7)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2025, 6, 8)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2026,
        vec![
            (NaiveDate::from_ymd_res(2026, 1, 1)?, "رأس السنة الميلادية"),
            (
                NaiveDate::from_ymd_res(2026, 3, 20)?,
                "عيد الاستقلال; عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2026, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2026, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2026, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2026, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2026, 10, 15)?, "عيد الجلاء"),
            (NaiveDate::from_ymd_res(2026, 12, 17)?, "عيد الثورة"),
            (
                NaiveDate::from_ymd_res(2026, 6, 16)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2026, 8, 25)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2026, 3, 21)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2026, 3, 22)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2026, 5, 26)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2026, 5, 27)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2026, 5, 28)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2026, 5, 29)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2027,
        vec![
            (NaiveDate::from_ymd_res(2027, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2027, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2027, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2027, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2027, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2027, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2027, 10, 15)?, "عيد الجلاء"),
            (NaiveDate::from_ymd_res(2027, 12, 17)?, "عيد الثورة"),
            (
                NaiveDate::from_ymd_res(2027, 6, 6)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2027, 8, 14)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2027, 3, 9)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2027, 3, 10)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2027, 3, 11)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2027, 5, 15)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2027, 5, 16)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2027, 5, 17)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2027, 5, 18)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2028,
        vec![
            (NaiveDate::from_ymd_res(2028, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2028, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2028, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2028, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2028, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2028, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2028, 10, 15)?, "عيد الجلاء"),
            (NaiveDate::from_ymd_res(2028, 12, 17)?, "عيد الثورة"),
            (
                NaiveDate::from_ymd_res(2028, 5, 25)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2028, 8, 3)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2028, 2, 26)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2028, 2, 27)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2028, 2, 28)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2028, 5, 4)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2028, 5, 5)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2028, 5, 6)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2028, 5, 7)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2029,
        vec![
            (NaiveDate::from_ymd_res(2029, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2029, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2029, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2029, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2029, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2029, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2029, 10, 15)?, "عيد الجلاء"),
            (NaiveDate::from_ymd_res(2029, 12, 17)?, "عيد الثورة"),
            (
                NaiveDate::from_ymd_res(2029, 5, 14)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2029, 7, 24)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2029, 2, 14)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2029, 2, 15)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2029, 2, 16)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2029, 4, 23)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2029, 4, 24)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2029, 4, 25)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2029, 4, 26)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    build_year(
        years,
        2030,
        vec![
            (NaiveDate::from_ymd_res(2030, 1, 1)?, "رأس السنة الميلادية"),
            (NaiveDate::from_ymd_res(2030, 3, 20)?, "عيد الاستقلال"),
            (NaiveDate::from_ymd_res(2030, 4, 9)?, "عيد الشهداء"),
            (NaiveDate::from_ymd_res(2030, 5, 1)?, "عيد العمال"),
            (NaiveDate::from_ymd_res(2030, 7, 25)?, "عيد الجمهورية"),
            (NaiveDate::from_ymd_res(2030, 8, 13)?, "عيد المرأة"),
            (NaiveDate::from_ymd_res(2030, 10, 15)?, "عيد الجلاء"),
            (NaiveDate::from_ymd_res(2030, 12, 17)?, "عيد الثورة"),
            (
                NaiveDate::from_ymd_res(2030, 5, 3)?,
                "رأس السنة الهجرية (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2030, 7, 13)?,
                "عيد المولد النبوي (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2030, 2, 4)?, "عيد الفطر (تقديري)"),
            (
                NaiveDate::from_ymd_res(2030, 2, 5)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2030, 2, 6)?,
                "عطلة عيد الفطر (تقديري)",
            ),
            (NaiveDate::from_ymd_res(2030, 4, 12)?, "يوم عرفة (تقديري)"),
            (NaiveDate::from_ymd_res(2030, 4, 13)?, "عيد الأضحى (تقديري)"),
            (
                NaiveDate::from_ymd_res(2030, 4, 14)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
            (
                NaiveDate::from_ymd_res(2030, 4, 15)?,
                "عطلة عيد الأضحى (تقديري)",
            ),
        ],
        &mut map,
        Country::TN,
        "Tunisia",
    );

    Ok(map)
}
