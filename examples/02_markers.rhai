// 标记分段 / Segmented replay with markers
// ----------------------------------------------------------------------
// 录制时按 F9 插入标记（自动命名 m1、m2…，可在事件列表里重命名）。
// play_to() 播放到标记处就返回，中间你可以插入任何自己的逻辑，
// 然后继续播 —— 比"整段重放"灵活得多。
//
// Press F9 while recording to drop markers (m1, m2, …). play_to() plays
// up to a marker and returns, letting you interleave your own logic.

let lines = read_lines("examples/data_sample.txt");
for line in lines {
    rewind("@rec");
    play_to("@rec", "m1");   // 播放到 m1：例如已点进目标输入框
    set_clipboard(line);
    paste();                 // 由脚本粘贴（也可以 type_text(line)）
    play_to("@rec", "end");  // 播完剩余部分：例如点提交按钮
    sleep(500);
}
