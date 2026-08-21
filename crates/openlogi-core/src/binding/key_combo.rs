//! Platform-neutral keyboard shortcut vocabulary and parser.

use std::str::FromStr;

use nutype::nutype;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use thiserror::Error;

const MOD_COMMAND: u8 = 1 << 0;
const MOD_SHIFT: u8 = 1 << 1;
const MOD_CONTROL: u8 = 1 << 2;
const MOD_OPTION: u8 = 1 << 3;
const MOD_SUPER: u8 = 1 << 4;
const ALL_MODIFIERS: u8 = MOD_COMMAND | MOD_SHIFT | MOD_CONTROL | MOD_OPTION | MOD_SUPER;

/// USB HID keyboard usage supported by custom shortcuts.
///
/// Persisting a standard HID usage keeps the config independent of macOS
/// virtual keys, Linux evdev codes, and Windows virtual-key codes. Unknown
/// values are rejected during deserialization rather than silently ignored.
#[nutype(
    const_fn,
    validate(with = validate_keyboard_usage, error = KeyboardUsageError),
    derive(Clone, Copy, Debug, PartialEq, Eq, Hash, TryFrom, Into, Serialize, Deserialize),
)]
pub struct KeyboardUsage(u8);

impl KeyboardUsage {
    /// Raw USB HID usage ID for platform injection backends.
    #[must_use]
    pub const fn code(self) -> u8 {
        self.into_inner()
    }

    /// The macOS virtual keycode this usage posts as — the canonical keycode
    /// space the hook reports on every platform (macOS `kVK_*`, and Windows
    /// translated to `kVK_*`). Inverse of [`Self::from_macos_keycode`].
    #[must_use]
    pub fn macos_keycode(self) -> Option<u16> {
        hid_usage_to_macos(self.into_inner())
    }

    /// The usage whose macOS virtual keycode is `keycode`, or `None` when no
    /// supported usage maps there. Inverse of [`Self::macos_keycode`].
    #[must_use]
    pub fn from_macos_keycode(keycode: u16) -> Option<Self> {
        // The usage→keycode table is a bijection over the supported usages, so
        // scanning it for the first usage whose keycode matches is the inverse.
        (0x04..=0x52).chain(0x68..=0x6f).find_map(|usage| {
            let usage = u8::try_from(usage).ok()?;
            let usage = Self::try_from(usage).ok()?;
            (usage.macos_keycode() == Some(keycode)).then_some(usage)
        })
    }

    fn label(self) -> String {
        let code = self.into_inner();
        match code {
            0x04..=0x1d => char::from(b'A' + code - 0x04).to_string(),
            0x1e..=0x26 => char::from(b'1' + code - 0x1e).to_string(),
            0x27 => "0".to_string(),
            0x28 => "Enter".to_string(),
            0x29 => "Escape".to_string(),
            0x2a => "Backspace".to_string(),
            0x2b => "Tab".to_string(),
            0x2c => "Space".to_string(),
            0x2d => "-".to_string(),
            0x2e => "=".to_string(),
            0x2f => "[".to_string(),
            0x30 => "]".to_string(),
            0x31 => "\\".to_string(),
            0x33 => ";".to_string(),
            0x34 => "'".to_string(),
            0x35 => "`".to_string(),
            0x36 => ",".to_string(),
            0x37 => ".".to_string(),
            0x38 => "/".to_string(),
            0x3a..=0x45 => format!("F{}", code - 0x3a + 1),
            0x4a => "Home".to_string(),
            0x4b => "PageUp".to_string(),
            0x4c => "Delete".to_string(),
            0x4d => "End".to_string(),
            0x4e => "PageDown".to_string(),
            0x4f => "Right".to_string(),
            0x50 => "Left".to_string(),
            0x51 => "Down".to_string(),
            0x52 => "Up".to_string(),
            0x68..=0x6f => format!("F{}", code - 0x68 + 13),
            _ => format!("Usage 0x{code:02X}"),
        }
    }
}

/// Unsupported USB HID usage found in a shortcut payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("unsupported keyboard usage: {0:#04x}")]
pub struct KeyboardUsageError(pub u8);

