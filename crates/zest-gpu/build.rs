fn main() {
    // Tracks the actual import graph and writes only to Cargo's OUT_DIR.
    let root = "package::quad".parse().expect("valid WESL module path");
    wesl::Wesl::new("src/shaders").build_artifact(&root, "quad");
}
