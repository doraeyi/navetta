// release 版不要多開一個命令列視窗
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    openship_installer_lib::run()
}
