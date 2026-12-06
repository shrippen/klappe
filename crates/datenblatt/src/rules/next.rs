//! Taking values over: next take (LF-11), new setup (LF-20), what changed (LF-12).

use uuid::Uuid;

use crate::error::VfxError;
use crate::mark::{Mark, Now, Reg};
use crate::model::{SetupAnswers, Sheet, ShotRef, Slate, Take};
use crate::rules::EntityKind;
use crate::stamp::Stamp;
use crate::template::{FieldId, Kind, Level, Values};
use crate::value::Value;

/// The order takes were made in.
fn made(take: &Take) -> (Mark, Uuid) {
    (take.born, take.id)
}

/// Both empty, or both values the same (`Value::same`).
fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.same(b),
        (a, b) => a.is_none() && b.is_none(),
    }
}

/// A check box not ticked reads as empty: ticked and taken back is no change (Q3-01 of the
/// Companion's QA). A yes/no answer "no" stays a value.
fn ticked<'a>(kind: &Kind, value: Option<&'a Value>) -> Option<&'a Value> {
    match (kind, value) {
        (Kind::Check, Some(Value::Bool(false))) => None,
        _ => value,
    }
}

impl Sheet {
    /// The previous take (LF-11, LF-12, LF-20): the take of the same day made right before
    /// this one (by `born`, then id), whatever its setup; `None` for the first.
    pub fn previous_take(&self, id: Uuid) -> Result<Option<&Take>, VfxError> {
        let take = self.take(id)?;

        Ok(self
            .takes_of(take.day_id)
            .filter(|t| made(t) < made(take))
            .max_by_key(|t| made(t)))
    }

    /// The take of the day made last: where carried values come from.
    fn last_of_day(&self, day_id: Uuid) -> Option<&Take> {
        self.takes_of(day_id).max_by_key(|t| made(t))
    }

    /// Takes sharing day, picture and setup with `take` (itself included).
    fn group_of<'a>(&'a self, take: &'a Take) -> impl Iterator<Item = &'a Take> {
        let slate = &take.slate.v;

        self.takes_of(take.day_id)
            .filter(move |t| t.slate.v.picture == slate.picture && t.slate.v.setup == slate.setup)
    }

    /// The answers record of day + picture + setup; created when missing.
    pub(crate) fn ensure_setup(
        &mut self,
        day_id: Uuid,
        picture: &str,
        setup: &str,
        now: Now,
    ) -> Uuid {
        let id = SetupAnswers::make_id(day_id, picture, setup);
        if self.setups.iter().any(|s| s.id == id) {
            return id;
        }

        self.setups.push(SetupAnswers {
            id,
            born: now.mark,
            day_id,
            picture: picture.to_string(),
            setup: setup.to_string(),
            values: Values::new(),
            shot: Reg::zero(None),
        });

        id
    }

    /// Sets the shot of the setup of day + picture + setup (LF-73); `None` clears it. The
    /// answers record is made when missing, so a shot can be chosen before the first take.
    pub fn set_shot(
        &mut self,
        day_id: Uuid,
        slate: &Slate,
        shot: Option<ShotRef>,
        now: Now,
    ) -> Result<(), VfxError> {
        self.day(day_id)?;
        let id = self.ensure_setup(day_id, &slate.picture, &slate.setup, now);

        let setup = self.setup_mut(id)?;
        if setup.shot.v != shot {
            setup.shot = Reg::new(shot, now.mark);
        }

        Ok(())
    }

    /// The splat a new take starts with (LF-17): the last of the day shot before `at`; of two
    /// at the same time the one made later (`splats_of` is in the order made, `max_by_key`
    /// keeps the last of equals).
    fn splat_before(&self, day_id: Uuid, at: Stamp) -> Option<Uuid> {
        self.splats_of(day_id)
            .filter_map(|s| s.time.v.map(|t| (t.timestamp(), s.id)))
            .filter(|(t, _)| *t <= at.timestamp())
            .max_by_key(|(t, _)| *t)
            .map(|(_, id)| id)
    }

