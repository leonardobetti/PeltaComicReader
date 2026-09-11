//! Desktop entry point (mobile uses lib.rs entry).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    pelta_comic_reader_lib::run()
}
