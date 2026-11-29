//! The VFX checklist (LH-124, LH-125): what a shot needs of it and what is done, and the
//! project's list of points. The effect text is `editShot` with the field `vfx_effect`.

use super::qobject;
use core::pin::Pin;
use cxx_qt_lib::QString;
use klappe_services::Ticked;

/// The state of a switch or a check box in a page.
fn ticked(on: bool) -> Ticked {
    match on {
        true => Ticked::On,
        false => Ticked::Off,
    }
}

impl qobject::Controller {
    pub(super) fn set_vfx_need(
        mut self: Pin<&mut Self>,
        shot: &QString,
        point: &QString,
        on: bool,
    ) -> bool {
        let result = self
            .as_mut()
            .session()
            .map(|s| s.set_vfx_need(&shot.to_string(), &point.to_string(), ticked(on)));

        self.report(result)
    }

    pub(super) fn set_vfx_done(
        mut self: Pin<&mut Self>,
        shot: &QString,
        point: &QString,
        on: bool,
    ) -> bool {
        let result = self
            .as_mut()
            .session()
            .map(|s| s.set_vfx_done(&shot.to_string(), &point.to_string(), ticked(on)));

        self.report(result)
    }

    pub(super) fn add_vfx_point(mut self: Pin<&mut Self>, name: &QString) -> QString {
        let result = self
            .as_mut()
            .session()
            .map(|s| s.add_vfx_point(&name.to_string()));

        self.made(result)
    }

    pub(super) fn rename_vfx_point(mut self: Pin<&mut Self>, id: &QString, name: &QString) -> bool {
        let result = self
            .as_mut()
            .session()
            .map(|s| s.rename_vfx_point(&id.to_string(), &name.to_string()));

        self.report(result)
    }

    pub(super) fn remove_vfx_point(mut self: Pin<&mut Self>, id: &QString) -> bool {
        let result = self
            .as_mut()
            .session()
            .map(|s| s.remove_vfx_point(&id.to_string()));

        self.report(result)
    }
}
