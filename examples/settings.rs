//! Renders the settings window's pictures into the directory given as the first argument.
//!
//!     cargo run --release --example settings --features shots -- <dir>

fn main() {
    mh_ticker::shot::run_dir_arg("settings", mh_ticker::shot::write_settings);
}