    /// Sets the splat of a take (LF-17); `None` is "no scan". Only a living splat of the
    /// take's day.
    pub fn set_take_splat(
        &mut self,
        take_id: Uuid,
        splat: Option<Uuid>,
        now: Now,
    ) -> Result<(), VfxError> {
        let day_id = self.take(take_id)?.day_id;
        if let Some(id) = splat {
            let found = self.splats_of(day_id).any(|s| s.id == id);
            if !found {
                return Err(VfxError::NotFound { kind: "splat", id });
            }
        }

        let take = self.take_mut(take_id)?;
        if take.splat.v != splat {
            take.splat = Reg::new(splat, now.mark);
        }

        Ok(())
    }

    fn push_take(&mut self, day_id: Uuid, slate: Slate, values: Values, now: Now) -> Uuid {
        self.ensure_setup(day_id, &slate.picture, &slate.setup, now);
        let splat = self.splat_before(day_id, now.stamp);
        let take = Take {
            id: Uuid::new_v4(),
            born: now.mark,
            day_id,
            slate: Reg::new(slate, now.mark),
            time: Reg::new(now.stamp, now.mark),
            values,
            deleted: Reg::zero(None),
            splat: Reg::new(splat, now.mark),
        };
        let id = take.id;
        self.takes.push(take);

        id
    }

    /// A blank take with the given slate. A slate used before is allowed (LF-16).
    pub fn add_take(&mut self, day_id: Uuid, slate: Slate, now: Now) -> Result<Uuid, VfxError> {
        self.day(day_id)?;

        Ok(self.push_take(day_id, slate, Values::new(), now))
    }

    /// The first take of a day; refused when the day has takes: a later one is a new setup
    /// or the next take.
    pub fn add_first_take(
        &mut self,
        day_id: Uuid,
        slate: Slate,
        now: Now,
    ) -> Result<Uuid, VfxError> {
        if self.takes_of(day_id).next().is_some() {
            return Err(VfxError::DayHasTakes);
        }

        self.add_take(day_id, slate, now)
    }

    /// Where an answer given with a new take goes: a take field to the take, a field of the
    /// level Neue Einstellung to the answers of the take's setup. Any other field is refused.
    pub fn answer_owner(
        &self,
        take: Uuid,
        field: &FieldId,
    ) -> Result<(EntityKind, Uuid), VfxError> {
        let unknown = || VfxError::UnknownField(field.0.clone());
        let level = self
            .template
            .field(field)
            .map(|f| f.level)
            .ok_or_else(unknown)?;

        match level {
            Level::Take => Ok((EntityKind::Take, take)),
            Level::NewSetup => {
                let setup = self.answers_of(self.take(take)?);
                Ok((EntityKind::Setup, setup.map_or(take, |s| s.id)))
            }
            _ => Err(VfxError::NotAnAnswer(field.0.clone())),
        }
    }

    pub fn set_slate(&mut self, id: Uuid, slate: Slate, now: Now) -> Result<(), VfxError> {
        let day_id = self.take(id)?.day_id;
        self.ensure_setup(day_id, &slate.picture, &slate.setup, now);

        let take = self.take_mut(id)?;
        if take.slate.v != slate {
            take.slate = Reg::new(slate, now.mark);
        }

        Ok(())
    }

    /// The values of the take fields that are marked "carry", as new values of this edit.
    fn carried(&self, values: &Values, now: Now) -> Values {
        let mut out = Values::new();
        for field in self.template.active(Level::Take) {
            let Some(value) = self.read(field, values).filter(|_| field.carry) else {
                continue;
            };
            // Old focus text (LF-18) stays on its take; only a distance goes on.
            if field.kind == Kind::Distance && !matches!(value, Value::Distance(_)) {
                continue;
            }
            out.set(field.id.clone(), Some(value.clone()), now.mark);
        }

        out
    }

    /// Carried values of the day's last take.
    fn carried_into(&self, day_id: Uuid, now: Now) -> Values {
        self.last_of_day(day_id)
            .map_or_else(Values::new, |t| self.carried(&t.values, now))
    }

