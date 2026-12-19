//! UniFFI's binding generator, built from the workspace so it always matches
//! the `uniffi` version in kenning-ffi. maturin runs it for the Python
//! package; `bindings/kotlin` and `bindings/swift` run it with
//! `cargo run -p uniffi-bindgen -- generate <kenning-ffi library> ...`.

fn main() {
    uniffi::uniffi_bindgen_main()
}
