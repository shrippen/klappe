//! The reports of the shooting schedule, a column per shooting day: the Day out of Days of the
//! roles, locations or elements (N-24) and the extras of each day (N-25), from the version on
//! view, else the active one; the window and every file name it. A day off or a travel day has
//! no column.
//!
//! ```text
//!             Tag 1  Tag 2  Tag 3          Gruppe  Kopfzahl  Tag 1  Tag 2
//! ANNA        SW     H      WF × ◄ blocked GÄSTE   12        12
//!                                          Summe             12     0
//! ```
//!
//! A scene struck from the book is not shot: it gives no working day and no extras.

use std::collections::{HashMap, HashSet};

use klappe_export::{DayGrid, ReportTable, Theme};
use klappe_model::{
    Blocked, BookState, Character, ElementCategory, RoleSize, Scene, Schedule, ShootDay, FIRST_UNIT,
};
use klappe_planung::{dood_of, shoot_numbers, DayMark, Dood, DoodDay, DoodRow, SceneFacts};

use super::report::table_bytes;
use super::team::fold_name;
use super::Session;
use crate::error::ServiceError;
use crate::scene_location;
use crate::views::ReportTableView;
use crate::{Language, Report, ReportFormat};

/// The sign of a day on which the person or location of a row is blocked (N-51).
const BLOCKED_SIGN: &str = "×";
/// Between two entries of the legend over a sheet.
const LEGEND_SEPARATOR: &str = "  ·  ";
/// Between a table's title and the version of the schedule.
const TITLE_SEPARATOR: &str = " · ";
/// Between the numbers of two units on one date, e.g. `3/4`.
const UNIT_SEPARATOR: &str = "/";
/// The columns after the days of a Day out of Days.
const SUMS: [&str; 5] = [
    "report.firstDay",
    "report.lastDay",
    "report.workDays",
    "report.holdDays",
    "report.totalDays",
];

/// A report by shooting day before it is written.
pub(super) struct DayReport {
    grid: DayGrid,
    /// The version of the schedule it is of, e.g. `Drehplan: B`.
    version: String,
    /// The first and last working day of each row, as places in the plan; empty for the extras.
    places: Vec<[usize; 2]>,
}

/// What the rows of a Day out of Days are.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rows {
    Cast,
    Places,
    Elements,
}

/// A row before it is set: what it is sorted by, its name cells and when it is blocked.
struct Lead<'a> {
    key: (usize, String),
    cells: Vec<String>,
    blocked: &'a [Blocked],
}

impl Session {
    /// The version of the schedule the reports of the schedule are of: the window shows `id`.
    /// Whether that changes what can be reported.
    pub fn show_schedule(&mut self, id: &str) -> bool {
        let had_days = self.report_days() > 0;
        self.shown_schedule = Some(id.to_owned()).filter(|id| !id.is_empty());

        had_days != (self.report_days() > 0)
    }

    /// The number of shooting days of the version the reports are of.
    pub(super) fn report_days(&self) -> usize {
        self.report_schedule()
            .map_or(0, |s| shoot_numbers(s).iter().flatten().count())
    }

    /// The version on view, else the active one, else the first; one with a shooting day.
    fn report_schedule(&self) -> Result<&Schedule, ServiceError> {
        let schedules = &self.project.schedules;
        let find = |id: &Option<String>| schedules.iter().find(|s| Some(&s.id) == id.as_ref());

        find(&self.shown_schedule)
            .or_else(|| find(&self.project.active_schedule))
            .or_else(|| schedules.first())
            .filter(|s| s.days.iter().any(|d| d.kind.is_shoot()))
            .ok_or(ServiceError::NoShootDays)
    }

    /// The characters of each scene that is shot, by scene id.
    pub(super) fn cast_needs(&self, facts: &[SceneFacts]) -> HashMap<String, Vec<String>> {
        self.project
            .scenes
            .iter()
            .zip(facts)
            .filter(|(scene, _)| scene.state == BookState::InBook)
            .map(|(scene, fact)| (scene.id.clone(), fact.characters.clone()))
            .collect()
    }

