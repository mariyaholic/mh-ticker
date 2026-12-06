//! Renders the settings window's pictures into the directory given as the first argument.
//!
//!     cargo run --release --example settings --features shots -- <dir>
//!
//! This example requires `shots` and `ultra`. The default features enable `ultra`, so
//! `--features shots` works with defaults. With defaults disabled, use
//! `--no-default-features --features "shots ultra"`.

fn main() {
    mh_ticker::shot::run_dir_arg("settings", mh_ticker::shot::write_settings);
}
