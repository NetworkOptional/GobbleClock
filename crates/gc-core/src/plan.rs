use jiff::civil::{Date, DateTime};
use jiff::{SignedDuration, Span};
use serde::{Deserialize, Serialize};

use crate::{f_to_c, format_duration, format_time};

/// Heaviest turkey the method's author recommends for the 250°F slow cook.
pub const MAX_RECOMMENDED_LB: f64 = 20.0;
pub const MAX_WEIGHT_LB: f64 = 40.0;
pub const BREAST_DONE_F: u32 = 170;
pub const THIGH_DONE_F: u32 = 180;
/// A turkey breast gets an extra check this long before it is due out.
pub const BREAST_EARLY_CHECK_MINUTES: u32 = 30;
/// The center of the stuffing must reach this, wherever it cooks.
pub const STUFFING_DONE_F: u32 = 165;
/// USDA: cook stuffing, and a stuffed turkey, in an oven set no lower than this.
pub const USDA_MIN_OVEN_F: u32 = 325;
/// Time allowed for the oven to heat from the slow cook up to the stuffing temperature.
pub const STUFFING_HEAT_MINUTES: u32 = 15;
/// USDA: let a stuffed turkey stand this long before taking the stuffing out.
pub const USDA_STAND_MINUTES: u32 = 20;
/// USDA's roasting times for a stuffed whole turkey at 325°F: pounds up to, shortest and
/// longest minutes. The table starts at 8 pounds.
pub const USDA_STUFFED_TABLE: [(f64, u32, u32); 5] =
    [(12.0, 180, 210), (14.0, 210, 240), (18.0, 240, 255), (20.0, 255, 285), (24.0, 285, 315)];
pub const USDA_STUFFED_MIN_LB: f64 = 8.0;
/// USDA's time for a stuffed turkey breast: pounds from, pounds to, shortest and longest minutes.
pub const USDA_STUFFED_BREAST: (f64, f64, u32, u32) = (6.0, 8.0, 150, 210);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CoverMode {
    /// Cover 15 minutes after turning the oven down, uncover for the last 20 minutes.
    #[default]
    CoverThenBrown,
    /// Cover 15 minutes after turning the oven down and leave it covered.
    Covered,
    /// Never covered. Darker, crisper skin.
    Uncovered,
}

impl CoverMode {
    pub const ALL: [CoverMode; 3] = [CoverMode::CoverThenBrown, CoverMode::Covered, CoverMode::Uncovered];

    pub fn key(self) -> &'static str {
        match self {
            CoverMode::CoverThenBrown => "cover_then_brown",
            CoverMode::Covered => "covered",
            CoverMode::Uncovered => "uncovered",
        }
    }

    pub fn from_key(key: &str) -> CoverMode {
        CoverMode::ALL.into_iter().find(|m| m.key() == key).unwrap_or_default()
    }

    pub fn label(self) -> &'static str {
        match self {
            CoverMode::CoverThenBrown => "Cover, then uncover to brown",
            CoverMode::Covered => "Covered the whole time",
            CoverMode::Uncovered => "Uncovered the whole time",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TempUnit {
    #[default]
    F,
    C,
}

impl TempUnit {
    pub fn show(self, f: u32) -> String {
        match self {
            TempUnit::F => format!("{f}°F"),
            TempUnit::C => format!("{}°C", f_to_c(f)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WeightUnit {
    #[default]
    Lb,
    Kg,
}

/// Whether there is stuffing and where it cooks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Stuffing {
    #[default]
    None,
    /// In its own dish, baked after the turkey comes out, while it rests.
    Dish,
    /// Inside the turkey, with USDA's stuffed turkey method instead of the recipe.
    Inside,
}

impl Stuffing {
    pub const ALL: [Stuffing; 3] = [Stuffing::None, Stuffing::Dish, Stuffing::Inside];

    pub fn key(self) -> &'static str {
        match self {
            Stuffing::None => "none",
            Stuffing::Dish => "dish",
            Stuffing::Inside => "inside",
        }
    }

    pub fn from_key(key: &str) -> Stuffing {
        Stuffing::ALL.into_iter().find(|m| m.key() == key).unwrap_or_default()
    }

    pub fn label(self) -> &'static str {
        match self {
            Stuffing::None => "No stuffing",
            Stuffing::Dish => "In a separate dish",
            Stuffing::Inside => "Inside the turkey (USDA)",
        }
    }
}

/// Method timings and app preferences. Defaults follow the website's method
/// and the routine from the original spreadsheet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub warmup_minutes: u32,
    pub prep_minutes: u32,
    pub sear_minutes: u32,
    pub sear_temp_f: u32,
    pub low_temp_f: u32,
    pub minutes_per_pound: u32,
    pub cover_after_minutes: u32,
    pub brown_minutes: u32,
    pub rest_minutes: u32,
    pub buffer_enabled: bool,
    pub buffer_minutes: u32,
    pub stuffing_temp_f: u32,
    pub stuffing_minutes: u32,
    pub cover_mode: CoverMode,
    pub temp_unit: TempUnit,
    pub weight_unit: WeightUnit,
    pub theme: String,
    pub sound: bool,
    pub default_carve_time: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            warmup_minutes: 60,
            prep_minutes: 20,
            sear_minutes: 20,
            sear_temp_f: 475,
            low_temp_f: 250,
            minutes_per_pound: 20,
            cover_after_minutes: 15,
            brown_minutes: 20,
            rest_minutes: 20,
            buffer_enabled: false,
            buffer_minutes: 60,
            stuffing_temp_f: 350,
            stuffing_minutes: 45,
            cover_mode: CoverMode::CoverThenBrown,
            temp_unit: TempUnit::F,
            weight_unit: WeightUnit::Lb,
            theme: "system".into(),
            sound: true,
            default_carve_time: "16:20".into(),
        }
    }
}

