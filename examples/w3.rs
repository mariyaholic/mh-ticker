//! Renders W3's pictures (the 5Y pane with its header change and high/low marks, 24 cards, and the
//! strip with 6 of 24 symbols pinned) into the directory given as the first argument.
//!
//!     cargo run --release --example w3 --features shots -- shots/
//!
//! This example requires `shots` and `ultra`. The default features enable `ultra`, so
//! `--features shots` works with defaults. With defaults disabled, use
//! `--no-default-features --features "shots ultra"`.

fn main() {
    mh_ticker::shot::run_dir_arg("w3", mh_ticker::shot::write_w3);
}
