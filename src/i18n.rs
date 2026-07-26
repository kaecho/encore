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
    pub tab_automation: &'static str,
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
    // automation tab
    pub rules_hint: &'static str,
    pub add_rule: &'static str,
    pub sample_rules: &'static str,
    pub rule_when: &'static str,
    pub rule_do: &'static str,
    pub trig_loop_start: &'static str,
    pub trig_marker: &'static str,
    pub trig_after_copy: &'static str,
    pub trig_before_paste: &'static str,
    pub marker_name_hint: &'static str,
    pub act_transform: &'static str,
    pub act_clip_line: &'static str,
    pub act_clip_text: &'static str,
    pub act_type_text: &'static str,
    pub act_type_col: &'static str,
    pub act_wait: &'static str,
    pub act_script_fn: &'static str,
    pub op_replace: &'static str,
    pub op_regex: &'static str,
    pub op_prefix: &'static str,
    pub op_suffix: &'static str,
    pub op_trim: &'static str,
    pub op_upper: &'static str,
    pub op_lower: &'static str,
    pub add_op: &'static str,
    pub from_hint: &'static str,
    pub to_hint: &'static str,
    pub pattern_hint: &'static str,
    pub text_hint: &'static str,
    pub sep_label: &'static str,
    pub col_label: &'static str,
    pub ms_label: &'static str,
    pub fn_hint: &'static str,
    pub uses_data_note: &'static str,
    pub data_needed_err: &'static str,
    pub avail_markers: &'static str,
    pub no_rules_yet: &'static str,
    // misc v0.2
    pub theme_light: &'static str,
    pub theme_dark: &'static str,
    pub install_demos: &'static str,
    pub empty_hint: &'static str,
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
    feed: "Feed clipboard line-by-line from data file, one line per loop",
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
    tab_automation: "Automation",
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
    rules_hint: "Rules run during direct playback (the Play button) — no code needed. Encore detects copy/paste chords (Ctrl/Cmd+C/X/V) and markers in your recording and fires matching rules in order.",
    add_rule: "+ add rule",
    sample_rules: "add sample rules (disabled)",
    rule_when: "When",
    rule_do: "Do",
    trig_loop_start: "loop starts",
    trig_marker: "marker reached",
    trig_after_copy: "after a copy (Ctrl/Cmd+C/X)",
    trig_before_paste: "before a paste (Ctrl/Cmd+V)",
    marker_name_hint: "marker name (empty = any)",
    act_transform: "transform clipboard",
    act_clip_line: "clipboard = current data line",
    act_clip_text: "clipboard = fixed text",
    act_type_text: "type fixed text",
    act_type_col: "type a data-line column",
    act_wait: "wait",
    act_script_fn: "call script function",
    op_replace: "replace",
    op_regex: "regex replace",
    op_prefix: "add prefix",
    op_suffix: "add suffix",
    op_trim: "trim whitespace",
    op_upper: "UPPERCASE",
    op_lower: "lowercase",
    add_op: "+ add step",
    from_hint: "find…",
    to_hint: "replace with…",
    pattern_hint: "regex pattern…",
    text_hint: "text…",
    sep_label: "separator",
    col_label: "column #",
    ms_label: "ms",
    fn_hint: "define `fn name() { … }` in the Script tab",
    uses_data_note: "uses the data file configured above",
    data_needed_err: "a rule (or the clipboard feed) needs a data file — set the path in the top bar first",
    avail_markers: "markers in buffer:",
    no_rules_yet: "No rules yet. Click \"+ add rule\". Example: When [after a copy] Do [transform clipboard: replace A → B] — replayed pastes come out rewritten.",
    theme_light: "Light",
    theme_dark: "Dark",
    install_demos: "install demos",
    empty_hint: "Buffer is empty.\n\nPress F7 and perform your task once to record it,\nor load a demo-* macro from the library on the left.",
    help_text: r#"GETTING STARTED (no code required)
  1. Press F7 and perform the task once. Press F9 anytime to drop a
     marker (m1, m2, …). Press F7 again to stop.
  2. Check the Events tab; delete slips, compress mouse moves.
  3. Set speed / loops, press Play. F8 stops everything, always.
  4. Batch work: enable the clipboard feed in the top bar — every loop
     puts the next line of your data file into the clipboard, so a
     recorded Ctrl+V pastes different content each round.
  5. Automation tab: rules like "after a copy → transform clipboard
     (replace / regex / prefix / case)" rewrite copied text mid-replay,
     or type CSV columns at markers — all configured with the mouse.

DEMOS
  The library ships with keyboard-only demo macros that replay on any
  machine: demo-typing, demo-copy-paste, demo-duplicate-line. Try:
  select some text in an editor, add rule "after a copy → transform
  clipboard: UPPERCASE", then play demo-copy-paste.

HOTKEYS (global)
  F7  start/stop recording      F9   insert marker while recording
  F8  panic stop (everything)   F10  copy pointer position (while idle)

SCRIPTING (full reference: SCRIPTING.md)
  play(name)  rewind(name)  play_to(name, "m1"|"end")   ("@rec" = buffer)
  set_clipboard(s)  get_clipboard()  paste()  type_text(s)
  press("ctrl+shift+a")  key_down/key_up("k")  click(x, y[, "right"])
  double_click(x, y)  move_mouse(x, y)  mouse_down/mouse_up("left")
  wheel([dx,] dy)  sleep(ms)  set_speed(x)  log(v)
  read_lines(p)  read_file(p)  write_file(p, s)  run_cmd(s)
  regex_replace(text, pattern, rep)  macros()  markers(name)
  Rules can call script functions: define `fn my_fn() { … }` in the
  Script tab and pick "call script function" in a rule.

