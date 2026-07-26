/// UI strings. One struct, two consts — the compiler keeps both languages in sync.
pub struct Tr {
    pub subtitle: &'static str,
    pub record: &'static str,
    pub stop_record: &'static str,
    pub play: &'static str,
    pub stop: &'static str,
    pub run_script: &'static str,
    pub speed: &'static str,
    pub loops: &'static str,
    pub loop_delay: &'static str,
    pub countdown: &'static str,
    pub feed: &'static str,
    pub feed_path_hint: &'static str,
    pub feed_stop: &'static str,
    pub library: &'static str,
    pub refresh: &'static str,
    pub load: &'static str,
    pub delete: &'static str,
    pub save: &'static str,
    pub save_name_hint: &'static str,
    pub confirm: &'static str,
    pub cancel: &'static str,
    pub tab_events: &'static str,
    pub tab_script: &'static str,
    pub tab_help: &'static str,
    pub log_title: &'static str,
    pub clear: &'static str,
    pub sel_all: &'static str,
    pub sel_none: &'static str,
    pub del_sel: &'static str,
    pub compress: &'static str,
    pub clear_buf: &'static str,
    pub rename_marker: &'static str,
    pub apply: &'static str,
    pub script_path_hint: &'static str,
    pub load_file: &'static str,
    pub save_file: &'static str,
    pub examples: &'static str,
    pub st_idle: &'static str,
    pub st_rec_cd: &'static str,
    pub st_rec: &'static str,
    pub st_play_cd: &'static str,
    pub st_play: &'static str,
    pub st_script: &'static str,
    pub listener_err: &'static str,
    pub listener_hint: &'static str,
    pub wayland_warn: &'static str,
    pub settings: &'static str,
    pub record_moves: &'static str,
    pub move_gap: &'static str,
    pub trim_lead: &'static str,
    pub language: &'static str,
    pub workdir: &'static str,
    pub workdir_hint: &'static str,
    pub buffer_label: &'static str,
    pub events_suffix: &'static str,
    pub macros_dir_label: &'static str,
    pub ex_batch: &'static str,
    pub ex_markers: &'static str,
    pub ex_pure: &'static str,
    pub ex_csv: &'static str,
    pub help_text: &'static str,
}

