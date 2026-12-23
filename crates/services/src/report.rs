//! The reports of DB-61 and the ways to write them.

/// One report: what a surface offers in its menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Report {
    /// Number, heading, length and characters of every scene.
    Scenes,
    /// Every scripted location with its shooting location and its scenes.
    Places,
    /// Which character is in which scene, as a cross table.
    Cast,
    /// The breakdown of every scene: a page per scene, or a row per element.
    Extract,
    /// Every person of the team with phone, mail and address.
    Contacts,
    /// Replies and dialogue share per character, scenes and length per place and time of day
    /// (DB-53).
    Statistics,
    /// The replies of one character in book order (DB-52); the character is chosen first.
    Dialogue,
    /// Every note and synopsis of the book with scene and page (K-80).
    Notes,
    /// The scenes changed since the last locked version, with their pages (K-53).
    Revisions,
    /// Every element of the book with the scenes and pages that need it (K-70).
    Elements,
    /// The actors of each agency with the agency's contact and their roles (N-54). It holds
    /// confidential data, as the contact list does.
    Agencies,
    /// The figures over the running time, drawn (K-76).
    Course,
    /// Which role works on which shooting day (N-24, Day out of Days).
    Dood,
    /// The Day out of Days of the shooting locations.
    DoodPlaces,
    /// The Day out of Days of the elements.
    DoodElements,
    /// The head count of the groups of extras per shooting day (N-25).
    Extras,
}

impl Report {
    /// Every report, in the order the menu offers them.
    pub const ALL: [Report; 16] = [
        Report::Scenes,
        Report::Places,
        Report::Cast,
        Report::Extract,
        Report::Contacts,
        Report::Statistics,
        Report::Dialogue,
        Report::Notes,
        Report::Revisions,
        Report::Elements,
        Report::Agencies,
        Report::Course,
        Report::Dood,
        Report::DoodPlaces,
        Report::DoodElements,
        Report::Extras,
    ];

    /// How surfaces, the command line and the catalogue (`report.<name>`) call the report.
    pub fn name(self) -> &'static str {
        match self {
            Report::Scenes => "szenen",
            Report::Places => "spielorte",
            Report::Cast => "figuren",
            Report::Extract => "auszug",
            Report::Contacts => "kontakte",
            Report::Statistics => "statistik",
            Report::Dialogue => "dialog",
            Report::Notes => "notizen",
            Report::Revisions => "revisionen",
            Report::Elements => "elemente",
            Report::Agencies => "agenturen",
            Report::Course => "verlauf",
            Report::Dood | Report::DoodPlaces | Report::DoodElements | Report::Extras => {
                self.day_name()
            }
        }
    }

    /// `name` of a report by shooting day.
    fn day_name(self) -> &'static str {
        match self {
            Report::DoodPlaces => "dood-orte",
            Report::DoodElements => "dood-elemente",
            Report::Extras => "komparsen",
            _ => "dood",
        }
    }

    /// Whether the report lists the scenes of the book and so has nothing to write without them.
    pub(crate) fn needs_scenes(self) -> bool {
        !matches!(self, Report::Contacts | Report::Agencies)
    }

    /// Whether the report has a column per shooting day and so needs a schedule with days.
    fn by_day(self) -> bool {
        matches!(
            self,
            Report::Dood | Report::DoodPlaces | Report::DoodElements | Report::Extras
        )
    }

    /// Whether the report can be written with `versions` locked versions and `days` shooting
    /// days: the revisions report compares with the last version.
    pub(crate) fn possible(self, versions: usize, days: usize) -> bool {
        if self.by_day() {
            return days > 0;
        }

        self != Report::Revisions || versions > 0
    }

    /// The report `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.name() == name)
    }
}

/// What the rows of the figures over the running time (K-76) are in the order of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CourseOrder {
    #[default]
    FirstAppearance,
    /// Most scenes first.
    SceneCount,
}

impl CourseOrder {
    pub const ALL: [CourseOrder; 2] = [CourseOrder::FirstAppearance, CourseOrder::SceneCount];

    /// How surfaces and the command line call the order.
    pub fn name(self) -> &'static str {
        match self {
            CourseOrder::FirstAppearance => "auftritt",
            CourseOrder::SceneCount => "szenen",
        }
    }

    /// The order `name` names; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|o| o.name() == name)
    }
}

/// The file a report is written as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    Pdf,
    Csv,
    Ods,
    Xlsx,
}

impl ReportFormat {
    /// Every format, in the order the menu offers them.
    pub const ALL: [ReportFormat; 4] = [
        ReportFormat::Pdf,
        ReportFormat::Csv,
        ReportFormat::Ods,
        ReportFormat::Xlsx,
    ];

    /// How surfaces call the format; also the extension of the file.
    pub fn name(self) -> &'static str {
        match self {
            ReportFormat::Pdf => "pdf",
            ReportFormat::Csv => "csv",
            ReportFormat::Ods => "ods",
            ReportFormat::Xlsx => "xlsx",
        }
    }

    /// The format a file's extension asks for, in any case (`list.CSV`); `None` for any other.
    pub fn from_extension(extension: &str) -> Option<Self> {
        let lower = extension.to_lowercase();

        Self::ALL.into_iter().find(|f| f.name() == lower)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for report in Report::ALL {
            assert_eq!(Report::from_name(report.name()), Some(report));
        }
        assert_eq!(Report::from_name("scenes"), None);
    }

    #[test]
    fn formats_follow_the_extension() {
        for format in ReportFormat::ALL {
            assert_eq!(ReportFormat::from_extension(format.name()), Some(format));
        }
        assert_eq!(
            ReportFormat::from_extension("XLSX"),
            Some(ReportFormat::Xlsx)
        );
        assert_eq!(ReportFormat::from_extension("png"), None);
    }

    /// Menus and files carry the report's title: `report.<name>` in both languages.
    #[test]
    fn every_report_has_its_title() {
        for report in Report::ALL {
            let key = format!("report.{}", report.name());

            for language in [crate::Language::German, crate::Language::English] {
                assert_ne!(language.text(&key), key);
            }
        }
    }
}
