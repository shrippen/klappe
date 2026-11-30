//! Scenes, locations and characters of the project.

use super::qobject;
use crate::manage;
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use klappe_services::{
    read_site, read_sun_time, Field, FigureColor, NameEdit, ProjectEdit, ServiceError, Site,
    SunTime, Venue,
};

impl qobject::Controller {
    pub(super) fn add_scene(
        self: Pin<&mut Self>,
        number: &QString,
        heading: &QString,
        location: &QString,
    ) -> bool {
        self.commit_project(Ok(ProjectEdit::AddScene {
            number: number.to_string(),
            heading: heading.to_string(),
            location: own_location(location),
        }))
    }

    pub(super) fn edit_scene(
        self: Pin<&mut Self>,
        id: &QString,
        number: &QString,
        heading: &QString,
        location: &QString,
        sun: &QString,
    ) -> bool {
        let edit = sun_of(sun).map(|sun| ProjectEdit::EditScene {
            id: id.to_string(),
            number: number.to_string(),
            heading: heading.to_string(),
            location: own_location(location),
            sun,
        });
        self.commit_project(edit)
    }

    pub(super) fn remove_scene(self: Pin<&mut Self>, id: &QString) -> bool {
        self.commit_project(Ok(ProjectEdit::RemoveScene { id: id.to_string() }))
    }

    /// The new location's id; empty when it was refused.
    pub(super) fn add_location(
        mut self: Pin<&mut Self>,
        name: &QString,
        venue: &QString,
        width: &QString,
        depth: &QString,
        height: &QString,
        site: &QString,
    ) -> QString {
        let input = sizes(width, depth, height, venue_of(venue)).and_then(
            |(width_m, depth_m, wall_height_m)| {
                Ok((width_m, depth_m, wall_height_m, site_of(site)?))
            },
        );
        let (width_m, depth_m, wall_height_m, site) = match input {
            Ok(input) => input,
            Err(e) => return self.made(Some(Err(e))),
        };
        let result = self.as_mut().session().map(|s| {
            s.add_location(
                &name.to_string(),
                venue_of(venue),
                (width_m, depth_m),
                wall_height_m,
                site,
            )
        });

        self.made(result)
    }

    pub(super) fn edit_location(
        self: Pin<&mut Self>,
        id: &QString,
        name: &QString,
        venue: &QString,
        width: &QString,
        depth: &QString,
        height: &QString,
        site: &QString,
    ) -> bool {
        let edit = sizes(width, depth, height, venue_of(venue)).and_then(
            |(width_m, depth_m, wall_height_m)| {
                Ok(ProjectEdit::EditLocation {
                    id: id.to_string(),
                    name: name.to_string(),
                    venue: venue_of(venue),
                    width_m,
                    depth_m,
                    wall_height_m,
                    site: site_of(site)?,
                })
            },
        );
        self.commit_project(edit)
    }

    pub(super) fn remove_location(self: Pin<&mut Self>, id: &QString) -> bool {
        self.commit_project(Ok(ProjectEdit::RemoveLocation { id: id.to_string() }))
    }

    pub(super) fn new_venue(&self, place: &QString) -> QString {
        let venue = self
            .rust()
            .session
            .as_ref()
            .map_or(Venue::Indoor, |s| s.new_venue(&place.to_string()));

        QString::from(match venue {
            Venue::Indoor => "indoor",
            Venue::Outdoor => "outdoor",
        })
    }

    pub(super) fn remove_location_ask(&self, id: &QString) -> QString {
        let rust = self.rust();
        let id = id.to_string();
        let question = rust.session.as_ref().and_then(|s| {
            let name = &s.project().location(&id)?.name;

            Some(
                s.location_removal(&id)?
                    .question(rust.language, name.trim()),
            )
        });

        QString::from(question.unwrap_or_default().as_str())
    }

    /// The new character's id; empty when it was refused.
    pub(super) fn add_character(
        mut self: Pin<&mut Self>,
        name: &QString,
        label: &QString,
        color: &QString,
        group: u32,
        size: &QString,
    ) -> QString {
        let input = color_edit(color)
            .and_then(|color| Ok((color, manage::figure_size(&size.to_string())?)));
        let (color, size_m) = match input {
            Ok(input) => input,
            Err(e) => return self.made(Some(Err(e))),
        };
        let result = self.as_mut().session().map(|s| {
            s.add_character(
                &name.to_string(),
                &label.to_string(),
                color,
                manage::group_of(group),
                size_m,
            )
        });

        self.made(result)
    }

