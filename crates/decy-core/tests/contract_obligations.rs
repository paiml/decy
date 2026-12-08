//! Falsification tests for `contracts/pointer-safety-v1.yaml` and
//! `contracts/memory-ownership-v1.yaml` (TIER2-DIET-CD-PV-001).
//!
//! Output carries generated boilerplate (`static mut ERRNO`, stdlib stubs
//! including `fn free`), so assertions look only at the translated function.

use std::path::Path;

/// Transpile twice, require identical output, and return the text of `name`
/// from its signature up to the next top-level `fn`.
fn translated_fn(c_code: &str, name: &str) -> String {
    let first = decy_core::transpile(c_code).expect("C input must transpile");
    let second = decy_core::transpile(c_code).expect("C input must transpile again");
    assert_eq!(first, second, "transpilation must be deterministic");
    let start = first
        .find(&format!("\nfn {name}("))
        .unwrap_or_else(|| panic!("expected preserved fn {name} in output:\n{first}"));
    let rest = &first[start + 1..];
    rest[..rest.find("\nfn ").unwrap_or(rest.len())].to_string()
}

#[test]
fn falsify_ptr_001_pointer_param_deterministic() {
    let body =
        translated_fn("int read_val(const int* p) { if (p) { return *p; } return 0; }", "read_val");
    assert!(body.contains("return *p;"), "pointer read must survive:\n{body}");
}

#[test]
fn falsify_own_001_ownership_deterministic() {
    let body = translated_fn(
        "#include <stdlib.h>\n\
         int use_heap(int v) { int* p = (int*)malloc(sizeof(int)); *p = v; \
         int r = *p; free(p); return r; }",
        "use_heap",
    );
    assert!(!body.contains("free("), "translated fn must not call C free():\n{body}");
    assert_eq!(body.matches("drop(p)").count(), 1, "p must be released once:\n{body}");
}

#[test]
fn contract_corpus_includes_core_safety_specs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts");
    for name in [
        "configuration-v1.yaml",
        "cpp-type-preservation-v1.yaml",
        "cuda-kernel-safety-v1.yaml",
        "pointer-safety-v1.yaml",
        "memory-ownership-v1.yaml",
    ] {
        let path = root.join(name);
        let body = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("missing contract {}: {e}", path.display()));
        assert!(
            body.contains("falsification_tests:"),
            "{} must declare falsification_tests",
            path.display()
        );
    }
}
