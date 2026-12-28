#[test]
fn addresses_keep_titles_as_the_pages_link_them() {
    assert_eq!(app::text::in_address("Cat/Dog (film)"), "Cat%2FDog_(film)");
    assert_eq!(app::text::in_address("Café & Co.?"), "Caf%C3%A9_%26_Co.%3F");
    assert_eq!(app::text::in_address("Cat's_*!~"), "Cat's_*!~");
}

#[test]
fn numbers_are_grouped_by_thousands() {
    assert_eq!(app::text::grouped(7), "7");
    assert_eq!(app::text::grouped(1000), "1,000");
    assert_eq!(app::text::grouped(123_456), "123,456");
    assert_eq!(app::text::grouped(12345), "12,345");
    assert_eq!(app::text::grouped(1_234_567), "1,234,567");
}