impl Settings {
    /// Keeps the app preferences and puts every method timing back to the default.
    pub fn with_default_method(&self) -> Settings {
        Settings {
            cover_mode: self.cover_mode,
            temp_unit: self.temp_unit,
            weight_unit: self.weight_unit,
            theme: self.theme.clone(),
            sound: self.sound,
            default_carve_time: self.default_carve_time.clone(),
            buffer_enabled: self.buffer_enabled,
            ..Settings::default()
        }
    }
}

/// What the cook tells the app: turkey weight in pounds and when to carve.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanInput {
    pub weight_lb: f64,
    pub carve_at: DateTime,
    #[serde(default)]
    pub fresh: bool,
    /// A turkey breast with no legs or wings: there is no thigh to check.
    #[serde(default)]
    pub breast: bool,
    #[serde(default)]
    pub stuffing: Stuffing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepKind {
    Warmup,
    Preheat,
    Prep,
    Sear,
    ReduceHeat,
    Cover,
    FreshCheck,
    BreastCheck,
    Uncover,
    Remove,
    Rest,
    Carve,
    Roast,
    StuffingOven,
    StuffingIn,
    StuffingCheck,
    RemoveStuffing,
}

/// Color group for a step: oven work, hands on work, checks and the finish.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Oven,
    Hands,
    Check,
    Done,
}