    /// The report as a grid of days; `None` for a report that has no columns of days.
    pub(super) fn day_grid(
        &self,
        report: Report,
        language: Language,
    ) -> Option<Result<DayReport, ServiceError>> {
        let grid = match report {
            Report::Dood => self.dood_grid(Rows::Cast, report, language),
            Report::DoodPlaces => self.dood_grid(Rows::Places, report, language),
            Report::DoodElements => self.dood_grid(Rows::Elements, report, language),
            Report::Extras => self.extras_grid(language),
            _ => return None,
        };

        Some(grid)
    }

    /// What the rows of each scene that is shot are, by scene id.
    fn row_needs(&self, rows: Rows) -> HashMap<String, Vec<String>> {
        if rows == Rows::Cast {
            return self.cast_needs(&self.scene_facts());
        }

        let places = scene_location::places_of(&self.places, &self.project.scenes);
        let entries = self.project.scenes.iter().zip(places).enumerate();

        entries
            .filter(|(_, (scene, _))| scene.state == BookState::InBook)
            .map(|(entry, (scene, place))| {
                let ids = match rows {
                    Rows::Places => scene_location::shot_at(&self.project, scene, place)
                        .map(|l| l.id.clone())
                        .into_iter()
                        .collect(),
                    _ => self.element_ids(entry, scene),
                };

                (scene.id.clone(), ids)
            })
            .collect()
    }

    fn element_ids(&self, entry: usize, scene: &Scene) -> Vec<String> {
        let categories = self.extract_categories(entry, scene).into_iter();

        categories
            .flat_map(|(_, elements)| elements)
            .map(|e| e.id.clone())
            .collect()
    }

    fn dood_grid(
        &self,
        rows: Rows,
        report: Report,
        language: Language,
    ) -> Result<DayReport, ServiceError> {
        let t = |k: &str| language.text(k);
        let schedule = self.report_schedule()?;
        let shoot = shoot_numbers(schedule);
        let dood = dood_of(schedule, &self.row_needs(rows));
        let numbers = self.cast_numbers();
        let mut lines: Vec<(Lead, &DoodRow)> = dood
            .rows
            .iter()
            .filter_map(|row| Some((self.lead(rows, &row.id, (&numbers, language))?, row)))
            .collect();
        // Roles by cast number, elements by category; locations stay in shooting order.
        if rows != Rows::Places {
            lines.sort_by(|a, b| a.0.key.cmp(&b.0.key));
        }

        let mut head: Vec<String> = match rows {
            Rows::Cast => vec![t("report.castNumber"), t("report.role"), t("report.fixed")],
            Rows::Places => vec![t("report.location")],
            Rows::Elements => vec![t("report.category"), t("report.element")],
        };
        let lead = head.len();
        // A calendar day without a shooting unit has no column.
        let columns: Vec<usize> = (0..dood.days.len())
            .filter(|at| dood.days[*at].units.iter().any(|u| shoot[*u].is_some()))
            .collect();
        head.extend(
            columns
                .iter()
                .map(|at| day_head(schedule, &dood.days[*at].units, (&shoot, language))),
        );
        head.extend(SUMS.map(t));
        let places = lines.iter().map(|(_, r)| [r.first, r.last]).collect();

        let (body, shaded) = mark_rows(lines, &dood, &columns, (&shoot, language));
        // Over every sheet of the PDF: the version, under it what the codes mean.
        let version = version_line(schedule, language);
        let legend = match body.is_empty() {
            true => version.clone(),
            false => format!("{version}\n{}", legend_line(&signs(report, language))),
        };

        Ok(DayReport {
            grid: DayGrid {
                legend,
                table: ReportTable {
                    title: t(&format!("report.{}", report.name())),
                    head,
                    rows: body,
                },
                lead,
                tail: SUMS.len(),
                shaded,
                foot: 0,
            },
            version,
            places,
        })
    }

    /// The name cells of the row `id`; `None` if the project has no such thing.
    fn lead(
        &self,
        rows: Rows,
        id: &str,
        (numbers, language): (&HashMap<String, u32>, Language),
    ) -> Option<Lead<'_>> {
        let team = &self.project.team;

