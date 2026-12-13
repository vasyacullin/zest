use zest_widgets::Edges;

/// Logical full-window size, safe rectangle and keyboard overlap measured
/// from the bottom of the same window. The two bottom exclusions overlap.
pub(crate) fn safe_edges(
    (width, height): (f64, f64),
    (x, y, w, h): (f64, f64, f64, f64),
    keyboard: f64,
) -> Edges {
    let bounded = |n: f64, limit: f64| n.max(0.).min(limit) as f32;
    Edges {
        left: bounded(x, width),
        right: bounded(width - x - w, width),
        top: bounded(y, height),
        bottom: bounded((height - y - h).max(keyboard), height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_indicator_overlaps_the_keyboard_and_rotation_changes_both_sides() {
        let portrait = (390., 844.);
        let safe = (0., 47., 390., 763.);
        let initial = safe_edges(portrait, safe, 0.);
        assert_eq!((initial.top, initial.bottom), (47., 34.));
        assert_eq!(initial, safe_edges(portrait, safe, 34.));
        assert_eq!(safe_edges(portrait, safe, 281.).bottom, 281.);
        let wide = safe_edges((844., 390.), (47., 0., 750., 369.), 0.);
        assert_eq!(
            (wide.left, wide.top, wide.right, wide.bottom),
            (47., 0., 47., 21.)
        );
        assert_eq!(safe_edges((0., 0.), safe, 281.), Edges::default());
    }
}
