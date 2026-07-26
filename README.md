<div align="center">

# 🎬 Encore

**录一次，重放到下班。** — Record once, replay forever.

跨平台、可编程的键鼠宏录制/回放工具，为被批量化、重复化作业困住的打工人而生。

[![CI](https://github.com/emptysuns/encore/actions/workflows/ci.yml/badge.svg)](https://github.com/emptysuns/encore/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/emptysuns/encore)](https://github.com/emptysuns/encore/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

*Encore（安可）：观众喊一声 encore，演员就再演一遍。你把操作演一遍，Encore 替你再演一万遍。*

[中文](#中文) · [English](#english)

</div>

---

## 中文

### 它解决什么问题

每天要把 Excel 里的 500 行数据一条条粘进内部系统？每周要在同一个网页表单上重复同样的点击几百次？**Encore 把"这套动作"录下来，然后替你执行**——而且不只是死板复读：

- **🎥 录制**：全局捕获鼠标轨迹、点击、滚轮、键盘按键，精确到毫秒的时序
- **▶️ 回放**：可调速度（0.25×–8×）、循环次数、循环间隔，倒计时后开播，**F8 随时急停**
- **📋 零代码批量作业**：勾选「按行喂剪贴板」，每轮循环剪贴板自动换成数据文件的下一行——录制里那次 Ctrl+V，每轮粘出来的内容就不一样了
- **📜 可编程回放（杀手锏）**：内置 [Rhai](https://rhai.rs) 脚本引擎（语法类似 JavaScript），录制不再是死的：
  - 录制时按 **F9** 插入标记，脚本用 `play_to("宏", "m1")` 播到标记处，插入自己的逻辑（换剪贴板、调外部命令、读 CSV……）再继续播
  - 完整 API：剪贴板读写、模拟按键/组合键/点击/拖拽、读写文件、调用外部命令
- **✂️ 事件编辑**：事件列表里删除误操作、压缩鼠标轨迹、重命名标记
- **💾 宏库**：录制存成 JSON（人类可读、可手改、可进版本控制），随时载入重放
- **🖥️ 跨平台**：Windows / macOS / Linux(X11)，单文件二进制，无运行时依赖

### 安装

从 [Releases](https://github.com/emptysuns/encore/releases) 下载对应平台的压缩包，解压即用：

| 平台 | 文件 | 备注 |
|---|---|---|
| Windows x64 | `encore-*-windows-x86_64.zip` | SmartScreen 拦截时：「更多信息 → 仍要运行」 |
| macOS Apple Silicon | `encore-*-macos-arm64.tar.gz` | 首次运行：`xattr -d com.apple.quarantine encore`，并授予辅助功能权限 |
| macOS Intel | `encore-*-macos-x86_64.tar.gz` | 同上 |
| Linux x64 (X11) | `encore-*-linux-x86_64.tar.gz` | Wayland 会话不支持全局录制，请用 Xorg 会话 |

> 未签名的输入模拟类程序容易被杀软误报，介意请[自行编译](#从源码构建)。

### 三分钟上手

1. **录**：按 `F7`，把要自动化的操作做一遍（中途 `F9` 可插标记），再按 `F7` 停止
2. **看**：在「事件列表」里检查，删掉误操作，「压缩轨迹」瘦身
3. **播**：设好速度和循环次数，点「▶ 回放」。批量作业勾上「按行喂剪贴板」选择数据文件即可
4. **进阶**：「脚本」页有 4 个内置示例模板，覆盖批量粘贴、标记分段、纯脚本、CSV 填表——完整 API 见 [SCRIPTING.md](SCRIPTING.md)

**全局快捷键**：`F7` 开始/停止录制 · `F8` 紧急停止一切 · `F9` 录制中插标记

### 典型脚本

```js
// 把 data.txt 每一行粘到不同的地方去
let lines = read_lines("data.txt");
for line in lines {
    rewind("@rec");
    play_to("@rec", "m1");   // 重放：点到目标输入框（m1 是录制时按 F9 打的标记）
    set_clipboard(line);
    paste();                 // 脚本接管：粘贴本轮的内容
    play_to("@rec", "end");  // 重放：点提交，收尾
    sleep(500);
}
```

### 平台注意事项

- **macOS**：首次使用需在 系统设置 → 隐私与安全性 → **辅助功能** 中授权；F7–F9 可能需要按住 `Fn`
- **Windows**：目标程序若以管理员运行，Encore 也需要以管理员运行才能注入
- **Linux**：需要 **X11/Xorg** 会话（Wayland 的安全模型不允许全局键鼠捕获/注入，这是所有同类工具的通病；程序会检测并提示）。剪贴板喂送等功能在 XWayland 下仍可用
- 回放注入的是**真实**键鼠事件：回放时保持屏幕布局与录制时一致，手离开键鼠，记住 `F8`

### 从源码构建

```bash
# Linux 需要：libx11-dev libxtst-dev libxi-dev libxkbcommon-dev（Arch 用户开箱即用）
git clone https://github.com/emptysuns/encore && cd encore
cargo build --release        # 产物在 target/release/encore
```

### 技术选型

Rust + [rdev](https://github.com/Narsil/rdev)（全局钩子/注入）+ [egui](https://github.com/emilk/egui)（纯 Rust 跨平台 UI）+ [rhai](https://rhai.rs)（嵌入式脚本）+ [arboard](https://github.com/1Password/arboard)（剪贴板）。三平台单文件二进制、无 GC、无运行时，CI 直接交叉产出全部安装包。

### Roadmap

- [ ] 图像识别定位（找图点击，抗窗口位移）
- [ ] 点击时截图，生成操作故事板
- [ ] Wayland 支持（libei/portal 成熟后）
- [ ] 自定义快捷键、按窗口坐标系录制
- [ ] Homebrew / winget / AUR 分发

### 免责声明

Encore 在**你自己的机器**上模拟**你自己的操作**。请勿用它违反目标网站/软件的服务条款，或在未授权的系统上使用。录制数据只存在本地，不上传任何东西。

---

## English

### What is this

A cross-platform, **scriptable** keyboard & mouse macro recorder for anyone drowning in repetitive batch work:

- **Record** global mouse trajectories, clicks, wheel and keystrokes with millisecond timing; **replay** with adjustable speed (0.25×–8×), loop count and delay — `F8` panic-stops everything
- **Zero-code batch mode**: feed the clipboard line-by-line from a data file, one line per loop — the recorded Ctrl+V pastes different content every round
- **Programmable replay**: an embedded [Rhai](https://rhai.rs) engine (JS-like syntax). Drop markers with `F9` while recording, then `play_to("macro", "m1")` to interleave your own logic — swap clipboard contents, call external commands, parse CSV — mid-replay. Full API in [SCRIPTING.md](SCRIPTING.md)
- **Edit** recorded events (delete slips, compress trajectories, rename markers); **save** macros as human-readable JSON
- **Single static binary** for Windows / macOS / Linux (X11)

### Quick start

Grab a build from [Releases](https://github.com/emptysuns/encore/releases), then:

1. `F7` to record, perform the task once (`F9` drops markers), `F7` to stop
2. Inspect/trim events in the Events tab
3. Set speed & loops, hit Play — or enable the clipboard feed for batch jobs
4. For full control, use the Script tab (4 built-in example templates)

Platform notes: macOS needs the Accessibility permission (and `xattr -d com.apple.quarantine`); Windows may need "Run anyway" past SmartScreen; Linux requires an X11 session (Wayland's security model forbids global capture — the app detects and warns).

### Build from source

```bash
# Linux deps: libx11-dev libxtst-dev libxi-dev libxkbcommon-dev
cargo build --release
```

Built with Rust: rdev (global hooks) + egui (pure-Rust UI) + rhai (embedded scripting) + arboard (clipboard).

### Disclaimer

Encore simulates *your* input on *your* machine. Don't use it to violate terms of service or on systems you're not authorized to automate. Everything stays local.

## License

[MIT](LICENSE)
