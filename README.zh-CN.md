# Encore

**录一次，重放到下班。** 跨平台、可编程的键鼠宏录制/回放工具，为被批量化、重复化作业困住的打工人而生。

[![CI](https://github.com/emptysuns/encore/actions/workflows/ci.yml/badge.svg)](https://github.com/emptysuns/encore/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/emptysuns/encore)](https://github.com/emptysuns/encore/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[English](README.md) | 简体中文

*Encore（安可）：观众喊一声 encore，演出就再来一遍。你把操作演一遍，Encore 替你演到下班。*

---

## 概述

每天把 Excel 里 500 行数据一条条粘进内部系统；每周在同一个网页表单上重复几百次同样的点击。Encore 把这套操作录制成精确的输入事件流，随时替你重放——并且回放是**三个层次可编程**的：同一份录制，每一轮可以产出不同的内容。

## 功能

- **录制** — 全局捕获鼠标轨迹、点击、滚轮、键盘，毫秒级时序；录制途中按 `F9` 插入命名标记；轨迹自动抽稀但点击落点保持精确
- **回放** — 变速（0.25x–8x）、循环次数/间隔、开播倒计时、实时进度，`F8` 全局急停
- **层次一（零代码）剪贴板喂送** — 指定数据文件后，每轮循环剪贴板自动换成下一行，录制里的 Ctrl+V 每轮粘出不同内容
- **层次二（零代码）自动化规则** — 在 UI 里用下拉框搭规则，不写一行代码。Encore 会识别录制中的复制/粘贴组合键（Ctrl/Cmd+C、X、V）和标记，在准确的时机触发规则：
  - *当*：循环开始 / 到达标记 / 复制之后 / 粘贴之前
  - *执行*：变换剪贴板（替换、正则、前后缀、去空白、大小写）、剪贴板取数据行、输入固定文本或 CSV 列、等待、调用脚本函数
  - 例：规则「复制之后 → 正则替换 `\d{4}` → `####`」，回放时每次粘贴出来的数字都被打码——录制本身不用改
- **层次三（完整脚本）** — 内置 [Rhai](https://rhai.rs) 引擎（类 JavaScript 语法）：`play_to(宏, 标记)` 分段重放、直接驱动键鼠、读写文件、调用外部命令。见 [SCRIPTING.md](SCRIPTING.md)
- **事件编辑** — 检查录制、删除误操作、压缩轨迹、重命名标记
- **宏库** — 录制以人类可读的 JSON 存储；内置纯键盘演示宏，任何机器都能直接回放
- **专业化 UI** — 明暗主题、中英双语、空状态引导、`F10` 拾取鼠标坐标
- **单文件二进制**，Windows / macOS / Linux (X11)，无运行时依赖

## 安装

从 [Releases](https://github.com/emptysuns/encore/releases) 下载对应平台压缩包解压即用：

| 平台 | 文件 | 备注 |
|---|---|---|
| Windows x64 | `encore-*-windows-x86_64.zip` | SmartScreen 拦截时选「更多信息 → 仍要运行」 |
| macOS Apple Silicon | `encore-*-macos-arm64.tar.gz` | 先 `xattr -d com.apple.quarantine encore`，并授予辅助功能权限 |
| macOS Intel | `encore-*-macos-x86_64.tar.gz` | 同上 |
| Linux x64 | `encore-*-linux-x86_64.tar.gz` | 需要 X11/Xorg 会话 |

未签名的输入模拟类程序偶尔会被杀软误报，介意请从源码自行编译。

## 三分钟上手

1. 按 `F7`，把要自动化的操作做一遍（想插手的位置按 `F9` 打标记），再按 `F7` 停止
2. 在「事件列表」检查：删误操作、压缩轨迹
3. 设好速度/循环，点「回放」；任何时候 `F8` 都能立即停下
4. 批量作业：顶部勾选剪贴板喂送，或到「自动化」页添加规则
5. 试试内置演示：在任意编辑器选中一段文字，加规则「复制之后 → 变换剪贴板：转大写」，回放宏库里的 `demo-copy-paste`

全局快捷键：`F7` 录制/停止 · `F8` 急停 · `F9` 录制中插标记 · `F10` 空闲时拾取坐标

## 可编程回放实战

录制里有一次复制操作，回放时想在粘贴前改写复制到的文本：

- **不写代码**：自动化页 → *当：复制之后* → *执行：变换剪贴板* → 添加步骤（替换/正则/前后缀/大小写）。搞定。
- **写脚本**（逻辑复杂到下拉框装不下时）：

```js
// 播到标记处接管，然后播完剩余部分
let lines = read_lines("data.txt");
for line in lines {
    rewind("@rec");
    play_to("@rec", "m1");      // 标记前录制的点击
    set_clipboard(line);
    paste();
    play_to("@rec", "end");     // 标记后录制的点击
    sleep(500);
}
```

规则还能调用脚本函数（在「脚本」页定义 `fn my_fn() { ... }`，规则里选「调用脚本函数」），两个层次可以打通。

## 平台说明

- **macOS** — 首次运行需在 系统设置 → 隐私与安全性 中授予辅助功能权限；F7–F10 可能需要按住 Fn
- **Windows** — 以管理员运行的目标程序，需要 Encore 也以管理员运行才能注入
- **Linux** — 需要 X11/Xorg 会话。Wayland 的安全模型不允许普通应用做全局键鼠捕获/注入（所有同类工具皆如此）；Encore 会检测并提示。`encore --check` 可打印诊断
- 回放注入的是真实键鼠输入：回放期间手离开键鼠，保持屏幕布局与录制时一致，记住 `F8`

## 从源码构建

```bash
# Linux 构建依赖：libx11-dev libxtst-dev libxi-dev libxkbcommon-dev（Arch 开箱即用）
cargo build --release        # 产物在 target/release/encore
```

技术栈：Rust + rdev（全局钩子/注入）+ egui（纯 Rust UI）+ rhai（嵌入式脚本）+ arboard（剪贴板）+ regex（规则变换）。

## 路线图

- 图像识别定位（找图点击，抗窗口位移）
- 录制截图故事板
- Wayland 支持（libei/portal 成熟后）
- 自定义快捷键、按窗口坐标系
- Homebrew / winget / AUR 分发

## 免责声明

Encore 在你自己的机器上模拟你自己的操作。请勿用于违反目标网站/软件的服务条款，或在未授权的系统上使用。所有数据仅存本地，不上传任何内容。

## 许可

[MIT](LICENSE)