/// macOS `kVK_*` keycodes for the supported usages, in the order the
/// per-usage match arms below consume them: letters A–Z, digits 1–0, then
/// F1–F20. This is the single table both the injector (post a chord) and the
/// hook matcher (recognise a chord) consult, so the two can never drift.
const MACOS_LETTERS: [u16; 26] = [
    0x00, 0x0b, 0x08, 0x02, 0x0e, 0x03, 0x05, 0x04, 0x22, 0x26, 0x28, 0x25, 0x2e, 0x2d, 0x1f, 0x23,
    0x0c, 0x0f, 0x01, 0x11, 0x20, 0x09, 0x0d, 0x07, 0x10, 0x06,
];
const MACOS_DIGITS: [u16; 10] = [0x12, 0x13, 0x14, 0x15, 0x17, 0x16, 0x1a, 0x1c, 0x19, 0x1d];
const MACOS_FUNCTIONS: [u16; 20] = [
    0x7a, 0x78, 0x63, 0x76, 0x60, 0x61, 0x62, 0x64, 0x65, 0x6d, 0x67, 0x6f, 0x69, 0x6b, 0x71, 0x6a,
    0x40, 0x4f, 0x50, 0x5a,
];

/// The macOS virtual keycode for a USB HID keyboard usage, or `None` for
/// usages with no mapping. The hook reports macOS `kVK_*` keycodes on every
/// platform, so this is how a [`KeyCombo`] (which persists platform-neutral
/// HID usages) is posted and matched against hook events.
#[must_use]
pub fn hid_usage_to_macos(usage: u8) -> Option<u16> {
    match usage {
        0x04..=0x1d => MACOS_LETTERS.get(usize::from(usage - 0x04)).copied(),
        0x1e..=0x27 => MACOS_DIGITS.get(usize::from(usage - 0x1e)).copied(),
        0x3a..=0x45 => MACOS_FUNCTIONS.get(usize::from(usage - 0x3a)).copied(),
        0x68..=0x6f => MACOS_FUNCTIONS.get(usize::from(usage - 0x68 + 12)).copied(),
        0x28 => Some(0x24), // Enter
        0x29 => Some(0x35), // Escape
        0x2a => Some(0x33), // Backspace
        0x2b => Some(0x30), // Tab
        0x2c => Some(0x31), // Space
        0x2d => Some(0x1b), // -
        0x2e => Some(0x18), // =
        0x2f => Some(0x21), // [
        0x30 => Some(0x1e), // ]
        0x31 => Some(0x2a), // \
        0x33 => Some(0x29), // ;
        0x34 => Some(0x27), // '
        0x35 => Some(0x32), // `
        0x36 => Some(0x2b), // ,
        0x37 => Some(0x2f), // .
        0x38 => Some(0x2c), // /
        0x4a => Some(0x73), // Home
        0x4b => Some(0x74), // PageUp
        0x4c => Some(0x75), // Delete
        0x4d => Some(0x77), // End
        0x4e => Some(0x79), // PageDown
        0x4f => Some(0x7c), // Right
        0x50 => Some(0x7b), // Left
        0x51 => Some(0x7d), // Down
        0x52 => Some(0x7e), // Up
        _ => None,
    }
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "nutype custom validators receive a reference to the wrapped value"
)]
const fn validate_keyboard_usage(value: &u8) -> Result<(), KeyboardUsageError> {
    if matches!(
        value,
        0x04..=0x31 | 0x33..=0x38 | 0x3a..=0x45 | 0x4a..=0x52 | 0x68..=0x6f
    ) {
        Ok(())
    } else {
        Err(KeyboardUsageError(*value))
    }
}

/// A platform-neutral keyboard chord.
///
/// Human-readable formats store the canonical text chord; binary IPC stores
/// validated modifier bits and a USB HID usage.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeyCombo {
    modifiers: u8,
    key: KeyboardUsage,
}

#[derive(Serialize, Deserialize)]
struct KeyComboWire {
    modifiers: u8,
    key: KeyboardUsage,
}

impl TryFrom<KeyComboWire> for KeyCombo {
    type Error = KeyComboParseError;

    fn try_from(value: KeyComboWire) -> Result<Self, Self::Error> {
        if value.modifiers & !ALL_MODIFIERS != 0 {
            return Err(KeyComboParseError::InvalidModifiers(value.modifiers));
        }
        Ok(Self {
            modifiers: value.modifiers,
            key: value.key,
        })
    }
}

