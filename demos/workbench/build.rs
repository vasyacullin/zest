fn main() {
    let root = "package::preview".parse().expect("valid WESL module path");
    wesl::Wesl::new("src/shaders").build_artifact(&root, "preview");
}