        match rows {
            Rows::Cast => {
                let character = self.project.character(id)?;
                let number = numbers.get(id).copied();
                let person = team.casting(id).and_then(|c| c.fixed.as_deref());
                let name = person.and_then(|p| team.person(p)).map(|p| p.name.clone());
                let blocked = person.and_then(|p| team.blocked.get(p));

                Some(Lead {
                    key: (
                        number.map_or(usize::MAX, |n| n as usize),
                        fold_name(&character.name),
                    ),
                    cells: vec![
                        number.map(|n| n.to_string()).unwrap_or_default(),
                        character.name.clone(),
                        name.unwrap_or_default(),
                    ],
                    blocked: blocked.map_or(&[], Vec::as_slice),
                })
            }
            Rows::Places => {
                let location = self.project.location(id)?;

                Some(Lead {
                    key: (0, String::new()),
                    cells: vec![location.name.clone()],
                    blocked: &location.blocked,
                })
            }
            Rows::Elements => {
                let element = self.project.elements.iter().find(|e| e.id == id)?;
                let category = ElementCategory::ALL
                    .iter()
                    .position(|c| *c == element.category);

                Some(Lead {
                    key: (category.unwrap_or_default(), fold_name(&element.name)),
                    cells: vec![
                        language.text(&format!("elementCategory.{}", element.category.name())),
                        element.name.clone(),
                    ],
                    blocked: &[],
                })
            }
        }
    }

    /// The groups of extras of one day, each once, with its head count.
    pub(super) fn day_extras<'a>(
        &'a self,
        day: &ShootDay,
        needs: &HashMap<String, Vec<String>>,
    ) -> Vec<(&'a Character, u32)> {
        let mut seen = HashSet::new();
        // Nobody is booked for scenes left on a day without shooting.
        if !day.kind.is_shoot() {
            return Vec::new();
        }

        day.scenes()
            .filter_map(|id| needs.get(id))
            .flatten()
            .filter(|id| seen.insert(id.as_str()))
            .filter_map(|id| self.project.character(id))
            .filter_map(|c| Some((c, heads(c)?)))
            .collect()
    }

    fn extras_grid(&self, language: Language) -> Result<DayReport, ServiceError> {
        let t = |k: &str| language.text(k);
        let schedule = self.report_schedule()?;
        let needs = self.cast_needs(&self.scene_facts());
        let shoot = shoot_numbers(schedule);
        let shooting: Vec<(usize, &ShootDay)> = schedule
            .days
            .iter()
            .enumerate()
            .filter(|(_, d)| d.kind.is_shoot())
            .collect();
        let days: Vec<Vec<(&Character, u32)>> = shooting
            .iter()
            .map(|(_, d)| self.day_extras(d, &needs))
            .collect();

        let mut groups: Vec<(&Character, u32)> = Vec::new();
        for group in days.iter().flatten() {
            if !groups.iter().any(|g| g.0.id == group.0.id) {
                groups.push(*group);
            }
        }
        groups.sort_by_cached_key(|g| fold_name(&g.0.name));

        let units = shooting.iter().any(|(_, d)| d.unit != FIRST_UNIT);
        let mut head = vec![t("report.group"), t("report.headCount")];
        let lead = head.len();
        head.extend(shooting.iter().map(|(at, day)| {
            let mut text = day_head(schedule, &[*at], (&shoot, language));
            if units {
                let unit = t("schedule.unitOf").replace("{unit}", &day.unit.to_string());
                text = format!("{text}\n{unit}");
            }

            text
        }));

        let (rows, foot) = extra_rows(&groups, &days, language);

        let version = version_line(schedule, language);

        Ok(DayReport {
            grid: DayGrid {
                table: ReportTable {
                    title: t(&format!("report.{}", Report::Extras.name())),
                    head,
                    rows,
                },
                lead,
                tail: 0,
                shaded: Vec::new(),
                legend: version.clone(),
                foot,
            },
            version,
            places: Vec::new(),
        })
    }
}