impl From<KeyCombo> for KeyComboWire {
    fn from(value: KeyCombo) -> Self {
        Self {
            modifiers: value.modifiers,
            key: value.key,
        }
    }
}

impl Serialize for KeyCombo {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if serializer.is_human_readable() {
            serializer.serialize_str(&self.rendered_label())
        } else {
            KeyComboWire {
                modifiers: self.modifiers,
                key: self.key,
            }
            .serialize(serializer)
        }
    }
}

impl<'de> Deserialize<'de> for KeyCombo {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        if deserializer.is_human_readable() {
            String::deserialize(deserializer)?
                .parse()
                .map_err(de::Error::custom)
        } else {
            Self::try_from(KeyComboWire::deserialize(deserializer)?).map_err(de::Error::custom)
        }
    }
}

impl KeyCombo {
    /// USB HID keyboard usage for the ordinary key.
    #[must_use]
    pub const fn key(&self) -> KeyboardUsage {
        self.key
    }

    /// Whether the chord includes Command/Meta (the cross-platform primary modifier).
    #[must_use]
    pub const fn has_command(&self) -> bool {
        self.modifiers & MOD_COMMAND != 0
    }

    /// Whether the chord includes Shift.
    #[must_use]
    pub const fn has_shift(&self) -> bool {
        self.modifiers & MOD_SHIFT != 0
    }

    /// Whether the chord includes Control.
    #[must_use]
    pub const fn has_control(&self) -> bool {
        self.modifiers & MOD_CONTROL != 0
    }

    /// Whether the chord includes Option/Alt.
    #[must_use]
    pub const fn has_option(&self) -> bool {
        self.modifiers & MOD_OPTION != 0
    }

    /// Whether the chord includes Super — the Linux Super / Windows logo key.
    /// Maps to Command on macOS, where Command is the primary modifier.
    #[must_use]
    pub const fn has_super(&self) -> bool {
        self.modifiers & MOD_SUPER != 0
    }

    /// Canonical user-facing chord label.
    #[must_use]
    pub fn rendered_label(&self) -> String {
        let mut parts = Vec::new();
        if self.has_command() {
            parts.push("Cmd".to_string());
        }
        if self.has_control() {
            parts.push("Ctrl".to_string());
        }
        if self.has_super() {
            parts.push("Super".to_string());
        }
        if self.has_option() {
            parts.push("Alt".to_string());
        }
        if self.has_shift() {
            parts.push("Shift".to_string());
        }
        parts.push(self.key.label());
        parts.join("+")
    }
}

/// Why a user-entered keyboard shortcut could not be parsed.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum KeyComboParseError {
    /// The shortcut field was blank.
    #[error("keyboard shortcut must not be empty")]
    Empty,
    /// The shortcut contains modifiers but no ordinary key.
    #[error("keyboard shortcut must contain a key")]
    MissingKey,
    /// More than one non-modifier key was entered.
    #[error("keyboard shortcut must contain exactly one key")]
    MultipleKeys,
    /// A modifier or key name is not supported.
    #[error("unsupported shortcut token: {0}")]
    UnknownToken(String),
    /// Serialized modifier bits contain an unknown flag.
    #[error("unsupported shortcut modifier bits: {0:#04x}")]
    InvalidModifiers(u8),
}

impl FromStr for KeyCombo {
    type Err = KeyComboParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.trim();
        if input.is_empty() {
            return Err(KeyComboParseError::Empty);
        }

        let mut modifiers = 0;
        let mut key = None;
        for raw in input.split('+') {
            let token = raw.trim();
            if token.is_empty() {
                return Err(KeyComboParseError::UnknownToken(raw.to_string()));
            }
            if let Some(modifier) = parse_modifier(token) {
                modifiers |= modifier;
                continue;
            }
            if key.is_some() {
                return Err(KeyComboParseError::MultipleKeys);
            }
            key = Some(parse_key(token)?);
        }
        let Some(key) = key else {
            return Err(KeyComboParseError::MissingKey);
        };
        Ok(Self { modifiers, key })
    }
}

fn parse_modifier(token: &str) -> Option<u8> {
    match token.to_ascii_lowercase().as_str() {
        "cmd" | "command" | "meta" | "win" => Some(MOD_COMMAND),
        "shift" => Some(MOD_SHIFT),
        "ctrl" | "control" => Some(MOD_CONTROL),
        "alt" | "option" => Some(MOD_OPTION),
        "super" => Some(MOD_SUPER),
        _ => None,
    }
}

