use zest_widgets::Context;

/// Exercise the same tests with the default stack or a host-supplied font.
pub fn context() -> Context {
    #[cfg(feature = "default-fonts")]
    {
        Context::new()
    }
    #[cfg(not(feature = "default-fonts"))]
    {
        let body = include_bytes!("../../../../assets/fonts/NotoSans.ttf");
        Context::with_fonts(&[body]).unwrap()
    }
}
