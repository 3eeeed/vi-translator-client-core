//! 64-bit Android: the core has PaddleOCR (ONNX Runtime, C++) there. Its C++ library is linked in
//! (`ORT_CXX_STDLIB=c++_static`, with its ABI library here), so the app needs no libc++_shared.so.

fn main() {
    println!("cargo:rerun-if-env-changed=ORT_CXX_STDLIB");
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("android") && (target.starts_with("aarch64") || target.starts_with("x86_64")) {
        if std::env::var("ORT_CXX_STDLIB").as_deref() != Ok("c++_static") {
            panic!("64-bit Android: build with ORT_CXX_STDLIB=c++_static (ONNX Runtime's C++ library linked in; else the library needs a libc++_shared.so the app doesn't ship)");
        }
        println!("cargo:rustc-link-lib=c++abi");
    }
}
