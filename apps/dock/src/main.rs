//! Inkslate dock: shows what the inkslate host sets for this reader.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

extern crate alloc;

mod describe;
mod host;
mod screen;

use xpui::App;

// Heap and stack for the VM, 10 % to 50 % over what the walks use at most:
// `dsn test --peaks` measures it, and `dsn check` fails under 10 % over and
// warns past 50 %.
xpui_dessen::heap!(6144);
xpui_dessen::stack!(2560);

fn app() -> App {
    App::new(screen::Dock::default())
}

xpui_dessen::main!(app);
