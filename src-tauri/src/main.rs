// Sembunyikan jendela konsol di Windows (tidak berpengaruh di Linux).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    muse_linux_lib::run()
}
