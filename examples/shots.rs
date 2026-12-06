//! Renders one PNG per theme (`theme::ALL`) into the directory given as the first argument.
//!
//!     cargo run --release --example shots --features shots -- shots/
//!
//! This example requires `shots` and `ultra`. The default features enable `ultra`, so
//! `--features shots` works with defaults. With defaults disabled, use
//! `--no-default-features --features "shots ultra"`.
//! See `src/shot.rs` for the renderer.

fn main() {
    mh_ticker::shot::run_dir_arg("shots", mh_ticker::shot::write_all);
}
