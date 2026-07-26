# Changelog

All notable changes to Encore are documented here. The format is based on [Keep a Changelog](https://keepachangelog.com/).

## [0.2.0] - 2026-07-26

### Added

- **Automation rules** (Automation tab): no-code programmable replay. Triggers — loop start, marker reached, after a copy chord (Ctrl/Cmd+C or X), before a paste chord (Ctrl/Cmd+V). Actions — transform the clipboard (literal replace, regex replace, prefix, suffix, trim, uppercase, lowercase), set the clipboard from the data file line, type fixed text or a data-line column, wait, call a script function. Rules are ordered, individually toggleable, and persisted.
- Copy/paste chord detection during direct playback, with timing compensation so rule execution does not rush subsequent events.
- Built-in demo macros (`demo-typing`, `demo-copy-paste`, `demo-duplicate-line`): keyboard-only, platform-aware modifier keys, installed on first run and via a library button; descriptions shown on hover.
- Light/dark theme toggle, persisted.
- `F10` pointer-position picker (idle mode): copies "x, y" to the clipboard.
- `regex_replace(text, pattern, rep)` script function.
- Empty-state guidance in the Events tab; sample-rules button in the Automation tab.
- `README.zh-CN.md`; English-first documentation.

### Changed

- README is now English by default and free of emoji; Chinese documentation moved to `README.zh-CN.md`; SCRIPTING.md rewritten in English.
- Clipboard feed, rules and data file share one data source; loop count caps to the data length when "stop when lines run out" is enabled.

## [0.1.0] - 2026-07-26

Initial release: global input recording with markers, variable-speed looped replay with a global panic stop, zero-code clipboard feed, Rhai scripting (`play_to` segmented replay, clipboard/keyboard/mouse/file/command API), event editing, JSON macro library, bilingual egui UI, CI-built binaries for Windows, macOS (arm64 and x86_64) and Linux.