    pub(super) fn edit_character(
        self: Pin<&mut Self>,
        id: &QString,
        name: &QString,
        label: &QString,
        color: &QString,
        group: u32,
        size: &QString,
        aliases: &QString,
    ) -> bool {
        let edit = color_edit(color).and_then(|color| {
            Ok(ProjectEdit::EditCharacter {
                id: id.to_string(),
                name: name.to_string(),
                short: label.to_string(),
                color,
                group: manage::group_of(group),
                size_m: manage::figure_size(&size.to_string())?,
                aliases: Some(aliases_of(aliases)?),
            })
        });
        self.commit_project(edit)
    }

    pub(super) fn remove_character(self: Pin<&mut Self>, id: &QString) -> bool {
        self.commit_project(Ok(ProjectEdit::RemoveCharacter { id: id.to_string() }))
    }

    pub(super) fn add_not_figure(self: Pin<&mut Self>, name: &QString) -> bool {
        self.commit_project(Ok(ProjectEdit::Names(NameEdit::AddNotFigure {
            name: name.to_string(),
        })))
    }

    pub(super) fn remove_not_figure(self: Pin<&mut Self>, name: &QString) -> bool {
        self.commit_project(Ok(ProjectEdit::Names(NameEdit::RemoveNotFigure {
            name: name.to_string(),
        })))
    }
}

/// What the room height reads as outdoors, where the form hides it and the session ignores it.
const UNUSED_HEIGHT: &str = "0";

/// Width, depth and room height typed in the location form; outdoors the height is not read.
fn sizes(
    width: &QString,
    depth: &QString,
    height: &QString,
    venue: Venue,
) -> Result<(f64, f64, f64), ServiceError> {
    let height = match venue {
        Venue::Indoor => height.to_string(),
        Venue::Outdoor => UNUSED_HEIGHT.to_owned(),
    };

    manage::sizes(&width.to_string(), &depth.to_string(), &height)
}

/// The three texts of a field group (LH-52): a JSON array of strings, as the form sends it.
fn texts3(json: &QString, field: Field) -> Result<[String; 3], ServiceError> {
    serde_json::from_str(&json.to_string()).map_err(|_| ServiceError::BadValue {
        field,
        value: json.to_string(),
    })
}

/// The other names of the character form (DB-50): a JSON array of strings.
pub(super) fn aliases_of(json: &QString) -> Result<Vec<String>, ServiceError> {
    serde_json::from_str(&json.to_string()).map_err(|_| ServiceError::BadValue {
        field: Field::Alias,
        value: json.to_string(),
    })
}

/// The venue the form sends: `outdoor`, else a room.
fn venue_of(venue: &QString) -> Venue {
    match venue.to_string().as_str() {
        "outdoor" => Venue::Outdoor,
        _ => Venue::Indoor,
    }
}

/// Latitude, longitude and north typed in the location form.
fn site_of(site: &QString) -> Result<Option<Site>, ServiceError> {
    let [latitude, longitude, north] = texts3(site, Field::Latitude)?;

    read_site(&latitude, &longitude, &north)
}

/// Date, time and offset from UTC typed in the scene form.
fn sun_of(sun: &QString) -> Result<Option<SunTime>, ServiceError> {
    let [date, time, offset] = texts3(sun, Field::Date)?;

    read_sun_time(&date, &time, &offset)
}

/// The colour a form sends by its role name.
fn color_edit(name: &QString) -> Result<FigureColor, ServiceError> {
    let name = name.to_string();

    FigureColor::from_name(&name).ok_or(ServiceError::BadValue {
        field: Field::Color,
        value: name,
    })
}

/// A scene's own shooting location from the form: empty follows its scripted location (DB-51).
pub(super) fn own_location(location: &QString) -> Option<String> {
    let id = location.to_string();

    (!id.is_empty()).then_some(id)
}