/// The rows of a Day out of Days, a mark under each of `columns`, and the blocked cells.
fn mark_rows(
    lines: Vec<(Lead, &DoodRow)>,
    dood: &Dood,
    columns: &[usize],
    numbers: (&[Option<usize>], Language),
) -> (Vec<Vec<String>>, Vec<(usize, usize)>) {
    let mut shaded = Vec::new();
    let body = lines
        .into_iter()
        .enumerate()
        .map(|(at, (line, row))| {
            let mut cells = line.cells;
            for day in columns {
                let blocked = is_blocked(line.blocked, dood.days[*day].date.as_deref());
                if blocked {
                    shaded.push((at, cells.len()));
                }
                cells.push(mark_cell(row.days[*day], blocked));
            }
            cells.extend(sums(dood, row, numbers));

            cells
        })
        .collect();

    (body, shaded)
}

/// A row per group with its head count on the days it is needed, then the sum of each day; the
/// second value is the number of such rows at the end, none without a group.
fn extra_rows(
    groups: &[(&Character, u32)],
    days: &[Vec<(&Character, u32)>],
    language: Language,
) -> (Vec<Vec<String>>, usize) {
    let mut rows: Vec<Vec<String>> = groups
        .iter()
        .map(|(group, count)| {
            let there = days.iter().map(|d| {
                let found = d.iter().any(|g| g.0.id == group.id);
                if found {
                    count.to_string()
                } else {
                    String::new()
                }
            });

            [group.name.clone(), count.to_string()]
                .into_iter()
                .chain(there)
                .collect()
        })
        .collect();
    if rows.is_empty() {
        return (rows, 0);
    }

    let sums = days
        .iter()
        .map(|d| d.iter().map(|g| u64::from(g.1)).sum::<u64>().to_string());
    rows.push(
        [language.text("report.sum"), String::new()]
            .into_iter()
            .chain(sums)
            .collect(),
    );

    (rows, 1)
}

/// The people a character stands for as extras: a group its head count (LH-23), a single
/// extra one; `None` for a part.
fn heads(character: &Character) -> Option<u32> {
    let single = (character.profile.role_size == Some(RoleSize::Extra)).then_some(1);

    character.group.or(single)
}

/// What the codes of a Day out of Days mean, in the order a role meets them.
const DAY_MARKS: [DayMark; 5] = [
    DayMark::Start,
    DayMark::Work,
    DayMark::Finish,
    DayMark::StartFinish,
    DayMark::Hold,
];

/// The signs the cells of `report` hold, each with its meaning; none for the extras.
fn signs(report: Report, language: Language) -> Vec<(&'static str, String)> {
    if report == Report::Extras {
        return Vec::new();
    }

    let mut signs: Vec<(&str, String)> = DAY_MARKS
        .into_iter()
        .map(|m| (m.code(), language.text(&format!("report.dood{}", m.code()))))
        .collect();
    // An element is never blocked.
    if report != Report::DoodElements {
        signs.push((BLOCKED_SIGN, language.text("blocked.unavailable")));
    }

    signs
}

/// The legend on one line, e.g. `SW erster Arbeitstag · W Arbeitstag`.
fn legend_line(signs: &[(&str, String)]) -> String {
    let entries: Vec<String> = signs
        .iter()
        .map(|(sign, meaning)| format!("{sign} {meaning}"))
        .collect();

    entries.join(LEGEND_SEPARATOR)
}

/// The report as the tables of a spreadsheet or the window: the head cells on one line, the
/// version in the title and the legend as a table of its own.
fn grid_tables(day: &DayReport, report: Report, language: Language) -> Vec<ReportTable> {
    let mut table = day.grid.table.clone();
    table.title = format!("{}{TITLE_SEPARATOR}{}", table.title, day.version);
    for head in &mut table.head {
        *head = head.replace('\n', " ");
    }

    let signs = signs(report, language);
    if signs.is_empty() || table.rows.is_empty() {
        return vec![table];
    }

    let legend = ReportTable {
        title: language.text("report.legend"),
        head: vec![
            language.text("report.sign"),
            language.text("report.meaning"),
        ],
        rows: signs
            .into_iter()
            .map(|(sign, meaning)| vec![sign.to_owned(), meaning])
            .collect(),
    };

    vec![table, legend]
}

