//! What a bound note names (LH-118), and the text the project file keeps for it.
//!
//! ```text
//!  object:<id>                  an object of the set
//!  figure:<character>           a figure of a plan
//!  mark:<character>:<index>     a mark of a figure
//!  camera:<id>                  a camera of a plan
//!  camera-mark:<id>:<index>     a mark of a camera
//!  light:<id>                   a lamp of a plan
//! ```

/// The element a note is a label of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Binding {
    Object(String),
    Figure(String),
    Mark { character: String, index: usize },
    Camera(String),
    CameraMark { camera: String, index: usize },
    Light(String),
}

impl Binding {
    /// Reads the text of `Note::bound`; `None` for an unknown kind or an empty id.
    pub fn parse(text: &str) -> Option<Self> {
        let (kind, rest) = text.split_once(':')?;

        match kind {
            "object" if !rest.is_empty() => Some(Self::Object(rest.to_owned())),
            "figure" if !rest.is_empty() => Some(Self::Figure(rest.to_owned())),
            "mark" => {
                let (character, index) = indexed(rest)?;

                Some(Self::Mark { character, index })
            }
            "camera" if !rest.is_empty() => Some(Self::Camera(rest.to_owned())),
            "camera-mark" => {
                let (camera, index) = indexed(rest)?;

                Some(Self::CameraMark { camera, index })
            }
            "light" if !rest.is_empty() => Some(Self::Light(rest.to_owned())),
            _ => None,
        }
    }

    /// The text of `Note::bound`.
    pub fn key(&self) -> String {
        match self {
            Self::Object(id) => format!("object:{id}"),
            Self::Figure(character) => format!("figure:{character}"),
            Self::Mark { character, index } => format!("mark:{character}:{index}"),
            Self::Camera(id) => format!("camera:{id}"),
            Self::CameraMark { camera, index } => format!("camera-mark:{camera}:{index}"),
            Self::Light(id) => format!("light:{id}"),
        }
    }

    /// Whether a label of a plan may have it; an object's label is a note of the set.
    pub fn is_plan(&self) -> bool {
        !matches!(self, Self::Object(_))
    }
}

/// `<id>:<index>` of a mark's key; `None` for an empty id or an index that is no number.
fn indexed(rest: &str) -> Option<(String, usize)> {
    let (id, index) = rest.rsplit_once(':')?;

    if id.is_empty() {
        return None;
    }

    Some((id.to_owned(), index.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_reads_back() {
        let all = [
            Binding::Object("tisch".into()),
            Binding::Figure("elisabeth".into()),
            Binding::Mark {
                character: "elisabeth".into(),
                index: 2,
            },
            Binding::Mark {
                character: "a:b".into(),
                index: 0,
            },
            Binding::Camera("a".into()),
            Binding::CameraMark {
                camera: "a".into(),
                index: 1,
            },
            Binding::Light("l1".into()),
        ];

        for binding in all {
            assert_eq!(Binding::parse(&binding.key()), Some(binding));
        }
    }

    #[test]
    fn garbled_text_is_none() {
        for text in [
            "",
            "object",
            "object:",
            "figure:",
            "mark::0",
            "mark:a",
            "mark:a:x",
            "wall:1",
            "camera:",
            "camera-mark:a",
            "camera-mark::1",
            "camera-mark:a:x",
            "light:",
        ] {
            assert_eq!(Binding::parse(text), None, "{text}");
        }
    }

    #[test]
    fn only_an_object_is_not_a_plan_binding() {
        assert!(!Binding::Object("o".into()).is_plan());
        assert!(Binding::Figure("f".into()).is_plan());
        assert!(Binding::Camera("a".into()).is_plan());
        assert!(Binding::Light("l1".into()).is_plan());
    }
}
