# Encore 脚本手册 / Scripting Guide

Encore 内置 [Rhai](https://rhai.rs) 脚本引擎，语法类似 JavaScript（`let`、`for`、`if`、函数、字符串插值 `` `${}` ``）。脚本在「脚本」页编写运行，`F8` 随时中止（包括死循环）。

Encore embeds the [Rhai](https://rhai.rs) scripting engine — JS-like syntax (`let`, `for`, `if`, functions, `` `${}` `` string interpolation). Run scripts from the Script tab; `F8` aborts anything, including infinite loops.

## 核心概念 / Core concepts

- **宏 (macro)**：一段录制。当前录制缓冲区叫 **`"@rec"`**；保存进宏库后用保存名引用。
- **标记 (marker)**：录制时按 `F9` 插入的命名锚点（`m1`、`m2`…，可在事件列表重命名）。它是"可编程回放"的关键：`play_to` 播到标记处返回，你的代码接管，然后继续播。
- **速度**：脚本内的 `play`/`play_to` 使用 UI 上的速度设置，可用 `set_speed()` 动态改。
- 每个宏有一个独立的**播放光标**：`play_to` 从光标处继续，`rewind` 归零。`play` 整段播放，不动光标。

## API

### 宏回放 / Macro playback

| 函数 | 说明 |
|---|---|
| `play(name)` | 完整重放宏。`play("@rec")` 播当前缓冲区 |
| `rewind(name)` | 把该宏的播放光标重置到开头 |
| `play_to(name, "m1")` | 从光标处播放到标记 `m1`（含），光标停在标记后 |
| `play_to(name, "end")` | 从光标处播放到末尾 |
| `macros()` | 返回所有可用宏名的数组 |
| `markers(name)` | 返回该宏里所有标记名的数组 |
| `set_speed(x)` | 设置回放速度倍率（0.05–20） |

### 剪贴板与文本 / Clipboard & text

| 函数 | 说明 |
|---|---|
| `set_clipboard(s)` | 写剪贴板 |
| `get_clipboard()` | 读剪贴板，返回字符串 |
| `paste()` | 按下 Ctrl+V（macOS 为 Cmd+V） |
| `type_text(s)` | 输入任意文本（实现：剪贴板+粘贴，支持中文/任意布局；会覆盖剪贴板） |

### 键盘 / Keyboard

| 函数 | 说明 |
|---|---|
| `press("ctrl+shift+a")` | 按下并释放组合键。键名：`a`-`z` `0`-`9` `f1`-`f12` `enter` `tab` `esc` `space` `backspace` `delete` `home` `end` `pageup` `pagedown` `up/down/left/right` `ctrl` `shift` `alt` `meta/cmd/win` 及标点名 |
| `key_down("shift")` / `key_up("shift")` | 单独按下/释放（配合实现按住操作） |

### 鼠标 / Mouse

| 函数 | 说明 |
|---|---|
| `move_mouse(x, y)` | 移动到屏幕绝对坐标（像素） |
| `click(x, y)` / `click(x, y, "right")` | 移动并点击（`left`/`right`/`middle`） |
| `double_click(x, y)` | 双击 |
| `mouse_down("left")` / `mouse_up("left")` | 按下/释放（拖拽：down → move → up） |
| `wheel(dy)` / `wheel(dx, dy)` | 滚轮（行数，向下为负） |

### 文件与外部命令 / Files & external commands

| 函数 | 说明 |
|---|---|
| `read_lines(path)` | 按行读文件，跳过空行，返回数组 |
| `read_file(path)` | 读整个文件为字符串 |
| `write_file(path, s)` | 写文件（自动建目录） |
| `run_cmd(s)` | 执行 shell 命令（`sh -c` / `cmd /C`），返回 stdout；非零退出则报错 |

相对路径基于设置里的「脚本工作目录」解析。/ Relative paths resolve against the "script working dir" setting.

### 其他 / Misc

| 函数 | 说明 |
|---|---|
| `sleep(ms)` | 等待（可被 F8 中断） |
| `log(v)` / `print(v)` | 输出到日志面板 |

## 完整示例 / Full example

```js
// 从 CSV 读数据，逐行填表提交；record with F9-marker "m1" at the first field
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

更多示例见 [`examples/`](examples/)（UI 的「插入示例…」也内置了它们）。

## 提示 / Tips

- 想拿屏幕坐标？随手录一段，事件列表里 `move`/`mouse↓` 事件就有坐标。
- 循环里务必留 `sleep()` 给目标程序反应时间；网页/慢软件适当加大。
- `run_cmd` 可以把 Python/jq 等接进流程：`let data = run_cmd("python3 transform.py");`
- 脚本报错会显示行号；`F8` 永远是你的后悔药。
