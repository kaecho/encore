// CSV 批量填表 / CSV form filling
// ----------------------------------------------------------------------
// people_sample.csv 每行是 "姓名,工号,部门"。
// 录制：点到表单第一个输入框后按 F9（标记 m1），随便填完一行提交，停止。
// 本脚本重放时会在 m1 处接管：逐字段 type_text + Tab，再播剩余部分提交。
//
// Each CSV row is "name,id,department". Record: click into the first
// form field, press F9 (marker m1), finish one dummy row, stop. This
// script takes over at m1: types each field + Tab, then replays the rest.

let rows = read_lines("examples/people_sample.csv");
let n = 0;
for row in rows {
    n += 1;
    let cols = row.split(",");
    log(`row ${n}: ${cols}`);

    rewind("@rec");
    play_to("@rec", "m1");       // 播放到焦点落在第一个输入框
    for c in cols {
        type_text(c.trim());
        press("tab");
        sleep(120);
    }
    play_to("@rec", "end");      // 播放剩余部分（例如点提交）
    sleep(400);
}
log(`done, ${n} rows submitted`);
