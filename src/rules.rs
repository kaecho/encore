use regex::Regex;
use serde::{Deserialize, Serialize};

/// A no-code automation rule: when a trigger fires during direct playback,
/// run the action. Configured entirely from the Automation tab.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub trigger: Trigger,
    pub action: Action,
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Trigger {
    /// At the start of every loop iteration.
    LoopStart,
    /// When playback reaches a marker. Empty name matches any marker.
    Marker {
        #[serde(default)]
        name: String,
    },
    /// Right after a recorded copy/cut chord (Ctrl/Cmd+C or +X) completes.
    AfterCopy,
    /// Right before a recorded paste chord (Ctrl/Cmd+V) is injected.
    BeforePaste,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    /// Set the clipboard to the current loop's line of the data file.
    SetClipboardLine,
    SetClipboardText {
        text: String,
    },
    /// Rewrite whatever is in the clipboard through an ordered list of ops.
    TransformClipboard {
        ops: Vec<TextOp>,
    },
    TypeText {
        text: String,
    },
    /// Split the current data line by `sep` and type column `index`.
    TypeDataColumn {
        sep: String,
        index: usize,
    },
    Wait {
        ms: u64,
    },
    /// Call `fn name()` defined in the Script tab (full script API available).
    ScriptFn {
        name: String,
    },
}

impl Action {
    pub fn needs_data(&self) -> bool {
        matches!(
            self,
            Action::SetClipboardLine | Action::TypeDataColumn { .. }
        )
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum TextOp {
    Replace { from: String, to: String },
    RegexReplace { pattern: String, to: String },
    Prefix { text: String },
    Suffix { text: String },
    Trim,
    Uppercase,
    Lowercase,
}

pub fn apply_ops(input: &str, ops: &[TextOp]) -> Result<String, String> {
    let mut text = input.to_string();
    for op in ops {
        text = match op {
            TextOp::Replace { from, to } => {
                if from.is_empty() {
                    text
                } else {
                    text.replace(from.as_str(), to)
                }
            }
            TextOp::RegexReplace { pattern, to } => {
                let re =
                    Regex::new(pattern).map_err(|e| format!("invalid regex {pattern:?}: {e}"))?;
                re.replace_all(&text, to.as_str()).into_owned()
            }
            TextOp::Prefix { text: p } => format!("{p}{text}"),
            TextOp::Suffix { text: s } => format!("{text}{s}"),
            TextOp::Trim => text.trim().to_string(),
            TextOp::Uppercase => text.to_uppercase(),
            TextOp::Lowercase => text.to_lowercase(),
        };
    }
    Ok(text)
}

// ---- UI index mapping (keeps the combo-box code in ui.rs thin) ----

pub fn trigger_index(t: &Trigger) -> usize {
    match t {
        Trigger::LoopStart => 0,
        Trigger::Marker { .. } => 1,
        Trigger::AfterCopy => 2,
        Trigger::BeforePaste => 3,
    }
}

pub fn default_trigger(i: usize) -> Trigger {
    match i {
        1 => Trigger::Marker {
            name: String::new(),
        },
        2 => Trigger::AfterCopy,
        3 => Trigger::BeforePaste,
        _ => Trigger::LoopStart,
    }
}

pub fn action_index(a: &Action) -> usize {
    match a {
        Action::TransformClipboard { .. } => 0,
        Action::SetClipboardLine => 1,
        Action::SetClipboardText { .. } => 2,
        Action::TypeText { .. } => 3,
        Action::TypeDataColumn { .. } => 4,
        Action::Wait { .. } => 5,
        Action::ScriptFn { .. } => 6,
    }
}

pub fn default_action(i: usize) -> Action {
    match i {
        1 => Action::SetClipboardLine,
        2 => Action::SetClipboardText {
            text: String::new(),
        },
        3 => Action::TypeText {
            text: String::new(),
        },
        4 => Action::TypeDataColumn {
            sep: ",".into(),
            index: 0,
        },
        5 => Action::Wait { ms: 300 },
        6 => Action::ScriptFn {
            name: "my_fn".into(),
        },
        _ => Action::TransformClipboard {
            ops: vec![TextOp::Replace {
                from: String::new(),
                to: String::new(),
            }],
        },
    }
}

pub fn op_index(o: &TextOp) -> usize {
    match o {
        TextOp::Replace { .. } => 0,
        TextOp::RegexReplace { .. } => 1,
        TextOp::Prefix { .. } => 2,
        TextOp::Suffix { .. } => 3,
        TextOp::Trim => 4,
        TextOp::Uppercase => 5,
        TextOp::Lowercase => 6,
    }
}

pub fn default_op(i: usize) -> TextOp {
    match i {
        1 => TextOp::RegexReplace {
            pattern: String::new(),
            to: String::new(),
        },
        2 => TextOp::Prefix {
            text: String::new(),
        },
        3 => TextOp::Suffix {
            text: String::new(),
        },
        4 => TextOp::Trim,
        5 => TextOp::Uppercase,
        6 => TextOp::Lowercase,
        _ => TextOp::Replace {
            from: String::new(),
            to: String::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ops_chain() {
        let ops = vec![
            TextOp::Trim,
            TextOp::Replace {
                from: "订单".into(),
                to: "order".into(),
            },
            TextOp::Prefix { text: "[".into() },
            TextOp::Suffix { text: "]".into() },
            TextOp::Uppercase,
        ];
        assert_eq!(apply_ops("  订单 a-1 ", &ops).unwrap(), "[ORDER A-1]");
    }

    #[test]
    fn regex_op() {
        let ops = vec![TextOp::RegexReplace {
            pattern: r"\d+".into(),
            to: "#".into(),
        }];
        assert_eq!(apply_ops("a1b22c333", &ops).unwrap(), "a#b#c#");
        assert!(apply_ops(
            "x",
            &[TextOp::RegexReplace {
                pattern: "(".into(),
                to: "".into()
            }]
        )
        .is_err());
    }

    #[test]
    fn empty_replace_is_noop() {
        let ops = vec![TextOp::Replace {
            from: String::new(),
            to: "zzz".into(),
        }];
        assert_eq!(apply_ops("abc", &ops).unwrap(), "abc");
    }

    #[test]
    fn needs_data() {
        assert!(Action::SetClipboardLine.needs_data());
        assert!(Action::TypeDataColumn {
            sep: ",".into(),
            index: 1
        }
        .needs_data());
        assert!(!Action::Wait { ms: 1 }.needs_data());
    }

    #[test]
    fn serde_roundtrip() {
        let rules = vec![
            Rule {
                enabled: true,
                trigger: Trigger::AfterCopy,
                action: Action::TransformClipboard {
                    ops: vec![
                        TextOp::RegexReplace {
                            pattern: "a".into(),
                            to: "b".into(),
                        },
                        TextOp::Trim,
                    ],
                },
            },
            Rule {
                enabled: false,
                trigger: Trigger::Marker { name: "m1".into() },
                action: Action::TypeDataColumn {
                    sep: ",".into(),
                    index: 2,
                },
            },
        ];
        let json = serde_json::to_string(&rules).unwrap();
        let back: Vec<Rule> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, rules);
    }

    #[test]
    fn index_mapping_is_consistent() {
        for i in 0..4 {
            assert_eq!(trigger_index(&default_trigger(i)), i);
        }
        for i in 0..7 {
            assert_eq!(action_index(&default_action(i)), i);
            assert_eq!(op_index(&default_op(i)), i);
        }
    }
}
