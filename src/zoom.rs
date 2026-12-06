use gpui::{Action, KeyBinding, Rems};

pub const BASE_REM_PIXELS: f32 = 16.;
pub const DEFAULT_ZOOM: u16 = 100;
const MIN_ZOOM: u16 = 80;
const MAX_ZOOM: u16 = 130;
const ZOOM_STEP: u16 = 10;

// Express a design size from the 100% layout in zoomable GPUI units.
pub const fn ui_px(pixels: f32) -> Rems {
    Rems(pixels / BASE_REM_PIXELS)
}

#[derive(Action, Clone, Copy, PartialEq)]
#[action(namespace = kisuke, no_json)]
pub enum ZoomChange {
    Out,
    Reset,
    In,
}

impl ZoomChange {
    pub fn percent(self, current: u16) -> u16 {
        match self {
            Self::Out => (current - ZOOM_STEP).max(MIN_ZOOM),
            Self::Reset => DEFAULT_ZOOM,
            Self::In => (current + ZOOM_STEP).min(MAX_ZOOM),
        }
    }

    pub fn bindings() -> [KeyBinding; 7] {
        [
            KeyBinding::new("secondary-=", Self::In, None),
            KeyBinding::new("secondary-+", Self::In, None),
            KeyBinding::new("secondary-shift-=", Self::In, None),
            KeyBinding::new("secondary-add", Self::In, None),
            KeyBinding::new("secondary--", Self::Out, None),
            KeyBinding::new("secondary-subtract", Self::Out, None),
            KeyBinding::new("secondary-0", Self::Reset, None),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Keymap, Keystroke};

    #[test]
    fn zoom_stops_at_the_limits_and_resets_to_default() {
        assert_eq!(ZoomChange::Out.percent(100), 90);
        assert_eq!(ZoomChange::Out.percent(80), 80);
        assert_eq!(ZoomChange::In.percent(100), 110);
        assert_eq!(ZoomChange::In.percent(130), 130);
        assert_eq!(ZoomChange::Reset.percent(80), 100);
        assert_eq!(ZoomChange::Reset.percent(130), 100);
    }

    #[test]
    fn zoom_shortcuts_leave_plain_search_and_shell_input_available() {
        let keymap = Keymap::new(ZoomChange::bindings().into());
        for (shortcut, change) in [
            ("secondary-+", ZoomChange::In),
            ("secondary-=", ZoomChange::In),
            ("secondary--", ZoomChange::Out),
            ("secondary-0", ZoomChange::Reset),
        ] {
            let key = Keystroke::parse(shortcut).unwrap();
            let (matches, pending) = keymap.bindings_for_input(&[key], &[]);
            assert!(!pending);
            assert!(matches[0].action().partial_eq(&change));
        }
        for input in ["+", "-", "=", "0"] {
            let key = Keystroke::parse(input).unwrap();
            let (matches, pending) = keymap.bindings_for_input(&[key], &[]);
            assert!(matches.is_empty() && !pending);
        }
    }
}
