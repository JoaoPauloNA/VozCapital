#[test]
fn navigation() {
    assert_eq!(super::NAV, [0, 1, 2, 3, 4]);
    assert_eq!(super::FOOTER, 5);
    let colors = super::COLORS
        .iter()
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(colors.len(), 6);
}
