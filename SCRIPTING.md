# Encore Scripting Guide

Encore embeds the [Rhai](https://rhai.rs) scripting engine — JavaScript-like syntax (`let`, `for`, `if`, functions, `` `${}` `` string interpolation). Scripts run from the Script tab; `F8` aborts anything, including infinite loops.

Prefer no code? Most batch jobs are covered by the clipboard feed (top bar) and the Automation tab's rules; scripting is the third level for logic that outgrows them. 中文用户：README 的中文版见 [README.zh-CN.md](README.zh-CN.md)，应用内「帮助」页有中文速查。

## Core concepts

- **Macro** — one recording. The live recording buffer is named **`"@rec"`**; saved macros are referenced by their library name.
- **Marker** — a named anchor dropped with `F9` while recording (`m1`, `m2`, ... — renameable in the Events tab). `play_to` plays up to a marker and returns, letting your code take over before replay continues.
- **Speed** — `play`/`play_to` use the speed setting from the UI; change it with `set_speed()`.
- Each macro has an independent **replay cursor**: `play_to` continues from it, `rewind` resets it. `play` always plays the whole macro and does not touch the cursor.
- **Rules bridge** — automation rules can call `fn name() { ... }` functions you define in the Script tab (action "call script function"), with the full API below available inside.

## API

### Macro playback

| Function | Description |
|---|---|
| `play(name)` | Replay a whole macro. `play("@rec")` plays the buffer |
| `rewind(name)` | Reset the macro's replay cursor to the start |
| `play_to(name, "m1")` | Play from the cursor up to and including marker `m1` |
| `play_to(name, "end")` | Play from the cursor to the end |
| `macros()` | Array of available macro names |
| `markers(name)` | Array of marker names inside a macro |
| `set_speed(x)` | Set the replay speed factor (0.05–20) |

### Clipboard and text

| Function | Description |
|---|---|
| `set_clipboard(s)` | Write the clipboard |
| `get_clipboard()` | Read the clipboard |
| `paste()` | Press Ctrl+V (Cmd+V on macOS) |
| `type_text(s)` | Type arbitrary text via clipboard+paste; handles CJK and any layout, overwrites the clipboard |
| `regex_replace(text, pattern, rep)` | Regex substitution, returns the new string |

### Keyboard

| Function | Description |
|---|---|
| `press("ctrl+shift+a")` | Press and release a chord. Key names: `a`-`z`, `0`-`9`, `f1`-`f12`, `enter`, `tab`, `esc`, `space`, `backspace`, `delete`, `home`, `end`, `pageup`, `pagedown`, `up/down/left/right`, `ctrl`, `shift`, `alt`, `meta`/`cmd`/`win`, punctuation names |
| `key_down("shift")` / `key_up("shift")` | Hold and release individual keys |

### Mouse

| Function | Description |
|---|---|
| `move_mouse(x, y)` | Move to absolute screen coordinates (pixels; press `F10` while idle to capture a position) |
| `click(x, y)` / `click(x, y, "right")` | Move and click (`left`, `right`, `middle`) |
| `double_click(x, y)` | Double click |
| `mouse_down("left")` / `mouse_up("left")` | Press and release (drag = down, move, up) |
| `wheel(dy)` / `wheel(dx, dy)` | Scroll (lines; negative = down) |

### Files and external commands

| Function | Description |
|---|---|
| `read_lines(path)` | Read a file as an array of non-empty lines |
| `read_file(path)` | Read a whole file as a string |
| `write_file(path, s)` | Write a file (creates parent dirs) |
| `run_cmd(s)` | Run a shell command (`sh -c` / `cmd /C`), returns stdout; non-zero exit raises an error |

Relative paths resolve against the "script working dir" setting.

### Misc

| Function | Description |
|---|---|
| `sleep(ms)` | Wait (interruptible by F8) |
| `log(v)` / `print(v)` | Write to the log panel |

## Full example

```js
// Fill a form from CSV, one row per iteration.
// Record with an F9 marker "m1" placed right after focusing the first field.
let rows = read_lines("people.csv");
let done = 0;
for row in rows {
    let cols = row.split(",");
    rewind("@rec");
    play_to("@rec", "m1");
    for c in cols {
        type_text(c.trim());
        press("tab");
        sleep(100);
    }
    play_to("@rec", "end");
    done += 1;
    log(`progress: ${done}/${rows.len()}`);
    sleep(400);
}
```

More examples live in [`examples/`](examples/) and behind the "insert example" menu in the Script tab.

## Tips

- Need coordinates? Record a quick throwaway macro and read them off the Events tab, or press `F10` while idle to copy the pointer position.
- Leave `sleep()` calls between iterations — target applications need time to react; increase them for web pages and slow software.
- `run_cmd` connects external tooling into the flow: `let data = run_cmd("python3 transform.py");`
- Script errors report line numbers; `F8` is always the way out.
