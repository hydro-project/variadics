// The expected `.stderr` files track the stable toolchain pinned in `rust-toolchain.toml` (nightly
// currently produces identical output). CI skips this test by name (`--skip compile_fail`) when testing
// against the latest stable and nightly toolchains, since diagnostics can change between releases.
#[test]
fn compile_fail() {
    trybuild::TestCases::new().compile_fail("tests/compile-fail/*.rs");
}
