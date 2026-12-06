//! Renders the wider set of pictures (24 cards, 24 symbols on 1, 2 and 3 strip rows, the narrow pane,
//! 192 DPI, each range) into the directory given as the first argument, beside the theme catalogue
//! and never over it.
//!
//!     cargo run --release --example wide --features shots -- shots/
//!
//! This example requires `shots` and `ultra`. The default features enable `ultra`, so
//! `--features shots` works with defaults. With defaults disabled, use
//! `--no-default-features --features "shots ultra"`.

fn main() {
    mh_ticker::shot::run_dir_arg("wide", mh_ticker::shot::write_wide);
}
