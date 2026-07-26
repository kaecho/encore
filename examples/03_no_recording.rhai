// 纯脚本驱动 / Pure scripting (no recording needed)
// ----------------------------------------------------------------------
// 坐标怎么拿？先随手录一遍，事件列表里的 move/click 事件就有坐标。
// Where do coordinates come from? Record once and read them off the
// Events tab.

move_mouse(600, 400);
click(600, 400);
sleep(200);

type_text("你好，Encore！hello!");   // 剪贴板+粘贴，支持中文
press("ctrl+a");
press("ctrl+c");
sleep(100);

let copied = get_clipboard();
log(`clipboard now contains: ${copied}`);

// 拖拽示例 / drag example:
// mouse_down("left");
// move_mouse(800, 500);
// mouse_up("left");

// 外部命令示例 / call an external command:
// let today = run_cmd("date +%F");
// type_text(today.trim());
