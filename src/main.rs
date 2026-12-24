//! Standalone application entry point for Tambook.

use tambook::Plugin;

fn main() {
    truce_standalone::run::<Plugin>();
}