fn parse_key(token: &str) -> Result<KeyboardUsage, KeyComboParseError> {
    let lowercase = token.to_ascii_lowercase();
    let usage = if lowercase.len() == 1 {
        let character = lowercase.chars().next().unwrap_or_default();
        match character {
            'a'..='z' => 0x04 + u8::try_from(character as u32 - 'a' as u32).unwrap_or_default(),
            '1'..='9' => 0x1e + u8::try_from(character as u32 - '1' as u32).unwrap_or_default(),
            '0' => 0x27,
            '-' => 0x2d,
            '=' => 0x2e,
            '[' => 0x2f,
            ']' => 0x30,
            '\\' => 0x31,
            ';' => 0x33,
            '\'' => 0x34,
            '`' => 0x35,
            ',' => 0x36,
            '.' => 0x37,
            '/' => 0x38,
            _ => return Err(KeyComboParseError::UnknownToken(token.to_string())),
        }
    } else if let Some(number) = lowercase
        .strip_prefix('f')
        .and_then(|number| number.parse::<u8>().ok())
    {
        match number {
            1..=12 => 0x3a + number - 1,
            13..=20 => 0x68 + number - 13,
            _ => return Err(KeyComboParseError::UnknownToken(token.to_string())),
        }
    } else {
        match lowercase.as_str() {
            "enter" | "return" => 0x28,
            "escape" | "esc" => 0x29,
            "backspace" => 0x2a,
            "tab" => 0x2b,
            "space" => 0x2c,
            "home" => 0x4a,
            "pageup" | "page-up" => 0x4b,
            "delete" => 0x4c,
            "end" => 0x4d,
            "pagedown" | "page-down" => 0x4e,
            "right" => 0x4f,
            "left" => 0x50,
            "down" => 0x51,
            "up" => 0x52,
            _ => return Err(KeyComboParseError::UnknownToken(token.to_string())),
        }
    };
    KeyboardUsage::try_from(usage).map_err(|_| KeyComboParseError::UnknownToken(token.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_modifiers_letters_and_navigation_keys() {
        let combo = "Cmd+Shift+P"
            .parse::<KeyCombo>()
            .expect("valid shortcut failed");
        assert!(combo.has_command());
        assert!(combo.has_shift());
        assert_eq!(combo.key().code(), 0x13);
        assert_eq!(combo.rendered_label(), "Cmd+Shift+P");

        let combo = "Ctrl+Alt+Left"
            .parse::<KeyCombo>()
            .expect("valid shortcut failed");
        assert!(combo.has_control());
        assert!(combo.has_option());
        assert_eq!(combo.key().code(), 0x50);
        assert_eq!(combo.rendered_label(), "Ctrl+Alt+Left");
    }

    #[test]
    fn a_uses_its_platform_neutral_hid_usage() {
        let combo = "Cmd+A".parse::<KeyCombo>().expect("valid shortcut failed");
        assert_eq!(combo.key().code(), 0x04);
        assert_eq!(combo.rendered_label(), "Cmd+A");
    }

    #[test]
    fn parses_super_modifier() {
        let combo = "Ctrl+Super+Left"
            .parse::<KeyCombo>()
            .expect("valid shortcut failed");
        assert!(combo.has_control());
        assert!(combo.has_super());
        assert!(!combo.has_command());
        assert_eq!(combo.key().code(), 0x50);
        assert_eq!(combo.rendered_label(), "Ctrl+Super+Left");

        let combo = "Super+W"
            .parse::<KeyCombo>()
            .expect("valid shortcut failed");
        assert!(combo.has_super());
        assert_eq!(combo.key().code(), 0x1a);
        assert_eq!(combo.rendered_label(), "Super+W");
    }

    #[test]
    fn rejects_missing_multiple_and_unknown_keys() {
        assert_eq!(
            "Cmd+Shift".parse::<KeyCombo>(),
            Err(KeyComboParseError::MissingKey)
        );
        assert_eq!(
            "Cmd+P+K".parse::<KeyCombo>(),
            Err(KeyComboParseError::MultipleKeys)
        );
        assert!(matches!(
            "Cmd+Hyper".parse::<KeyCombo>(),
            Err(KeyComboParseError::UnknownToken(_))
        ));
    }

    #[test]
    fn rejects_unknown_serialized_usage_and_modifier_bits() {
        // A bare `255` is not a TOML document, so the usage has to arrive in a
        // wire field — otherwise the parse fails on syntax before reaching the
        // usage guard.
        let Err(error) = toml::from_str::<KeyComboWire>("modifiers = 0\nkey = 255") else {
            panic!("usage 255 is not a supported HID keyboard usage and must be rejected")
        };
        assert!(
            error
                .to_string()
                .contains(&KeyboardUsageError(255).to_string()),
            "expected the usage guard to reject 255, got: {error}"
        );
        assert_eq!(
            KeyCombo::try_from(KeyComboWire {
                modifiers: 128,
                key: KeyboardUsage::try_from(0x04).expect("0x04 is a valid keyboard usage"),
            }),
            Err(KeyComboParseError::InvalidModifiers(128))
        );
    }

    #[test]
    fn toml_uses_the_canonical_text_chord() {
        #[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
        struct Wrapper {
            shortcut: KeyCombo,
        }

        let combo = "Cmd+Shift+P"
            .parse::<KeyCombo>()
            .expect("valid shortcut failed");
        let wrapper = Wrapper { shortcut: combo };
        let encoded = toml::to_string(&wrapper).expect("shortcut serialization failed");
        assert_eq!(encoded, "shortcut = \"Cmd+Shift+P\"\n");
        assert_eq!(toml::from_str::<Wrapper>(&encoded), Ok(wrapper));
    }

    #[test]
    fn usage_to_macos_keycode_maps_every_supported_usage() {
        // Every usage the parser accepts must have a macOS keycode, or the
        // shortcut could be configured but never fire (the hook matches in the
        // macOS keycode space).
        for usage in 0x04..=0x52 {
            if KeyboardUsage::try_from(usage).is_err() {
                continue;
            }
            let Some(keycode) = KeyboardUsage::try_from(usage)
                .expect("valid usage")
                .macos_keycode()
            else {
                panic!("usage 0x{usage:02X} is supported but has no macOS keycode");
            };
            assert!(
                KeyboardUsage::from_macos_keycode(keycode).is_some(),
                "keycode 0x{keycode:02X} must reverse-map to a usage"
            );
        }
        for usage in 0x68..=0x6f {
            let keycode = KeyboardUsage::try_from(usage)
                .expect("valid usage")
                .macos_keycode()
                .expect("F13-F20 must map");
            assert!(
                KeyboardUsage::from_macos_keycode(keycode).is_some(),
                "keycode 0x{keycode:02X} must reverse-map to a usage"
            );
        }
    }

    #[test]
    fn macos_keycode_roundtrips_through_from_macos_keycode() {
        for usage in 0x04..=0x52 {
            let Ok(usage) = KeyboardUsage::try_from(usage) else {
                continue;
            };
            let keycode = usage.macos_keycode().expect("supported usage maps");
            assert_eq!(
                KeyboardUsage::from_macos_keycode(keycode),
                Some(usage),
                "usage 0x{:02X} must roundtrip through its macOS keycode",
                usage.code(),
            );
        }
    }

    #[test]
    fn macos_keycode_pins_representative_rows() {
        assert_eq!(
            KeyboardUsage::try_from(0x04).unwrap().macos_keycode(),
            Some(0x00)
        ); // A
        assert_eq!(
            KeyboardUsage::try_from(0x13).unwrap().macos_keycode(),
            Some(0x23)
        ); // P
        assert_eq!(
            KeyboardUsage::try_from(0x50).unwrap().macos_keycode(),
            Some(0x7b)
        ); // Left
        assert_eq!(
            KeyboardUsage::try_from(0x3a).unwrap().macos_keycode(),
            Some(0x7a)
        ); // F1
        assert_eq!(
            KeyboardUsage::try_from(0x6f).unwrap().macos_keycode(),
            Some(0x5a)
        ); // F20
        assert_eq!(
            KeyboardUsage::from_macos_keycode(0x00),
            KeyboardUsage::try_from(0x04).ok()
        ); // A
        assert_eq!(
            KeyboardUsage::from_macos_keycode(0x7b),
            KeyboardUsage::try_from(0x50).ok()
        ); // Left
        assert_eq!(KeyboardUsage::from_macos_keycode(0x1234), None);
    }
}