NOTES
  · Playback injects real input — hands off during a run; F8 stops.
  · Coordinates are absolute screen pixels: same screen layout on replay.
  · type_text() works via clipboard+paste (handles CJK, any layout) but
    overwrites the clipboard.
  · macOS: F7–F10 may need the Fn key; grant Accessibility permission.
  · Windows: elevated target apps need Encore elevated too."#,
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
    feed: "循环时把数据文件按行喂给剪贴板（每循环一行）",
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
    tab_automation: "自动化",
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
    rules_hint: "规则在直接回放（回放按钮）时生效，无需写代码。Encore 会识别录制里的复制/粘贴组合键（Ctrl/Cmd+C/X/V）和标记，按顺序触发匹配的规则。",
    add_rule: "+ 添加规则",
    sample_rules: "添加示例规则（默认停用）",
    rule_when: "当",
    rule_do: "执行",
    trig_loop_start: "每轮循环开始",
    trig_marker: "到达标记",
    trig_after_copy: "复制之后 (Ctrl/Cmd+C/X)",
    trig_before_paste: "粘贴之前 (Ctrl/Cmd+V)",
    marker_name_hint: "标记名（留空 = 任意标记）",
    act_transform: "变换剪贴板",
    act_clip_line: "剪贴板 = 数据文件当前行",
    act_clip_text: "剪贴板 = 固定文本",
    act_type_text: "输入固定文本",
    act_type_col: "输入数据行的某一列",
    act_wait: "等待",
    act_script_fn: "调用脚本函数",
    op_replace: "替换",
    op_regex: "正则替换",
    op_prefix: "加前缀",
    op_suffix: "加后缀",
    op_trim: "去首尾空白",
    op_upper: "转大写",
    op_lower: "转小写",
    add_op: "+ 添加步骤",
    from_hint: "查找…",
    to_hint: "替换为…",
    pattern_hint: "正则表达式…",
    text_hint: "文本…",
    sep_label: "分隔符",
    col_label: "第几列",
    ms_label: "毫秒",
    fn_hint: "在「脚本」页定义 fn 函数名() { … }",
    uses_data_note: "使用顶部设置的数据文件",
    data_needed_err: "有规则（或剪贴板喂送）需要数据文件 — 请先在顶部设置数据文件路径",
    avail_markers: "缓冲区中的标记：",
    no_rules_yet: "还没有规则。点「+ 添加规则」试试。例如：当【复制之后】执行【变换剪贴板：替换 A → B】— 回放时粘贴出来的内容就被改写了。",
    theme_light: "浅色",
    theme_dark: "深色",
    install_demos: "安装演示宏",
    empty_hint: "缓冲区是空的。\n\n按 F7 把你的操作做一遍即可录制，\n或从左侧宏库载入 demo-* 演示宏。",
    help_text: r#"快速上手（不用写代码）
  1. 按 F7，把要自动化的操作做一遍。途中随时按 F9 插入标记
     （m1、m2…）。再按 F7 停止。
  2. 在「事件列表」检查录制内容：删掉误操作、压缩鼠标轨迹。
  3. 设好速度/循环次数，点「回放」。任何时候按 F8 都会立即停止。
  4. 批量作业：勾选顶部「按行喂剪贴板」— 每轮循环剪贴板自动换成
     数据文件的下一行，录制里的 Ctrl+V 每轮粘的内容就不一样。
  5. 「自动化」页：配置规则，如「复制之后 → 变换剪贴板（替换/正则/
     前后缀/大小写）」，回放中途改写复制到的文本；或在标记处逐列
     输入 CSV 字段 — 全部用鼠标点选完成。

演示宏
  宏库自带纯键盘演示宏（任何机器都能直接回放）：demo-typing、
  demo-copy-paste、demo-duplicate-line。试试：在编辑器里选中一段
  文字，添加规则「复制之后 → 变换剪贴板：转大写」，再回放
  demo-copy-paste，看看粘出来的结果。

全局快捷键
  F7  开始/停止录制        F9   录制中插入标记
  F8  紧急停止（一切）     F10  空闲时拾取鼠标坐标到剪贴板

脚本（完整文档见 SCRIPTING.md）
  play(name)  rewind(name)  play_to(name, "m1"|"end")  （"@rec"=缓冲区）
  set_clipboard(s)  get_clipboard()  paste()  type_text(s)
  press("ctrl+shift+a")  key_down/key_up("k")  click(x, y[, "right"])
  double_click(x, y)  move_mouse(x, y)  mouse_down/mouse_up("left")
  wheel([dx,] dy)  sleep(ms)  set_speed(x)  log(v)
  read_lines(p)  read_file(p)  write_file(p, s)  run_cmd(s)
  regex_replace(text, pattern, rep)  macros()  markers(name)
  规则可以调用脚本函数：在「脚本」页定义 fn my_fn() { … }，
  再在规则里选「调用脚本函数」。

注意事项
  · 回放注入真实键鼠输入 — 回放期间手离开键鼠，随时 F8 急停。
  · 坐标是屏幕绝对像素：回放时保持与录制时相同的屏幕布局。
  · type_text() 通过「剪贴板+粘贴」实现，支持中文，但会覆盖剪贴板。
  · macOS：F7–F10 可能需要按住 Fn；首次使用需授予辅助功能权限。
  · Windows：管理员权限的目标程序需要 Encore 也以管理员运行。"#,
};

pub fn tr(zh: bool) -> &'static Tr {
    if zh {
        &ZH
    } else {
        &EN
    }
}
