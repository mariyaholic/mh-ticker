//! Renders one PNG per theme (`theme::ALL`) into the directory given as the first argument.
//!
//!     cargo run --release --example shots --features shots -- shots/
//!
//! It is an example, not a binary, and it needs the `shots` feature, so neither shipped exe links
//! the PNG encoder. See `src/shot.rs` for what it draws and why.

fn main() {
    mh_ticker::shot::run_dir_arg("shots", mh_ticker::shot::write_all);
}