pub const EN: Tr = Tr {
    subtitle: "record once, replay forever",
    record: "●  Record (F7)",
    stop_record: "■  Stop recording (F7)",
    play: "▶  Play buffer",
    stop: "■  Stop (F8)",
    run_script: "▶  Run script",
    speed: "speed",
    loops: "loops",
    loop_delay: "loop delay (ms)",
    countdown: "countdown (s)",
    feed: "Feed clipboard line-by-line from file, one line per loop",
    feed_path_hint: "path to data file (one item per line)…",
    feed_stop: "stop when lines run out",
    library: "Macro library",
    refresh: "↻ refresh",
    load: "Load → buffer",
    delete: "Delete",
    save: "Save",
    save_name_hint: "macro name…",
    confirm: "confirm?",
    cancel: "cancel",
    tab_events: "Events",
    tab_script: "Script",
    tab_help: "Help",
    log_title: "Log",
    clear: "clear",
    sel_all: "select all",
    sel_none: "select none",
    del_sel: "delete selected",
    compress: "compress moves",
    clear_buf: "clear buffer",
    rename_marker: "rename marker:",
    apply: "apply",
    script_path_hint: "script file path…",
    load_file: "Load",
    save_file: "Save",
    examples: "insert example…",
    st_idle: "idle — F7 to record",
    st_rec_cd: "recording starts in",
    st_rec: "RECORDING",
    st_play_cd: "playback starts in",
    st_play: "PLAYING",
    st_script: "SCRIPT RUNNING",
    listener_err: "Global input listener failed: ",
    listener_hint: "macOS: grant Accessibility permission (System Settings → Privacy & Security → Accessibility), then restart. Linux: an X11/Xorg session is required.",
    wayland_warn: "Wayland session detected — global recording/replay does not work under Wayland. Log out and choose an \"Xorg / X11\" session for full functionality.",
    settings: "⚙ Settings",
    record_moves: "record mouse trajectory",
    move_gap: "trajectory sampling gap (ms)",
    trim_lead: "trim leading idle time on stop",
    language: "语言 / language",
    workdir: "script working dir",
    workdir_hint: "base dir for relative paths in scripts…",
    buffer_label: "buffer",
    events_suffix: "events",
    macros_dir_label: "stored in:",
    ex_batch: "01 batch paste (feed lines + replay)",
    ex_markers: "02 markers (play_to segments)",
    ex_pure: "03 pure scripting (no recording)",
    ex_csv: "04 CSV form filling",
    help_text: r#"WORKFLOW
  1. Press F7 (or the Record button) and perform the task once.
     Press F9 anytime to drop a marker (m1, m2, …) you can script against.
  2. Press F7 again to stop. Inspect/trim the events in the Events tab.
  3. Replay: set speed / loops and press Play.
     For batch jobs, enable "Feed clipboard from file" — each loop gets the
     next line of your data file in the clipboard, so a recorded Ctrl+V
     pastes different content every round. No code needed.
  4. Need more control? Write a script in the Script tab (Rhai language,
     JavaScript-like). Save recordings to the library first, then drive
     them from the script.

HOTKEYS (global)
  F7  start/stop recording        F9  insert marker while recording
  F8  panic stop — aborts recording, playback and scripts

SCRIPT API (full reference: SCRIPTING.md in the repo)
  play(name)                 replay a macro ("@rec" = current buffer)
  rewind(name)               reset the play_to cursor
  play_to(name, "m1"|"end")  play up to & incl. a marker, then return
  set_clipboard(s) / get_clipboard() / paste() / type_text(s)
  press("ctrl+shift+a")  key_down/key_up("k")
  click(x, y[, "right"])  double_click(x, y)  move_mouse(x, y)
  mouse_down/mouse_up("left")  wheel([dx,] dy)
  sleep(ms)  set_speed(x)  log(v)  print(v)
  read_lines(path)  read_file(path)  write_file(path, s)  run_cmd(s)
  macros()  markers(name)

NOTES
  · Playback injects real input — keep your hands off during a run; F8 stops.
  · Coordinates are absolute screen pixels: same screen layout on replay.
  · type_text() works via clipboard+paste, so it handles CJK & any layout,
    but it overwrites the clipboard.
  · macOS: F7–F9 may need the Fn key or "Use F1, F2… as standard function
    keys" enabled; grant Accessibility permission on first run.
  · Windows: apps running as administrator only accept injected input if
    Encore also runs as administrator."#,
};