    /// LF-11: take + 1 (the highest of the setup, plus one), carried values copied from
    /// the day's last take.
    pub fn next_take(&mut self, id: Uuid, now: Now) -> Result<Uuid, VfxError> {
        let take = self.take(id)?;
        let top = self.group_of(take).map(|t| t.slate.v.take).max();
        let slate = Slate {
            take: top.unwrap_or(take.slate.v.take) + 1,
            ..take.slate.v.clone()
        };
        let day_id = take.day_id;
        let values = self.carried_into(day_id, now);

        Ok(self.push_take(day_id, slate, values, now))
    }

    /// The setup number to offer: the take's plus one when numeric ("4" gives "5"),
    /// else empty.
    pub fn propose_setup(&self, id: Uuid) -> Result<String, VfxError> {
        let setup = &self.take(id)?.slate.v.setup;

        Ok(setup
            .trim()
            .parse::<u32>()
            .map(|n| (n + 1).to_string())
            .unwrap_or_default())
    }

    /// The setup number to offer for `picture` (as typed) on a day: one more than the highest
    /// numeric setup the day's takes already use in it, "1" for a picture without one.
    pub fn setup_in(&self, day_id: Uuid, picture: &str) -> Result<String, VfxError> {
        self.day(day_id)?;
        let picture = picture.trim().to_ascii_uppercase();

        let top = self
            .takes_of(day_id)
            .filter(|t| t.slate.v.picture == picture)
            .filter_map(|t| t.slate.v.setup.trim().parse::<u32>().ok())
            .max();

        Ok(top.map_or(1, |n| n + 1).to_string())
    }

    /// LF-20: take 1 of `setup` in `picture` as typed (a new scene when it differs from the
    /// take's), carried values copied from the day's last take, answers record created.
    pub fn new_setup_in(
        &mut self,
        id: Uuid,
        picture: &str,
        setup: &str,
        now: Now,
    ) -> Result<Uuid, VfxError> {
        let day_id = self.take(id)?.day_id;
        let slate = Slate::from_input(picture, setup, 1)?;
        let values = self.carried_into(day_id, now);

        Ok(self.push_take(day_id, slate, values, now))
    }

    /// The takes made after `id` on its day that still lack `field`: the run up to the first
    /// with a value. When a gap is filled in later, they are the ones that copied it (the
    /// Companion's QA, Q3-05). Empty for a field that is not carried over.
    pub fn gap_followers(&self, id: Uuid, field: &FieldId) -> Result<Vec<Uuid>, VfxError> {
        let day_id = self.take(id)?.day_id;
        let Some(field) = self
            .template
            .field(field)
            .filter(|f| f.carry && f.level == Level::Take)
        else {
            return Ok(Vec::new());
        };

        Ok(self
            .takes_of(day_id)
            .skip_while(|t| t.id != id)
            .skip(1)
            .take_while(|t| self.read(field, &t.values).is_none())
            .map(|t| t.id)
            .collect())
    }

    /// LF-12 for the splat (LF-17): the take belongs to another splat than the previous take,
    /// e.g. a scan made between them (the Companion's QA, Q2-05). A deleted splat is no splat,
    /// as everywhere it is read. False for the first take.
    pub fn splat_changed(&self, id: Uuid) -> Result<bool, VfxError> {
        let take = self.take(id)?;
        let Some(before) = self.previous_take(id)? else {
            return Ok(false);
        };
        let held = |t| self.take_splat(t).map(|s| s.id);

        Ok(held(take) != held(before))
    }

    /// LF-12: active take fields whose value differs from the previous take's.
    pub fn changed_fields(&self, id: Uuid) -> Result<Vec<FieldId>, VfxError> {
        let take = self.take(id)?;
        let Some(before) = self.previous_take(id)? else {
            return Ok(Vec::new());
        };

        Ok(self
            .template
            .active(Level::Take)
            .into_iter()
            .filter(|f| {
                let now = ticked(&f.kind, self.read(f, &take.values));
                let then = ticked(&f.kind, self.read(f, &before.values));
                !same(now, then)
            })
            .map(|f| f.id.clone())
            .collect())
    }
}
