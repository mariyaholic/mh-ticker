//! Renders W4's pictures (the up and down palettes, the contrast theme in the two fixed system
//! palettes, and panel zoom) into the directory given as the first argument.
//!
//!     cargo run --release --example w4 --features shots -- shots/
//!
//! This example requires `shots` and `ultra`. The default features enable `ultra`, so
//! `--features shots` works with defaults. With defaults disabled, use
//! `--no-default-features --features "shots ultra"`.

fn main() {
    mh_ticker::shot::run_dir_arg("w4", mh_ticker::shot::write_w4);
}
