#[test]
fn compile_failures_are_diagnostic() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/compile_fail/*.rs");
}
