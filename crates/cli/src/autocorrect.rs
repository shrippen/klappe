//! The autocorrect rules (K-25) among the flags of `settings`.

use clap::Args;
use klappe_services::{AutoRule, Autocorrect, ServiceError, Session, Switch};

use crate::settings::{switch_arg, switch_name};

#[derive(Debug, Args)]
pub(crate) struct AutocorrectArgs {
    /// While typing in the screenplay: " and ' become the language's quotes: on or off.
    #[arg(long, value_parser = switch_arg())]
    autocorrect_quotes: Option<bool>,
    /// ... becomes an ellipsis: on or off.
    #[arg(long, value_parser = switch_arg())]
    autocorrect_ellipsis: Option<bool>,
    /// -- becomes a dash: on or off.
    #[arg(long, value_parser = switch_arg())]
    autocorrect_dash: Option<bool>,
    /// DIe becomes Die: on or off.
    #[arg(long, value_parser = switch_arg())]
    autocorrect_capitals: Option<bool>,
    /// No double spaces between words: on or off.
    #[arg(long, value_parser = switch_arg())]
    autocorrect_spaces: Option<bool>,
}

impl AutocorrectArgs {
    /// What was asked for, in the order of `AutoRule::ALL`.
    fn asked(&self) -> [Option<bool>; 5] {
        [
            self.autocorrect_quotes,
            self.autocorrect_ellipsis,
            self.autocorrect_dash,
            self.autocorrect_capitals,
            self.autocorrect_spaces,
        ]
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.asked().iter().all(Option::is_none)
    }

    /// Writes the rules asked for into the project.
    pub(crate) fn keep(&self, session: &mut Session) -> Result<(), ServiceError> {
        if self.is_empty() {
            return Ok(());
        }

        let mut rules = session.project().autocorrect;
        for (rule, asked) in AutoRule::ALL.into_iter().zip(self.asked()) {
            let Some(on) = asked else {
                continue;
            };
            let switch = match on {
                true => Switch::On,
                false => Switch::Off,
            };
            rules = rules.with(rule, switch);
        }

        session.keep_autocorrect(rules)
    }
}

/// The lines of `settings_text`, in the order of the flags.
pub(crate) fn autocorrect_lines(rules: Autocorrect) -> [(&'static str, &'static str); 5] {
    AutoRule::ALL.map(|rule| {
        let name = match rule {
            AutoRule::Quotes => "autocorrect-quotes",
            AutoRule::Ellipsis => "autocorrect-ellipsis",
            AutoRule::Dash => "autocorrect-dash",
            AutoRule::Capitals => "autocorrect-capitals",
            AutoRule::Spaces => "autocorrect-spaces",
        };

        (name, switch_name(rules.is_on(rule)))
    })
}
