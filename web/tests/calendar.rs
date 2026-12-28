use app::calendar::is_month;
use app::text::month_name;

#[test]
fn only_a_real_month_is_a_month() {
    assert!(is_month("2026-11"));
    for text in
        ["2026-13", "2026-00", "2026-1", "202611", "2026-11-01", "-2026-11", "2026-11\0", "2026", "x", ""]
    {
        assert!(!is_month(text), "{text}");
    }
}

#[test]
fn a_month_is_named_and_any_other_text_stays_as_it_is() {
    assert_eq!(month_name("2026-01"), "January 2026");
    assert_eq!(month_name("2026"), "2026");
    assert_eq!(month_name("2026-13"), "2026-13");
}