/// The report as the file of `format`.
pub(super) fn day_bytes(
    day: DayReport,
    report: Report,
    format: ReportFormat,
    language: Language,
) -> Result<Vec<u8>, ServiceError> {
    if format == ReportFormat::Pdf {
        return Ok(klappe_export::grid_pdf(&day.grid, Theme::Light)?);
    }

    let mut tables = grid_tables(&day, report, language);
    // A single table would go into a CSV without its title, which names the version.
    if format == ReportFormat::Csv {
        return Ok(klappe_export::tables_csv(&tables).into_bytes());
    }
    // A workbook cuts a sheet's name at 31 characters: the version alone stays whole.
    if let (ReportFormat::Xlsx, Some(first)) = (format, tables.first_mut()) {
        first.title = day.version;
    }

    table_bytes(&tables, format)
}

/// The report as the window shows it: the cells of the file, the blocked ones grey, the first
/// and last day sorted by their place in the plan and the legend left alone by sort and filter.
pub(super) fn grid_views(
    day: DayReport,
    report: Report,
    language: Language,
) -> Vec<ReportTableView> {
    let mut views: Vec<ReportTableView> = grid_tables(&day, report, language)
        .into_iter()
        .map(|table| ReportTableView::new(table, Vec::new()))
        .collect();
    if let Some(legend) = views.get_mut(1) {
        legend.foot = legend.rows.len();
    }

    let Some(first) = views.first_mut() else {
        return views;
    };
    if !day.places.is_empty() {
        let column = first.head.len() - SUMS.len();
        for end in 0..2 {
            let places: Vec<usize> = day.places.iter().map(|p| p[end]).collect();
            first.sort_by_places(column + end, &places);
        }
    }
    first.shaded = day.grid.shaded;
    first.foot = day.grid.foot;

    views
}

/// Which version of the schedule a report is of, e.g. `Drehplan: B`.
fn version_line(schedule: &Schedule, language: Language) -> String {
    language
        .text("report.scheduleName")
        .replace("{name}", &schedule.name)
}

/// `2027-03-15` in the pattern of the language, e.g. `dd.MM.yyyy`; a text that is no date as
/// it is.
fn dated(pattern: &str, date: &str) -> String {
    let parts: Vec<&str> = date.split('-').collect();
    let [year, month, day] = parts[..] else {
        return date.to_owned();
    };

    pattern
        .replace("yyyy", year)
        .replace("MM", month)
        .replace("dd", day)
}

/// The numbers of the shooting days among `units`, e.g. `Tag 3` or `Tag 3/4`; `shoot` has
/// the number of each day of the schedule.
fn day_name(units: &[usize], (shoot, language): (&[Option<usize>], Language)) -> String {
    let numbers: Vec<String> = units
        .iter()
        .filter_map(|at| shoot[*at])
        .map(|number| number.to_string())
        .collect();

    language
        .text("report.dayHead")
        .replace("{n}", &numbers.join(UNIT_SEPARATOR))
}

/// The head of a day's column: its number and, under it, its short date.
fn day_head(schedule: &Schedule, units: &[usize], numbers: (&[Option<usize>], Language)) -> String {
    let name = day_name(units, numbers);
    let date = units
        .first()
        .and_then(|at| schedule.days[*at].date.as_deref());

    match date {
        Some(date) => format!("{name}\n{}", dated(&numbers.1.text("report.dayDate"), date)),
        None => name,
    }
}

fn is_blocked(times: &[Blocked], date: Option<&str>) -> bool {
    date.is_some_and(|date| times.iter().any(|t| t.covers(date)))
}

fn mark_cell(mark: Option<DayMark>, blocked: bool) -> String {
    let code = mark.map_or("", DayMark::code);

    match (blocked, code.is_empty()) {
        (false, _) => code.to_owned(),
        (true, true) => BLOCKED_SIGN.to_owned(),
        (true, false) => format!("{code} {BLOCKED_SIGN}"),
    }
}

/// First and last working day (the date, else the day's number), working days, holds and both.
fn sums(dood: &Dood, row: &DoodRow, numbers: (&[Option<usize>], Language)) -> [String; 5] {
    let day = |at: usize| {
        let DoodDay { date, units } = &dood.days[at];
        match date {
            Some(date) => dated(&numbers.1.text("version.dateFormat"), date),
            None => day_name(units, numbers),
        }
    };
    [
        day(row.first),
        day(row.last),
        row.work.to_string(),
        row.hold.to_string(),
        (row.work + row.hold).to_string(),
    ]
}
