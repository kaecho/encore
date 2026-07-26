use rdev::{Button, Key};

/// Parse a single key name, e.g. "ctrl", "enter", "a", "f5".
pub fn key_from_name(name: &str) -> Option<Key> {
    let n = name.trim().to_ascii_lowercase();
    let k = match n.as_str() {
        "ctrl" | "control" | "lctrl" => Key::ControlLeft,
        "rctrl" => Key::ControlRight,
        "shift" | "lshift" => Key::ShiftLeft,
        "rshift" => Key::ShiftRight,
        "alt" | "option" | "lalt" => Key::Alt,
        "altgr" | "ralt" => Key::AltGr,
        "meta" | "cmd" | "win" | "super" => Key::MetaLeft,
        "enter" | "return" => Key::Return,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "esc" | "escape" => Key::Escape,
        "backspace" => Key::Backspace,
        "delete" | "del" => Key::Delete,
        "insert" | "ins" => Key::Insert,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" | "pgup" => Key::PageUp,
        "pagedown" | "pgdn" => Key::PageDown,
        "up" => Key::UpArrow,
        "down" => Key::DownArrow,
        "left" => Key::LeftArrow,
        "right" => Key::RightArrow,
        "capslock" => Key::CapsLock,
        "printscreen" => Key::PrintScreen,
        "scrolllock" => Key::ScrollLock,
        "pause" => Key::Pause,
        "numlock" => Key::NumLock,
        "minus" | "-" => Key::Minus,
        "equal" | "=" => Key::Equal,
        "comma" | "," => Key::Comma,
        "dot" | "period" | "." => Key::Dot,
        "slash" | "/" => Key::Slash,
        "backslash" | "\\" => Key::BackSlash,
        "semicolon" | ";" => Key::SemiColon,
        "quote" | "'" => Key::Quote,
        "backquote" | "grave" | "`" => Key::BackQuote,
        "leftbracket" | "[" => Key::LeftBracket,
        "rightbracket" | "]" => Key::RightBracket,
        _ => {
            if let Some(rest) = n.strip_prefix('f') {
                if let Ok(num) = rest.parse::<u8>() {
                    return fkey(num);
                }
            }
            if n.chars().count() == 1 {
                let c = n.chars().next().unwrap();
                return match c {
                    'a'..='z' => Some(letter(c)),
                    '0'..='9' => Some(digit(c)),
                    _ => None,
                };
            }
            return None;
        }
    };
    Some(k)
}

/// Parse "ctrl+shift+a" into keys in press order.
pub fn parse_combo(combo: &str) -> Result<Vec<Key>, String> {
    let parts: Vec<&str> = combo
        .split('+')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.is_empty() {
        return Err(format!("empty key combo: {combo:?}"));
    }
    parts
        .iter()
        .map(|p| key_from_name(p).ok_or_else(|| format!("unknown key {p:?} in combo {combo:?}")))
        .collect()
}

pub fn button_from_name(name: &str) -> Option<Button> {
    match name.trim().to_ascii_lowercase().as_str() {
        "left" | "l" => Some(Button::Left),
        "right" | "r" => Some(Button::Right),
        "middle" | "m" => Some(Button::Middle),
        _ => None,
    }
}

fn letter(c: char) -> Key {
    match c {
        'a' => Key::KeyA,
        'b' => Key::KeyB,
        'c' => Key::KeyC,
        'd' => Key::KeyD,
        'e' => Key::KeyE,
        'f' => Key::KeyF,
        'g' => Key::KeyG,
        'h' => Key::KeyH,
        'i' => Key::KeyI,
        'j' => Key::KeyJ,
        'k' => Key::KeyK,
        'l' => Key::KeyL,
        'm' => Key::KeyM,
        'n' => Key::KeyN,
        'o' => Key::KeyO,
        'p' => Key::KeyP,
        'q' => Key::KeyQ,
        'r' => Key::KeyR,
        's' => Key::KeyS,
        't' => Key::KeyT,
        'u' => Key::KeyU,
        'v' => Key::KeyV,
        'w' => Key::KeyW,
        'x' => Key::KeyX,
        'y' => Key::KeyY,
        'z' => Key::KeyZ,
        _ => unreachable!(),
    }
}

fn digit(c: char) -> Key {
    match c {
        '0' => Key::Num0,
        '1' => Key::Num1,
        '2' => Key::Num2,
        '3' => Key::Num3,
        '4' => Key::Num4,
        '5' => Key::Num5,
        '6' => Key::Num6,
        '7' => Key::Num7,
        '8' => Key::Num8,
        '9' => Key::Num9,
        _ => unreachable!(),
    }
}

fn fkey(num: u8) -> Option<Key> {
    Some(match num {
        1 => Key::F1,
        2 => Key::F2,
        3 => Key::F3,
        4 => Key::F4,
        5 => Key::F5,
        6 => Key::F6,
        7 => Key::F7,
        8 => Key::F8,
        9 => Key::F9,
        10 => Key::F10,
        11 => Key::F11,
        12 => Key::F12,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combos() {
        assert_eq!(
            parse_combo("ctrl+shift+a").unwrap(),
            vec![Key::ControlLeft, Key::ShiftLeft, Key::KeyA]
        );
        assert_eq!(
            parse_combo("Cmd+V").unwrap(),
            vec![Key::MetaLeft, Key::KeyV]
        );
        assert_eq!(parse_combo("F5").unwrap(), vec![Key::F5]);
        assert_eq!(parse_combo(" enter ").unwrap(), vec![Key::Return]);
        assert!(parse_combo("ctrl+banana").is_err());
        assert!(parse_combo("").is_err());
    }

    #[test]
    fn singles() {
        assert_eq!(key_from_name("f"), Some(Key::KeyF));
        assert_eq!(key_from_name("f12"), Some(Key::F12));
        assert_eq!(key_from_name("f13"), None);
        assert_eq!(key_from_name("7"), Some(Key::Num7));
        assert_eq!(key_from_name("."), Some(Key::Dot));
        assert_eq!(key_from_name("漢"), None);
    }

    #[test]
    fn buttons() {
        assert_eq!(button_from_name("left"), Some(Button::Left));
        assert_eq!(button_from_name("RIGHT"), Some(Button::Right));
        assert_eq!(button_from_name("x2"), None);
    }
}