impl Tone {
    pub fn key(self) -> &'static str {
        match self {
            Tone::Oven => "oven",
            Tone::Hands => "hands",
            Tone::Check => "check",
            Tone::Done => "done",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub kind: StepKind,
    pub at: DateTime,
    pub title: String,
    pub detail: String,
    pub minutes: Option<u32>,
    pub oven_f: Option<u32>,
    pub tone: Tone,
}

/// The end of one pound's worth of 250°F cooking, like the pound column on the sheet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PoundMark {
    pub pound: u32,
    pub starts: DateTime,
    pub ends: DateTime,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ThawPlan {
    pub days_min: u32,
    pub days_max: u32,
    /// Move the turkey to the refrigerator on this day at the latest.
    pub latest: Date,
    pub earliest: Date,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Info,
    Caution,
    Danger,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Notice {
    pub level: Level,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Schedule {
    pub input: PlanInput,
    pub cook_pounds: u32,
    pub low_minutes: u32,
    /// Every minute the turkey is in the oven.
    pub oven_minutes: u32,
    /// From taking the turkey out of the refrigerator to carving.
    pub total_minutes: u32,
    pub steps: Vec<Step>,
    pub pounds: Vec<PoundMark>,
    pub thaw: Option<ThawPlan>,
    pub notices: Vec<Notice>,
}

impl Schedule {
    pub fn starts_at(&self) -> DateTime {
        self.steps.first().map(|s| s.at).unwrap_or(self.input.carve_at)
    }

    pub fn step(&self, kind: StepKind) -> Option<&Step> {
        self.steps.iter().find(|s| s.kind == kind)
    }

    /// Index of the step running at `now`: the last one whose time has come.
    pub fn current_index(&self, now: DateTime) -> Option<usize> {
        self.steps.iter().rposition(|s| s.at <= now)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    Weight,
    Date,
    Stuffed,
    Setting(&'static str),
}

impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlanError::Weight => write!(f, "Enter a turkey weight between 1 and {MAX_WEIGHT_LB:.0} pounds."),
            PlanError::Date => write!(f, "Pick a carving day between {MIN_YEAR} and {MAX_YEAR}."),
            PlanError::Stuffed => write!(
                f,
                "USDA gives stuffed turkey times only for whole turkeys of 8 to 24 pounds and turkey breasts of 6 to 8 pounds. Bake the stuffing in a separate dish instead."
            ),
            PlanError::Setting(what) => write!(f, "The {what} setting is out of range. Use Reset to recipe in Settings."),
        }
    }
}

impl std::error::Error for PlanError {}

/// Pounds used for timing: under half a pound rounds down, half a pound or more rounds up.
pub fn cook_pounds(weight_lb: f64) -> u32 {
    // Hundredths first, so 12.4999999 typed as 12.5 still rounds up.
    let hundredths = (weight_lb * 100.0).round() as i64;
    (((hundredths + 50) / 100).max(1)) as u32
}

/// The website's refrigerator thaw table: pounds from, pounds to, days from, days to.
pub const THAW_TABLE: [(u32, u32, u32, u32); 4] = [(8, 12, 2, 3), (13, 16, 3, 4), (17, 20, 4, 5), (21, 24, 5, 6)];
/// A refrigerator for thawing should hold this temperature or colder.
pub const FRIDGE_MAX_F: u32 = 40;

/// Days to thaw in the refrigerator, from the website's table. Above 24 pounds it
/// continues at about one day per 4 pounds.
pub fn thaw_days(weight_lb: f64) -> (u32, u32) {
    match weight_lb {
        w if w <= 12.0 => (2, 3),
        w if w <= 16.0 => (3, 4),
        w if w <= 20.0 => (4, 5),
        w if w <= 24.0 => (5, 6),
        w => {
            let max = (w / 4.0).ceil() as u32;
            (max - 1, max)
        }
    }
}

fn minutes(m: u32) -> SignedDuration {
    SignedDuration::from_mins(m as i64)
}

/// Where to check and what it should read. A breast only has the breast to check.
pub fn doneness(t: TempUnit, breast: bool) -> String {
    if breast {
        format!("{} in the thickest part of the breast, not touching the bone", t.show(BREAST_DONE_F))
    } else {
        format!("{} in the breast and {} in the thigh", t.show(BREAST_DONE_F), t.show(THIGH_DONE_F))
    }
}

/// The reminder that goes on every schedule, printout and export.
pub fn thermometer_note(t: TempUnit, breast: bool, stuffing: Stuffing) -> String {
    let stuffed = if stuffing == Stuffing::None {
        String::new()
    } else {
        format!(" The stuffing must read {} in the center.", t.show(STUFFING_DONE_F))
    };
    format!(
        "Always check the turkey with a meat thermometer before serving: {}.{stuffed} Timing is a guide. The thermometer is the final word.",
        doneness(t, breast)
    )
}

/// USDA's shortest and longest minutes at 325°F for a stuffed turkey, or None when its
/// table has no time for this weight.
pub fn usda_stuffed_minutes(weight_lb: f64, breast: bool) -> Option<(u32, u32)> {
    if breast {
        let (from, to, short, long) = USDA_STUFFED_BREAST;
        return (from..=to).contains(&weight_lb).then_some((short, long));
    }
    if weight_lb < USDA_STUFFED_MIN_LB {
        return None;
    }
    USDA_STUFFED_TABLE.iter().find(|(to, _, _)| weight_lb <= *to).map(|&(_, short, long)| (short, long))
}

pub const MIN_YEAR: i32 = 2000;
pub const MAX_YEAR: i32 = 2200;
/// The longest any single timed step may be set to, in minutes.
pub const MAX_STEP_MINUTES: u32 = 600;

/// Rejects settings that could not come from the Settings screen, such as a hand edited file.
fn check_settings(s: &Settings) -> Result<(), PlanError> {
    let steps = [
        (s.warmup_minutes, "out of the refrigerator"),
        (s.prep_minutes, "prep"),
        (s.sear_minutes, "hot start"),
        (s.cover_after_minutes, "cover after"),
        (s.brown_minutes, "browning"),
        (s.rest_minutes, "rest"),
        (s.buffer_minutes, "wiggle room"),
        (s.stuffing_minutes, "stuffing bake time"),
    ];
    if let Some((_, what)) = steps.iter().find(|(m, _)| *m > MAX_STEP_MINUTES) {
        return Err(PlanError::Setting(what));
    }
    if !(1..=60).contains(&s.minutes_per_pound) {
        return Err(PlanError::Setting("minutes per pound"));
    }
    if !(300..=550).contains(&s.sear_temp_f) {
        return Err(PlanError::Setting("hot start temperature"));
    }
    if !(150..=400).contains(&s.low_temp_f) {
        return Err(PlanError::Setting("slow cook temperature"));
    }
    if !(USDA_MIN_OVEN_F..=450).contains(&s.stuffing_temp_f) {
        return Err(PlanError::Setting("stuffing oven temperature"));
    }
    if s.stuffing_minutes == 0 {
        return Err(PlanError::Setting("stuffing bake time"));
    }
    Ok(())
}

pub fn build(input: &PlanInput, s: &Settings) -> Result<Schedule, PlanError> {
    if !input.weight_lb.is_finite() || input.weight_lb < 1.0 || input.weight_lb > MAX_WEIGHT_LB {
        return Err(PlanError::Weight);
    }
    if !(MIN_YEAR..=MAX_YEAR).contains(&i32::from(input.carve_at.year())) {
        return Err(PlanError::Date);
    }
    check_settings(s)?;
    if input.stuffing == Stuffing::Inside {
        return build_stuffed(input, s);
    }
    let t = s.temp_unit;
    let pounds = cook_pounds(input.weight_lb);
    let low_minutes = pounds * s.minutes_per_pound;
    let buffer = if s.buffer_enabled { s.buffer_minutes } else { 0 };

    let carve = input.carve_at;
    let ready = carve - minutes(buffer);
    let dish = input.stuffing == Stuffing::Dish;
    let rest = if dish { s.rest_minutes.max(STUFFING_HEAT_MINUTES + s.stuffing_minutes) } else { s.rest_minutes };
    let remove = ready - minutes(rest);
    let low_start = remove - minutes(low_minutes);
    let sear_start = low_start - minutes(s.sear_minutes);
    let prep_start = sear_start - minutes(s.prep_minutes);
    let warmup_start = prep_start - minutes(s.warmup_minutes);

    let mut steps = vec![
        Step {
            kind: StepKind::Warmup,
            at: warmup_start,
            title: "Take the turkey out of the refrigerator".into(),
            detail: if input.breast {
                "Let it warm toward room temperature. A cold turkey is the top reason it is not done on time. Remove any gravy packet.".into()
            } else {
                "Let it warm toward room temperature. A cold turkey is the top reason it is not done on time. Remove the neck and giblets.".into()
            },
            minutes: Some(s.warmup_minutes),
            oven_f: None,
            tone: Tone::Hands,
        },
        Step {
            kind: StepKind::Preheat,
            at: prep_start,
            title: format!("Set the rack and preheat the oven to {}", t.show(s.sear_temp_f)),
            detail: "Middle rack for most birds, one level lower for anything over 20 pounds. Check that the pan fits, with the lid if you cover it.".into(),
            minutes: None,
            oven_f: Some(s.sear_temp_f),
            tone: Tone::Oven,
        },
        Step {
            kind: StepKind::Prep,
            at: prep_start,
            title: "Prep the turkey".into(),
            detail: "Rub melted butter (rosemary and thyme optional) under the breast skin, not on top. Lightly salt and pepper the outside. No stuffing inside.".into(),
            minutes: Some(s.prep_minutes),
            oven_f: None,
            tone: Tone::Hands,
        },
        Step {
            kind: StepKind::Sear,
            at: sear_start,
            title: format!("Turkey in the oven, uncovered, at {}", t.show(s.sear_temp_f)),
            detail: "Close the door. From here on, do not open it until the time is up.".into(),
            minutes: Some(s.sear_minutes),
            oven_f: Some(s.sear_temp_f),
            tone: Tone::Oven,
        },
        Step {
            kind: StepKind::ReduceHeat,
            at: low_start,
            title: format!("Turn the oven down to {}", t.show(s.low_temp_f)),
            detail: format!(
                "Leave the turkey in and the door closed. The {} at {} starts now, not when the oven cools.",
                format_duration(low_minutes as i64),
                t.show(s.low_temp_f)
            ),
            minutes: Some(low_minutes),
            oven_f: Some(s.low_temp_f),
            tone: Tone::Oven,
        },
    ];

    let cover_at = low_start + minutes(s.cover_after_minutes);
    let covers = s.cover_mode != CoverMode::Uncovered && s.cover_after_minutes < low_minutes;
    if covers {
        steps.push(Step {
            kind: StepKind::Cover,
            at: cover_at,
            title: "Put the lid on the roasting pan".into(),
            detail: "Be quick so the oven keeps its heat. Foil works too.".into(),
            minutes: None,
            oven_f: Some(s.low_temp_f),
            tone: Tone::Hands,
        });
    }

    if input.fresh {
        let at = low_start + minutes(low_minutes * 2 / 3);
        steps.push(Step {
            kind: StepKind::FreshCheck,
            at,
            title: "Fresh turkey: check the temperature early".into(),
            detail: format!(
                "Fresh, never frozen turkeys can cook faster. If it reads {}, take it out and keep it warm.",
                doneness(t, input.breast)
            ),
            minutes: None,
            oven_f: Some(s.low_temp_f),
            tone: Tone::Check,
        });
    }

    let breast_check = remove - minutes(BREAST_EARLY_CHECK_MINUTES);
    if input.breast && breast_check > low_start {
        steps.push(Step {
            kind: StepKind::BreastCheck,
            at: breast_check,
            title: "Turkey breast: check the temperature early".into(),
            detail: format!(
                "With no legs or wings it can finish sooner. Open the door only long enough to check. If it reads {}, take it out and start the rest.",
                doneness(t, true)
            ),
            minutes: None,
            oven_f: Some(s.low_temp_f),
            tone: Tone::Check,
        });
    }

    let uncover_at = remove - minutes(s.brown_minutes);
    if covers && s.cover_mode == CoverMode::CoverThenBrown && uncover_at > cover_at {
        steps.push(Step {
            kind: StepKind::Uncover,
            at: uncover_at,
            title: "Take the lid off to brown the skin".into(),
            detail: format!("The last {} uncovered crisps the skin.", format_duration(s.brown_minutes as i64)),
            minutes: Some(s.brown_minutes),
            oven_f: Some(s.low_temp_f),
            tone: Tone::Hands,
        });
    }

    steps.push(Step {
        kind: StepKind::Remove,
        at: remove,
        title: "Take the turkey out and check the temperature".into(),
        detail: format!(
            "Use a meat thermometer: {}. If it is not there yet, put it back in and check again in 20 minutes.",
            doneness(t, input.breast)
        ),
        minutes: None,
        oven_f: None,
        tone: Tone::Check,
    });
    let longer_rest = rest > s.rest_minutes;
    steps.push(Step {
        kind: StepKind::Rest,
        at: remove,
        title: if longer_rest { "Let it rest while the stuffing bakes".into() } else { "Let it rest uncovered".into() },
        detail: if longer_rest {
            "Resting lets the juices settle so it stays moist and carves cleanly. Tent it loosely with foil to keep it warm during the longer rest.".into()
        } else {
            "Resting lets the juices settle so it stays moist and carves cleanly.".into()
        },
        minutes: Some(rest),
        oven_f: None,
        tone: Tone::Done,
    });
    if dish {
        let bake_at = remove + minutes(STUFFING_HEAT_MINUTES);
        steps.push(Step {
            kind: StepKind::StuffingOven,
            at: remove,
            title: format!("Turn the oven up to {} for the stuffing", t.show(s.stuffing_temp_f)),
            detail: format!(
                "USDA says to bake stuffing in an oven set no lower than {}. Gobble Clock allows {} for the oven to heat.",
                t.show(USDA_MIN_OVEN_F),
                format_duration(STUFFING_HEAT_MINUTES as i64)
            ),
            minutes: Some(STUFFING_HEAT_MINUTES),
            oven_f: Some(s.stuffing_temp_f),
            tone: Tone::Oven,
        });
        steps.push(Step {
            kind: StepKind::StuffingIn,
            at: bake_at,
            title: "Mix the stuffing and put it in the oven".into(),
            detail: "Keep the wet and dry ingredients apart until now. Mix them, spread the stuffing in its dish and bake it right away: covered, then uncovered for the last 10 minutes, or as your recipe says.".into(),
            minutes: Some(s.stuffing_minutes),
            oven_f: Some(s.stuffing_temp_f),
            tone: Tone::Hands,
        });
        steps.push(Step {
            kind: StepKind::StuffingCheck,
            at: bake_at + minutes(s.stuffing_minutes),
            title: "Check the stuffing temperature".into(),
            detail: format!(
                "The center of the stuffing must read {}. If it is not there yet, bake it longer and check again in 10 minutes.",
                t.show(STUFFING_DONE_F)
            ),
            minutes: None,
            oven_f: None,
            tone: Tone::Check,
        });
    }
    steps.push(carve_step(carve, buffer));
    steps.sort_by_key(|s| s.at);

    let pound_marks = (0..pounds)
        .map(|i| PoundMark {
            pound: i + 1,
            starts: low_start + minutes(i * s.minutes_per_pound),
            ends: low_start + minutes((i + 1) * s.minutes_per_pound),
        })
        .collect();

    let thaw = thaw_plan(input, warmup_start.date());

    let mut notices = Vec::new();
    if input.weight_lb > MAX_RECOMMENDED_LB {
        notices.push(Notice {
            level: Level::Danger,
            text: format!(
                "The website recommends this slow cook method only for turkeys of {MAX_RECOMMENDED_LB:.0} pounds or less. Consider a higher oven temperature for this bird."
            ),
        });
    }
    if input.breast {
        notices.push(Notice {
            level: Level::Info,
            text: format!(
                "Turkey breast only: same method and times, but there is no thigh to check. Check the breast {BREAST_EARLY_CHECK_MINUTES} minutes early because it can finish sooner."
            ),
        });
    }
    let rounded = (input.weight_lb - pounds as f64).abs() > 0.001;
    if rounded {
        notices.push(Notice {
            level: Level::Info,
            text: format!("{} lb is timed as {pounds} lb. Under half a pound rounds down, half a pound or more rounds up.", trim(input.weight_lb)),
        });
    }
    if longer_rest {
        notices.push(Notice {
            level: Level::Info,
            text: format!(
                "Stuffing in a separate dish: it bakes at {} after the turkey comes out, so the turkey rests {} instead of {}.",
                t.show(s.stuffing_temp_f),
                format_duration(rest as i64),
                format_duration(s.rest_minutes as i64)
            ),
        });
    }
    notices.extend(timing_notices(buffer, warmup_start));

    Ok(Schedule {
        input: input.clone(),
        cook_pounds: pounds,
        low_minutes,
        oven_minutes: s.sear_minutes + low_minutes,
        total_minutes: carve.duration_since(warmup_start).as_mins() as u32,
        steps,
        pounds: pound_marks,
        thaw,
        notices,
    })
}

fn carve_step(carve: DateTime, buffer: u32) -> Step {
    Step {
        kind: StepKind::Carve,
        at: carve,
        title: "Carve and eat".into(),
        detail: if buffer > 0 {
            format!("The turkey was ready {} early. Keep it tented with foil until now.", format_duration(buffer as i64))
        } else {
            "Happy Thanksgiving!".into()
        },
        minutes: None,
        oven_f: None,
        tone: Tone::Done,
    }
}

/// When to move a frozen turkey to the refrigerator, counted back from the day it comes out.
fn thaw_plan(input: &PlanInput, day: Date) -> Option<ThawPlan> {
    (!input.fresh).then(|| {
        let (days_min, days_max) = thaw_days(input.weight_lb);
        ThawPlan {
            days_min,
            days_max,
            latest: day - Span::new().days(days_max as i64),
            earliest: day - Span::new().days(days_max as i64 + 1),
        }
    })
}

fn timing_notices(buffer: u32, start: DateTime) -> Vec<Notice> {
    let mut notices = Vec::new();
    if buffer > 0 {
        notices.push(Notice {
            level: Level::Info,
            text: format!("Wiggle room is on: the turkey is planned to be ready {} before you carve.", format_duration(buffer as i64)),
        });
    }
    if start.time() < jiff::civil::time(6, 0, 0, 0) {
        notices.push(Notice {
            level: Level::Caution,
            text: format!("An early start: the turkey comes out of the refrigerator at {}.", format_time(start)),
        });
    }
    notices
}

/// USDA's method for a stuffed turkey. It replaces the recipe: the oven stays at 325°F the
/// whole time, and the times come from USDA's stuffed turkey table.
fn build_stuffed(input: &PlanInput, s: &Settings) -> Result<Schedule, PlanError> {
    let t = s.temp_unit;
    let (short, long) = usda_stuffed_minutes(input.weight_lb, input.breast).ok_or(PlanError::Stuffed)?;
    let oven = USDA_MIN_OVEN_F;
    let buffer = if s.buffer_enabled { s.buffer_minutes } else { 0 };
    let rest = s.rest_minutes.max(USDA_STAND_MINUTES);
    let carve = input.carve_at;
    let remove = carve - minutes(buffer) - minutes(rest);
    let roast_start = remove - minutes(long);
    let prep_start = roast_start - minutes(s.prep_minutes);
    let both = format!("turkey {}, stuffing {} in the center", doneness(t, input.breast), t.show(STUFFING_DONE_F));
    let cups = (input.weight_lb * 0.75).round().max(1.0);
    let bird = if input.breast { "turkey breast" } else { "turkey" };

    let mut steps = vec![
        Step {
            kind: StepKind::Preheat,
            at: prep_start,
            title: format!("Set the rack and preheat the oven to {}", t.show(oven)),
            detail: "USDA's stuffed turkey method keeps the oven at this temperature the whole time. There is no hot start and no slow cook.".into(),
            minutes: None,
            oven_f: Some(oven),
            tone: Tone::Oven,
        },
        Step {
            kind: StepKind::Prep,
            at: prep_start,
            title: "Take the turkey out of the refrigerator and stuff it".into(),
            detail: format!(
                "{} Mix the wet and dry stuffing ingredients only now. Stuff it loosely, about 3/4 cup per pound ({} cups for this {bird}), and put it in the oven right away.",
                if input.breast { "Remove any gravy packet." } else { "Remove the neck and giblets." },
                trim(cups)
            ),
            minutes: Some(s.prep_minutes),
            oven_f: None,
            tone: Tone::Hands,
        },
        Step {
            kind: StepKind::Roast,
            at: roast_start,
            title: format!("Turkey in the oven at {}", t.show(oven)),
            detail: format!(
                "USDA's time for this stuffed {bird} is {} to {}. Gobble Clock plans for the longer time and checks at the shorter one.",
                format_duration(short as i64),
                format_duration(long as i64)
            ),
            minutes: Some(long),
            oven_f: Some(oven),
            tone: Tone::Oven,
        },
        Step {
            kind: StepKind::StuffingCheck,
            at: roast_start + minutes(short),
            title: "Check the turkey and the stuffing early".into(),
            detail: format!("Open the door only long enough to check: {both}. If both are there, take it out and start the stand time."),
            minutes: None,
            oven_f: Some(oven),
            tone: Tone::Check,
        },
        Step {
            kind: StepKind::Remove,
            at: remove,
            title: "Take the turkey out and check both temperatures".into(),
            detail: format!("Use a meat thermometer: {both}. If either is not there yet, put it back in and check again in 20 minutes."),
            minutes: None,
            oven_f: None,
            tone: Tone::Check,
        },
        Step {
            kind: StepKind::Rest,
            at: remove,
            title: "Let it stand with the stuffing inside".into(),
            detail: format!(
                "USDA says to let a stuffed turkey stand {} before you take out the stuffing and carve.",
                format_duration(USDA_STAND_MINUTES as i64)
            ),
            minutes: Some(rest),
            oven_f: None,
            tone: Tone::Done,
        },
        Step {
            kind: StepKind::RemoveStuffing,
            at: remove + minutes(USDA_STAND_MINUTES),
            title: "Take all the stuffing out of the turkey".into(),
            detail: "Spoon all of it into a serving dish before you carve.".into(),
            minutes: None,
            oven_f: None,
            tone: Tone::Hands,
        },
        carve_step(carve, buffer),
    ];
    steps.sort_by_key(|s| s.at);

    let mut notices = vec![
        Notice {
            level: Level::Danger,
            text: "USDA: \"For optimum safety, stuffing a turkey is not recommended.\" Stuffing in a separate dish is the safer choice.".into(),
        },
        Notice {
            level: Level::Caution,
            text: format!(
                "This plan uses USDA's stuffed turkey times at {}, not the recipe's slow cook. The recipe's times are only for turkeys without stuffing.",
                t.show(oven)
            ),
        },
    ];
    notices.extend(timing_notices(buffer, prep_start));

    Ok(Schedule {
        input: input.clone(),
        cook_pounds: cook_pounds(input.weight_lb),
        low_minutes: 0,
        oven_minutes: long,
        total_minutes: carve.duration_since(prep_start).as_mins() as u32,
        steps,
        pounds: Vec::new(),
        thaw: thaw_plan(input, prep_start.date()),
        notices,
    })
}

/// "12.14", "15.5", "11".
pub fn trim(n: f64) -> String {
    let s = format!("{n:.2}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(y: i16, mo: i8, d: i8, h: i8, mi: i8) -> DateTime {
        jiff::civil::date(y, mo, d).at(h, mi, 0, 0)
    }

    fn plan(weight: f64) -> Schedule {
        let input = PlanInput { weight_lb: weight, carve_at: at(2025, 11, 27, 16, 20), fresh: false, breast: false, stuffing: Stuffing::None };
        build(&input, &Settings::default()).unwrap()
    }

    fn time_of(s: &Schedule, kind: StepKind) -> DateTime {
        s.step(kind).unwrap().at
    }

    #[test]
    fn rounding_rule() {
        assert_eq!(cook_pounds(11.0), 11);
        assert_eq!(cook_pounds(12.14), 12);
        assert_eq!(cook_pounds(13.23), 13);
        assert_eq!(cook_pounds(12.49), 12);
        assert_eq!(cook_pounds(12.5), 13);
        assert_eq!(cook_pounds(15.5), 16);
        assert_eq!(cook_pounds(15.51), 16);
        assert_eq!(cook_pounds(1.2), 1);
    }

    #[test]
    fn matches_2020_sheet() {
        // 11 lb: in at 12:00, down to 250 at 12:20, lid 12:35, uncover 3:40, out 4:00, carve 4:20.
        let s = plan(11.0);
        assert_eq!(time_of(&s, StepKind::Sear), at(2025, 11, 27, 12, 0));
        assert_eq!(time_of(&s, StepKind::ReduceHeat), at(2025, 11, 27, 12, 20));
        assert_eq!(time_of(&s, StepKind::Cover), at(2025, 11, 27, 12, 35));
        assert_eq!(time_of(&s, StepKind::Uncover), at(2025, 11, 27, 15, 40));
        assert_eq!(time_of(&s, StepKind::Remove), at(2025, 11, 27, 16, 0));
        assert_eq!(time_of(&s, StepKind::Carve), at(2025, 11, 27, 16, 20));
        assert_eq!(time_of(&s, StepKind::Preheat), at(2025, 11, 27, 11, 40));
        assert_eq!(time_of(&s, StepKind::Warmup), at(2025, 11, 27, 10, 40));
        assert_eq!(s.pounds.len(), 11);
        assert_eq!(s.pounds[0].starts, at(2025, 11, 27, 12, 20));
        assert_eq!(s.pounds[10].ends, at(2025, 11, 27, 16, 0));
    }

    #[test]
    fn matches_2024_sheet() {
        // 12.14 lb times as 12 lb: down to 250 at 12:00.
        let s = plan(12.14);
        assert_eq!(s.cook_pounds, 12);
        assert_eq!(time_of(&s, StepKind::ReduceHeat), at(2025, 11, 27, 12, 0));
        assert_eq!(time_of(&s, StepKind::Sear), at(2025, 11, 27, 11, 40));
    }

    #[test]
    fn fixes_2021_sheet() {
        // 15.5 lb times as 16 lb: 5 h 20 min at 250, in at 10:20.
        let s = plan(15.5);
        assert_eq!(s.low_minutes, 320);
        assert_eq!(time_of(&s, StepKind::ReduceHeat), at(2025, 11, 27, 10, 40));
        assert_eq!(time_of(&s, StepKind::Sear), at(2025, 11, 27, 10, 20));
    }

    #[test]
    fn buffer_shifts_everything() {
        let input = PlanInput { weight_lb: 13.23, carve_at: at(2025, 11, 27, 16, 20), fresh: false, breast: false, stuffing: Stuffing::None };
        let settings = Settings { buffer_enabled: true, ..Settings::default() };
        let s = build(&input, &settings).unwrap();
        assert_eq!(time_of(&s, StepKind::Remove), at(2025, 11, 27, 15, 0));
        assert_eq!(time_of(&s, StepKind::Carve), at(2025, 11, 27, 16, 20));
    }

    #[test]
    fn cover_modes() {
        let input = PlanInput { weight_lb: 12.0, carve_at: at(2025, 11, 27, 16, 20), fresh: false, breast: false, stuffing: Stuffing::None };
        let uncovered = build(&input, &Settings { cover_mode: CoverMode::Uncovered, ..Settings::default() }).unwrap();
        assert!(uncovered.step(StepKind::Cover).is_none());
        assert!(uncovered.step(StepKind::Uncover).is_none());
        let covered = build(&input, &Settings { cover_mode: CoverMode::Covered, ..Settings::default() }).unwrap();
        assert!(covered.step(StepKind::Cover).is_some());
        assert!(covered.step(StepKind::Uncover).is_none());
    }

    #[test]
    fn fresh_turkey_gets_early_check_and_no_thaw() {
        let input = PlanInput { weight_lb: 12.0, carve_at: at(2025, 11, 27, 16, 20), fresh: true, breast: false, stuffing: Stuffing::None };
        let s = build(&input, &Settings::default()).unwrap();
        // Two thirds of 240 minutes after 12:00.
        assert_eq!(time_of(&s, StepKind::FreshCheck), at(2025, 11, 27, 14, 40));
        assert!(s.thaw.is_none());
    }

    #[test]
    fn rejects_out_of_range_settings_and_dates() {
        let input = PlanInput { weight_lb: 13.0, carve_at: at(2025, 11, 27, 16, 20), fresh: false, breast: false, stuffing: Stuffing::None };
        let huge = Settings { minutes_per_pound: u32::MAX, ..Settings::default() };
        assert_eq!(build(&input, &huge).unwrap_err(), PlanError::Setting("minutes per pound"));
        let long_rest = Settings { rest_minutes: MAX_STEP_MINUTES + 1, ..Settings::default() };
        assert_eq!(build(&input, &long_rest).unwrap_err(), PlanError::Setting("rest"));
        let cold = Settings { low_temp_f: 100, ..Settings::default() };
        assert!(build(&input, &cold).is_err());
        let far = PlanInput { carve_at: at(9999, 11, 27, 16, 20), ..input.clone() };
        assert_eq!(build(&far, &Settings::default()).unwrap_err(), PlanError::Date);
        assert!(build(&input, &Settings::default()).is_ok());
    }

    #[test]
    fn breast_only_checks_early_and_has_no_thigh() {
        let input = PlanInput { weight_lb: 7.35, carve_at: at(2025, 11, 27, 16, 20), fresh: false, breast: true, stuffing: Stuffing::None };
        let s = build(&input, &Settings::default()).unwrap();
        assert_eq!(s.cook_pounds, 7);
        assert_eq!(time_of(&s, StepKind::ReduceHeat), at(2025, 11, 27, 13, 40));
        assert_eq!(time_of(&s, StepKind::BreastCheck), at(2025, 11, 27, 15, 30));
        assert_eq!(time_of(&s, StepKind::Remove), at(2025, 11, 27, 16, 0));
        assert!(s.steps.iter().all(|st| !st.detail.contains("thigh")));
        assert!(thermometer_note(TempUnit::F, true, Stuffing::None).contains("170°F in the thickest part of the breast"));
        assert!(thermometer_note(TempUnit::F, false, Stuffing::None).contains("180°F in the thigh"));
        let whole = plan(7.35);
        assert!(whole.step(StepKind::BreastCheck).is_none());
    }

    #[test]
    fn thaw_table() {
        assert_eq!(thaw_days(12.0), (2, 3));
        assert_eq!(thaw_days(13.23), (3, 4));
        assert_eq!(thaw_days(16.0), (3, 4));
        assert_eq!(thaw_days(20.0), (4, 5));
        assert_eq!(thaw_days(24.0), (5, 6));
        assert_eq!(thaw_days(8.0), (2, 3));
        assert_eq!(thaw_days(28.0), (6, 7));
        let s = plan(13.23);
        let thaw = s.thaw.unwrap();
        assert_eq!(thaw.latest, jiff::civil::date(2025, 11, 23));
    }

    #[test]
    fn warnings() {
        assert!(plan(21.0).notices.iter().any(|n| n.level == Level::Danger));
        assert!(plan(12.0).notices.is_empty());
        assert!(build(
            &PlanInput { weight_lb: 0.0, carve_at: at(2025, 11, 27, 16, 20), fresh: false, breast: false, stuffing: Stuffing::None },
            &Settings::default()
        )
        .is_err());
    }

    fn stuffed(weight: f64, breast: bool, stuffing: Stuffing) -> Result<Schedule, PlanError> {
        let input = PlanInput { weight_lb: weight, carve_at: at(2025, 11, 27, 16, 20), fresh: false, breast, stuffing };
        build(&input, &Settings::default())
    }

    #[test]
    fn stuffing_in_a_dish_bakes_while_the_turkey_rests() {
        // 11 lb: 15 minutes to heat and 45 to bake, so the turkey rests 60 minutes instead of 20.
        let s = stuffed(11.0, false, Stuffing::Dish).unwrap();
        assert_eq!(time_of(&s, StepKind::Sear), at(2025, 11, 27, 11, 20));
        assert_eq!(time_of(&s, StepKind::Remove), at(2025, 11, 27, 15, 20));
        assert_eq!(time_of(&s, StepKind::StuffingOven), at(2025, 11, 27, 15, 20));
        assert_eq!(time_of(&s, StepKind::StuffingIn), at(2025, 11, 27, 15, 35));
        assert_eq!(time_of(&s, StepKind::StuffingCheck), at(2025, 11, 27, 16, 20));
        assert_eq!(s.step(StepKind::Rest).unwrap().minutes, Some(60));
        assert!(s.step(StepKind::StuffingOven).unwrap().oven_f.unwrap() >= USDA_MIN_OVEN_F);
        assert!(s.steps.windows(2).all(|w| w[0].at <= w[1].at));
        assert_eq!(s.steps.last().unwrap().kind, StepKind::Carve);
        assert!(thermometer_note(TempUnit::F, false, Stuffing::Dish).contains("165°F in the center"));
        assert!(!thermometer_note(TempUnit::F, false, Stuffing::None).contains("stuffing"));
    }

    #[test]
    fn stuffed_turkey_uses_the_usda_times_at_325() {
        // 12 lb stuffed: USDA says 3 to 3 1/2 hours at 325°F.
        let s = stuffed(12.0, false, Stuffing::Inside).unwrap();
        assert_eq!(time_of(&s, StepKind::Preheat), at(2025, 11, 27, 12, 10));
        assert_eq!(time_of(&s, StepKind::Roast), at(2025, 11, 27, 12, 30));
        assert_eq!(time_of(&s, StepKind::StuffingCheck), at(2025, 11, 27, 15, 30));
        assert_eq!(time_of(&s, StepKind::Remove), at(2025, 11, 27, 16, 0));
        assert_eq!(time_of(&s, StepKind::RemoveStuffing), at(2025, 11, 27, 16, 20));
        assert_eq!(s.steps.last().unwrap().kind, StepKind::Carve);
        assert!(s.steps.iter().filter_map(|st| st.oven_f).all(|f| f == USDA_MIN_OVEN_F));
        assert!([StepKind::Warmup, StepKind::Sear, StepKind::ReduceHeat, StepKind::Cover].iter().all(|k| s.step(*k).is_none()));
        assert!(s.pounds.is_empty());
        assert_eq!(s.oven_minutes, 210);
        assert!(s.notices.iter().any(|n| n.level == Level::Danger && n.text.contains("not recommended")));
        assert_eq!(usda_stuffed_minutes(8.0, false), Some((180, 210)));
        assert_eq!(usda_stuffed_minutes(12.5, false), Some((210, 240)));
        assert_eq!(usda_stuffed_minutes(18.0, false), Some((240, 255)));
        assert_eq!(usda_stuffed_minutes(24.0, false), Some((285, 315)));
        assert_eq!(usda_stuffed_minutes(7.0, true), Some((150, 210)));
    }

    #[test]
    fn stuffed_turkey_outside_the_usda_table_is_refused() {
        assert_eq!(stuffed(7.9, false, Stuffing::Inside).unwrap_err(), PlanError::Stuffed);
        assert_eq!(stuffed(24.5, false, Stuffing::Inside).unwrap_err(), PlanError::Stuffed);
        assert_eq!(stuffed(9.0, true, Stuffing::Inside).unwrap_err(), PlanError::Stuffed);
        assert!(stuffed(24.5, false, Stuffing::Dish).is_ok());
    }

    #[test]
    fn stuffing_oven_is_never_below_the_usda_minimum() {
        let input = PlanInput { weight_lb: 12.0, carve_at: at(2025, 11, 27, 16, 20), fresh: false, breast: false, stuffing: Stuffing::Dish };
        let cool = Settings { stuffing_temp_f: 300, ..Settings::default() };
        assert_eq!(build(&input, &cool).unwrap_err(), PlanError::Setting("stuffing oven temperature"));
    }

    #[test]
    fn steps_are_in_order() {
        let s = plan(18.7);
        assert!(s.steps.windows(2).all(|w| w[0].at <= w[1].at));
        assert_eq!(s.steps.first().unwrap().kind, StepKind::Warmup);
        assert_eq!(s.steps.last().unwrap().kind, StepKind::Carve);
    }
}
