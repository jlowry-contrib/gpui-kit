//! `#[gpui_kit::test]` is GPUI's test attribute reached through the umbrella
//! crate; it needs the `test-support` feature.
//!
//! Test modules import what they use rather than `use gpui_kit::*;`: with
//! `test-support` on, the glob also brings in GPUI's `test` attribute, which
//! would shadow the built-in `#[test]` the expansion relies on.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use gpui_kit::{AppContext as _, TestAppContext};

struct Counter(u32);

thread_local! {
    static HOOKS_RUN: Cell<usize> = const { Cell::new(0) };
    static APP_HELD: RefCell<Weak<()>> = const { RefCell::new(Weak::new()) };
}

#[gpui_kit::test]
fn entity_round_trip(cx: &mut TestAppContext) {
    let counter = cx.new(|_| Counter(1));
    counter.update(cx, |counter, _| counter.0 += 1);
    assert_eq!(counter.read_with(cx, |counter, _| counter.0), 2);
}

#[gpui_kit::test]
async fn async_test_runs(cx: &mut TestAppContext) {
    let counter = cx.new(|_| Counter(0));
    cx.background_executor.run_until_parked();
    assert_eq!(counter.read_with(cx, |counter, _| counter.0), 0);
}

#[test]
fn ordinary_rust_test_keeps_the_builtin_attribute() {
    assert_eq!(
        gpui_kit::size(gpui_kit::px(12.), gpui_kit::px(24.)).width,
        gpui_kit::px(12.)
    );
}

#[gpui_kit::test]
fn registers_a_quit_hook(cx: &mut TestAppContext) {
    cx.on_quit(|| HOOKS_RUN.set(HOOKS_RUN.get() + 1));
}

#[gpui_kit::test]
async fn registers_a_quit_hook_async(cx: &mut TestAppContext) {
    cx.on_quit(|| HOOKS_RUN.set(HOOKS_RUN.get() + 1));
}

#[gpui_kit::test]
fn opens_a_window(cx: &mut TestAppContext) {
    let held = Rc::new(());
    APP_HELD.set(Rc::downgrade(&held));
    cx.update(move |cx| cx.set_global(Held(held)));
    cx.add_empty_window().run_until_parked();
}

/// Lives as long as the test's `App`.
struct Held(#[allow(dead_code)] Rc<()>);

impl gpui_kit::Global for Held {}

#[test]
fn a_test_runs_its_quit_hooks() {
    let before = HOOKS_RUN.get();
    registers_a_quit_hook();
    assert_eq!(HOOKS_RUN.get(), before + 1);
    registers_a_quit_hook_async();
    assert_eq!(HOOKS_RUN.get(), before + 2);
}

#[test]
fn a_test_with_a_window_frees_its_app() {
    opens_a_window();
    assert!(APP_HELD.with_borrow(|held| held.upgrade().is_none()));
}
