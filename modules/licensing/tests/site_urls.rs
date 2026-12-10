use melon_licensing::models::Activation;

#[test]
fn site_urls_are_normalized() {
    let cases = [
        ("https://www.Example.com/", "example.com"),
        ("http://example.com", "example.com"),
        ("EXAMPLE.COM", "example.com"),
        ("https://example.com/blog/", "example.com/blog"),
        ("https://shop.example.com/store//", "shop.example.com/store"),
        ("  https://example.com:8080/wp/  ", "example.com:8080/wp"),
        ("https://example.com/?ref=1#top", "example.com"),
        ("https://www2.example.com", "www2.example.com"),
    ];

    for (input, expected) in cases {
        assert_eq!(
            Activation::normalize_site_url(input).as_deref(),
            Some(expected),
            "{input}"
        );
    }
}

#[test]
fn something_without_a_host_is_rejected() {
    for input in ["", "   ", "https://", "https:///path", "https:// /", "/"] {
        assert_eq!(Activation::normalize_site_url(input), None, "{input:?}");
    }
}
