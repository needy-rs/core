use super::*;

#[test]
fn rich_tags_are_stripped_and_day_text_built() {
    assert_eq!(strip_rich("<mspace=mspace=12>DAY</mspace>"), "DAY");
    assert_eq!(strip_rich("a < b"), "a < b");
    assert_eq!(strip_rich("<b>x</b> y"), "x y");

    assert_eq!(strip_rich("a<br>b"), "a\nb");
    assert_eq!(strip_rich("a<br/>b"), "a\nb");
    let d = live_detail(5, 3);
    assert!(
        d.starts_with("5 ") && d.contains('・') && d.ends_with("DAY 3") || d.ends_with("3"),
        "{d}"
    );
    assert!(!d.contains('<'));

    assert!(live_detail_for(500, 3, true).starts_with("0 "));
}
