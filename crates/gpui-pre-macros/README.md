# gpui-pre-macros (patched)

The `gpui-pre-macros` 0.3.16 crate as published on crates.io, with one change in
`src/test.rs`: each `#[gpui_kit::test]` ends with `TestAppContext::quit` in place of
`App::quit`.

A test platform ignores `App::quit`, so the hooks given to `TestAppContext::on_quit` never
ran. One of them frees the context that `VisualTestContext::into_mut` keeps until the end
of the test, so every test that opened a window kept its whole `App`, entities and all,
until the process ended.

`crates/kit/tests/integration/test_macro.rs` checks it. When moving to a newer
`gpui-pre-macros`, drop this copy if the release has the fix.
