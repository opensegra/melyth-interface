pub mod about_window;
pub mod check_views_window;
pub mod person_question_window;
pub mod proposal_window;
pub mod quadriflow_window;
pub mod report_banner_window;
pub mod studio_light_windows;
pub mod welcome_window;

use crate::app_windows::form_definition::FormDefinition;

use about_window::{ABOUT_WINDOW, about_layout};
use check_views_window::{CHECK_VIEWS_WINDOW, check_views_layout};
use person_question_window::{PERSON_QUESTION_WINDOW, person_question_layout};
use proposal_window::{PROPOSAL_WINDOW, proposal_layout};
use quadriflow_window::{QUADRIFLOW_WINDOW, quadriflow_layout};
use report_banner_window::{REPORT_BANNER_WINDOW, report_banner_layout};
use studio_light_windows::{
    STUDIO_LIGHT_BUTTON_WINDOW, STUDIO_LIGHT_CHOOSER_WINDOW, studio_light_button_layout, studio_light_chooser_layout,
};
use welcome_window::{WELCOME_WINDOW, welcome_layout};

pub static DIALOG_WINDOWS: [(&str, FormDefinition); 9] = [
    (WELCOME_WINDOW, FormDefinition::plain(welcome_layout)),
    (ABOUT_WINDOW, FormDefinition::plain(about_layout)),
    (
        REPORT_BANNER_WINDOW,
        FormDefinition::plain(report_banner_layout).with_label_clicks(report_banner_window::OPEN_INFO_LOG_OPERATOR),
    ),
    (
        PERSON_QUESTION_WINDOW,
        FormDefinition::plain(person_question_layout).with_escape(person_question_window::DENY_OPERATOR),
    ),
    (
        QUADRIFLOW_WINDOW,
        FormDefinition::plain(quadriflow_layout)
            .with_keys(quadriflow_window::CONFIRM_OPERATOR, quadriflow_window::CANCEL_OPERATOR)
            .with_defaults(quadriflow_window::quadriflow_defaults),
    ),
    (
        PROPOSAL_WINDOW,
        FormDefinition::plain(proposal_layout)
            .with_keys(proposal_window::ADD_OPERATOR, proposal_window::DISMISS_OPERATOR),
    ),
    (
        CHECK_VIEWS_WINDOW,
        FormDefinition::plain(check_views_layout)
            .with_keys(check_views_window::DONE_OPERATOR, check_views_window::DONE_OPERATOR),
    ),
    (STUDIO_LIGHT_BUTTON_WINDOW, FormDefinition::plain(studio_light_button_layout)),
    (STUDIO_LIGHT_CHOOSER_WINDOW, FormDefinition::plain(studio_light_chooser_layout)),
];
