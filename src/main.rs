//! Standalone application entry point for Tambook.

use tambook::Plugin;

fn main() {
    tambook::STANDALONE.store(true, std::sync::atomic::Ordering::Relaxed);
    truce_standalone::run::<Plugin>();
}