pub const ZH: Tr = Tr {
    subtitle: "录一次，重放到下班",
    record: "●  录制 (F7)",
    stop_record: "■  停止录制 (F7)",
    play: "▶  回放缓冲区",
    stop: "■  停止 (F8)",
    run_script: "▶  运行脚本",
    speed: "速度",
    loops: "循环次数",
    loop_delay: "循环间隔 (ms)",
    countdown: "倒计时 (秒)",
    feed: "循环时把文件内容按行喂给剪贴板（每循环一行）",
    feed_path_hint: "数据文件路径（一行一条）…",
    feed_stop: "行用完即停",
    library: "宏库",
    refresh: "↻ 刷新",
    load: "载入 → 缓冲区",
    delete: "删除",
    save: "保存",
    save_name_hint: "宏名称…",
    confirm: "确认？",
    cancel: "取消",
    tab_events: "事件列表",
    tab_script: "脚本",
    tab_help: "帮助",
    log_title: "日志",
    clear: "清空",
    sel_all: "全选",
    sel_none: "全不选",
    del_sel: "删除所选",
    compress: "压缩轨迹",
    clear_buf: "清空缓冲区",
    rename_marker: "重命名标记：",
    apply: "应用",
    script_path_hint: "脚本文件路径…",
    load_file: "读取",
    save_file: "保存",
    examples: "插入示例…",
    st_idle: "空闲 — 按 F7 开始录制",
    st_rec_cd: "录制倒计时",
    st_rec: "录制中",
    st_play_cd: "回放倒计时",
    st_play: "回放中",
    st_script: "脚本运行中",
    listener_err: "全局输入监听启动失败：",
    listener_hint: "macOS：请在 系统设置 → 隐私与安全性 → 辅助功能 中授权后重启本程序。Linux：需要 X11/Xorg 会话。",
    wayland_warn: "检测到 Wayland 会话 — Wayland 下无法进行全局录制/回放。请注销并在登录界面选择 \"Xorg / X11\" 会话。",
    settings: "⚙ 设置",
    record_moves: "录制鼠标轨迹",
    move_gap: "轨迹采样间隔 (ms)",
    trim_lead: "停止时裁掉开头的空闲等待",
    language: "语言 / language",
    workdir: "脚本工作目录",
    workdir_hint: "脚本中相对路径的基准目录…",
    buffer_label: "缓冲区",
    events_suffix: "个事件",
    macros_dir_label: "存储位置：",
    ex_batch: "01 批量粘贴（按行喂剪贴板 + 重放）",
    ex_markers: "02 标记分段（play_to 插入自定义逻辑）",
    ex_pure: "03 纯脚本驱动（不用录制）",
    ex_csv: "04 CSV 批量填表",
    help_text: r#"使用流程
  1. 按 F7（或点录制按钮），把要自动化的操作做一遍。
     录制途中随时按 F9 插入标记（m1、m2…），之后脚本可以精确定位到标记。
  2. 再按 F7 停止。可在「事件列表」里检查、删除多余事件。
  3. 回放：设置速度/循环次数后点回放。
     批量作业不用写代码：勾选「按行喂剪贴板」，每一轮循环剪贴板自动换成
     数据文件的下一行 —— 录制里的 Ctrl+V 每轮粘出来的内容就不一样了。
  4. 需要更强的控制？在「脚本」页写 Rhai 脚本（语法类似 JavaScript）。
     先把录制保存进宏库，再在脚本里驱动它。

全局快捷键
  F7  开始/停止录制        F9  录制中插入标记
  F8  紧急停止 —— 中止录制、回放和脚本

脚本 API（完整文档见仓库里的 SCRIPTING.md）
  play(name)                 重放某个宏（"@rec" = 当前缓冲区）
  rewind(name)               重置 play_to 的播放光标
  play_to(name, "m1"|"end")  播放到某标记（含）后返回，中间可插入你的逻辑
  set_clipboard(s) / get_clipboard() / paste() / type_text(s)
  press("ctrl+shift+a")  key_down/key_up("k")
  click(x, y[, "right"])  double_click(x, y)  move_mouse(x, y)
  mouse_down/mouse_up("left")  wheel([dx,] dy)
  sleep(ms)  set_speed(x)  log(v)  print(v)
  read_lines(path)  read_file(path)  write_file(path, s)  run_cmd(s)
  macros()  markers(name)

注意事项
  · 回放会注入真实键鼠输入 —— 回放期间别碰键鼠，随时按 F8 急停。
  · 坐标是屏幕绝对像素：回放时保持与录制时相同的屏幕布局/分辨率。
  · type_text() 通过「剪贴板+粘贴」实现，支持中文和任意键盘布局，
    但会覆盖剪贴板内容。
  · macOS：F7–F9 可能需要按住 Fn，或在设置中开启"将 F1、F2 等用作标准
    功能键"；首次使用需授予辅助功能权限。
  · Windows：以管理员运行的目标程序只接受同样以管理员运行的 Encore 注入。"#,
};

pub fn tr(zh: bool) -> &'static Tr {
    if zh {
        &ZH
    } else {
        &EN
    }
}
