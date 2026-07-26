// 批量粘贴 / Batch paste
// ----------------------------------------------------------------------
// 场景：把 data_sample.txt 的每一行依次送进剪贴板，然后重放你录好的操作
// （录制里包含一次 Ctrl+V），实现"同一套动作、每轮粘贴不同内容"。
//
// 用法：先按 F7 录一遍完整操作（含 Ctrl+V），停止后直接运行本脚本；
//      "@rec" 表示当前录制缓冲区，也可以先保存宏再用 play("宏名")。
//
// Scenario: feed each line of data_sample.txt into the clipboard, then
// replay your recording (which contains one Ctrl+V) — same actions,
// different pasted content every round.

let lines = read_lines("examples/data_sample.txt");
let i = 0;
for line in lines {
    i += 1;
    log(`round ${i}/${lines.len()}: ${line}`);
    set_clipboard(line);
    play("@rec");            // or: play("my_saved_macro")
    sleep(300);              // small pause between rounds
}
log("all done!");
