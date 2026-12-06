//! MH_Ticker: the original build. One theme, one strip, one panel.
//!
//!     MH_Ticker            run the strip + tray
//!     MH_Ticker --probe    print one pass over the quotes and the hour of bars, then exit
//!
//! Build lean Classic with `--no-default-features --bin MH_Ticker`. With default features,
//! this binary selects Classic at runtime. Both profiles share the core engine, and Classic
//! uses the single palette from `theme::classic()`.

#![cfg_attr(not(test), windows_subsystem = "windows")]

fn main() {
    mh_ticker::launch(mh_ticker::config::Profile::classic());
}
