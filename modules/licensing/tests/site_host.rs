//! The old License Manager's SiteHost test tables, ported case for case so both systems agree on
//! what a site is and what kind it is.

use melon_licensing::site_host::{self, MAX_LENGTH, SiteKind};

const CANONICAL: &[(&str, Option<&str>)] = &[
    ("https://example.com", Some("example.com")),
    ("http://example.com", Some("example.com")),
    ("example.com", Some("example.com")),
    ("//example.com", Some("example.com")),
    ("HTTPS://example.com", Some("example.com")),
    ("EXAMPLE.COM", Some("example.com")),
    ("www.example.com", Some("example.com")),
    ("WWW.Example.COM", Some("example.com")),
    ("example.com.", Some("example.com")),
    ("example.com..", None),
    ("www.", None),
    ("www.www.example.com", Some("example.com")),
    ("www.com", None),
    ("https://www.com", None),
    ("WWW.COM", None),
    ("www.com.", None),
    ("www.www.com", None),
    ("www.localhost", None),
    ("http://www.localhost", None),
    ("WWW.LOCALHOST", None),
    ("www.intranet", None),
    ("www.myserver", None),
    ("www.mycompany", None),
    ("localhost", None),
    ("http://localhost", None),
    ("localhost:8080", None),
    ("intranet", None),
    ("myserver", None),
    ("myapp.test", None),
    ("site.local", None),
    ("x.internal", None),
    ("box.lan", None),
    ("pc.localdomain", None),
    ("app.localhost", None),
    ("a.invalid", None),
    ("srv.corp", None),
    ("nas.home", None),
    ("example.www", None),
    ("http://mysite.www/x", None),
    ("www.example.www", None),
    ("site.テスト", None),
    ("site.测试", None),
    ("site.測試", None),
    ("site.إختبار", None),
    ("site.آزمایشی", None),
    ("site.испытание", None),
    ("site.परीक्षा", None),
    ("site.δοκιμή", None),
    ("site.테스트", None),
    ("site.טעסט", None),
    ("site.பரிட்சை", None),
    ("site.xn--zckzah", None),
    ("example.مليسيا", Some("example.xn--mgbx4cd0ab")),
    ("example.xn--mgbx4cd0ab", Some("example.xn--mgbx4cd0ab")),
    ("test.com", Some("test.com")),
    ("local.com", Some("local.com")),
    ("home.co.uk", Some("home.co.uk")),
    ("www.www.", None),
    ("www.www", None),
    ("www.www.www.", None),
    ("192.168.001.010", None),
    ("192.168.1.0xa", None),
    ("0xc0.0xa8.0x1.0xa", None),
    ("0x7f.0.0.1", None),
    ("999.999.999.999", None),
    ("example.123", None),
    ("12345.67890", None),
    ("12345", None),
    ("example.x", None),
    ("3com.com", Some("3com.com")),
    ("example.xn--p1ai", Some("example.xn--p1ai")),
    ("https://example.com:8080", Some("example.com")),
    ("example.com:65535", Some("example.com")),
    ("example.com:99999", None),
    ("example.com:0", None),
    ("https://example.com/shop/page", Some("example.com")),
    ("https://example.com/", Some("example.com")),
    ("https://example.com?a=1", Some("example.com")),
    ("https://example.com#top", Some("example.com")),
    ("example.com:8080/path", Some("example.com")),
    ("   https://WWW.Example.com/  ", Some("example.com")),
    ("http://192.168.1.10", Some("192.168.1.10")),
    ("http://[2001:db8::1]", None),
    ("https://user@example.com", None),
    ("https://user:pass@example.com", None),
    ("exa mple.com", None),
    ("_bad.example.com", None),
    ("a..b.com", None),
    ("-bad.com", None),
    ("", None),
    ("   ", None),
    ("javascript://example.com", None),
    ("ftp://example.com", None),
    ("mailto:user@example.com", None),
    ("data:text/html,hi", None),
    ("täst.se", Some("xn--tst-qla.se")),
    ("https://WWW.TÄST.SE./path", Some("xn--tst-qla.se")),
    ("https://xn--tst-qla.se", Some("xn--tst-qla.se")),
    ("XN--TST-QLA.SE", Some("xn--tst-qla.se")),
    ("xn--abc.com", None),
    ("www。täst.se", Some("xn--tst-qla.se")),
    ("täst。se。", Some("xn--tst-qla.se")),
];

const KINDS: &[(&str, &str)] = &[
    // Staging by label
    ("staging.store.com", "staging"),
    ("https://www.staging.store.com/", "staging"),
    ("STAGING.Store.com:8080", "staging"),
    ("www.dev.store.com", "staging"),
    ("staging2.store.co.uk", "staging"),
    ("staging1.store.com", "staging"),
    ("staging-shop.example.com", "staging"),
    ("staging-ab12-shop.wpcomstaging.com", "staging"),
    ("store-staging.example.com", "staging"),
    ("shop.staging.example.com", "staging"),
    ("dev.store.com", "staging"),
    ("devsite.x.com", "staging"),
    ("sandbox.x.com", "staging"),
    ("shop.test.example.com", "staging"),
    ("test.store.com", "staging"),
    ("temp.store.com", "staging"),
    ("local.store.com", "staging"),
    ("localhost.store.com", "staging"),
    ("store.stage", "staging"),
    ("store.staging", "staging"),
    ("store.sandbox", "staging"),
    ("dev.co.uk", "staging"),
    ("test.co.uk", "staging"),
    // Staging by the broader rule: the first label of a subdomain
    ("devhgg041225.heelgoedgereedschap.nl", "staging"),
    ("dev2.shop.com", "staging"),
    ("development.shop.com", "staging"),
    ("testshop.example.com", "staging"),
    ("stg-shop.example.com", "staging"),
    ("stagingfoo.store.com", "staging"),
    ("stage.store.com", "staging"),
    ("devices.shop.co.uk", "staging"),
    ("shop-dev.example.com", "staging"),
    ("qa.example.com", "staging"),
    ("qa2.example.com", "staging"),
    ("uat-2.example.com", "staging"),
    ("copy-of-store.example.com", "staging"),
    ("tmp3.example.com", "staging"),
    ("testing.example.co.uk", "staging"),
    ("stg-azro5j.elementor.cloud", "staging"),
    // Staging by provider suffix
    ("myshop.wpengine.com", "staging"),
    ("a.b.kinsta.cloud", "staging"),
    ("x.instawp.site", "staging"),
    ("x.hostingersite.com", "staging"),
    // Live
    ("notkinsta.cloud", "live"),
    ("kinsta.cloud.evil.com", "live"),
    ("kinsta.cloud", "live"),
    ("mystore.dev", "live"),
    ("shop.link", "live"),
    ("shop.wpcomstaging.com", "live"),
    ("staging.com", "live"),
    ("dev.com", "live"),
    ("test.com", "live"),
    ("local.com", "live"),
    ("localhost.io", "live"),
    ("mystaging.com", "live"),
    ("example.com/dev", "live"),
    ("172.32.0.1", "live"),
    ("172.15.255.255", "live"),
    ("11.0.0.1", "live"),
    ("128.0.0.1", "live"),
    ("192.169.0.1", "live"),
    ("169.254.1.1", "live"),
    ("100.64.0.1", "live"),
    ("8.8.8.8", "live"),
    // Live under the broader rule
    ("devshop.com", "live"),
    ("devonbakery.co.uk", "live"),
    ("qatar.example.com", "live"),
    ("copywriter.example.com", "live"),
    ("tempo.example.com", "live"),
    ("demo.example.com", "live"),
    ("beta.example.com", "live"),
    ("old.example.com", "live"),
    ("new.example.com", "live"),
    ("shop.example.com", "live"),
    ("store.example.com", "live"),
    ("qa.co.uk", "live"),
    ("devshop.wpcomstaging.com", "live"),
    ("xn--test-epa.example.com", "live"),
    // Local
    ("192.168.1.5", "local"),
    ("http://192.168.1.5:8080/wp", "local"),
    ("10.0.0.1", "local"),
    ("172.20.1.1", "local"),
    ("172.16.0.0", "local"),
    ("172.31.255.255", "local"),
    ("127.0.0.1", "local"),
    ("shop.lndo.site", "local"),
    ("staging.shop.lndo.site", "local"),
    ("shop.local", "local"),
    ("shop.test", "local"),
    ("localhost", "local"),
    ("homestead", "local"),
];

const REGISTRABLE: &[(&str, Option<&str>)] = &[
    ("com", None),
    ("example.com", Some("example.com")),
    ("b.example.com", Some("example.com")),
    ("a.b.example.com", Some("example.com")),
    ("co.uk", None),
    ("example.co.uk", Some("example.co.uk")),
    ("b.example.co.uk", Some("example.co.uk")),
    ("test.ck", None),
    ("b.test.ck", Some("b.test.ck")),
    ("www.ck", Some("www.ck")),
    ("www.www.ck", Some("www.ck")),
    ("c.kobe.jp", None),
    ("b.c.kobe.jp", Some("b.c.kobe.jp")),
    ("city.kobe.jp", Some("city.kobe.jp")),
    ("www.city.kobe.jp", Some("city.kobe.jp")),
    ("xn--55qx5d.cn", None),
    ("shishi.xn--55qx5d.cn", Some("shishi.xn--55qx5d.cn")),
    ("b.example.example", Some("example.example")),
    ("b.example.blogspot.com", Some("blogspot.com")),
    ("stg-azro5j.elementor.cloud", Some("elementor.cloud")),
];

fn kind_name(kind: SiteKind) -> &'static str {
    match kind {
        SiteKind::Local => "local",
        SiteKind::Staging => "staging",
        SiteKind::Live => "live",
    }
}

#[test]
fn sites_normalize_to_their_canonical_host() {
    for (input, expected) in CANONICAL {
        assert_eq!(site_host::normalize(input).as_deref(), *expected, "{input:?}");
    }
}

#[test]
fn normalizing_is_idempotent() {
    for (_, expected) in CANONICAL {
        if let Some(host) = expected {
            assert_eq!(site_host::normalize(host).as_deref(), Some(*host), "{host:?}");
        }
    }
}

#[test]
fn hosts_longer_than_the_limit_are_refused_not_truncated() {
    let label = "a".repeat(63);
    let at_limit = [label.as_str(); 3].join(".");
    let too_long = [label.as_str(); 4].join(".");

    assert_eq!(at_limit.len(), MAX_LENGTH);
    assert_eq!(site_host::normalize(&at_limit), Some(at_limit.clone()));
    assert_eq!(site_host::normalize(&too_long), None);
}

#[test]
fn length_is_measured_after_the_www_strip() {
    let label = "a".repeat(63);
    let at_limit = format!("{label}.{label}.{}", &label[..60]);

    assert_eq!(at_limit.len(), 188);
    assert_eq!(site_host::normalize(&format!("www.{at_limit}")), Some(at_limit.clone()));
    assert_eq!(
        site_host::normalize(&format!("https://www.www.{at_limit}/path")),
        Some(at_limit)
    );

    let too_long = format!("{label}.{label}.{label}.xx");
    assert_eq!(site_host::normalize(&format!("www.{too_long}")), None);
}

#[test]
fn control_characters_and_unicode_whitespace_are_dropped() {
    assert_eq!(
        site_host::normalize("https://exa\u{0}mple\u{1}.com").as_deref(),
        Some("example.com")
    );

    for input in [
        "\u{A0}example.com",
        "example.com\u{A0}",
        "\u{200B}example.com\u{200B}",
        "\u{FEFF}example.com",
        "\u{3000}example.com\u{3000}",
    ] {
        assert_eq!(site_host::normalize(input).as_deref(), Some("example.com"), "{input:?}");
    }
}

#[test]
fn a_huge_www_chain_is_stripped_quickly() {
    let started = std::time::Instant::now();

    let input = format!("{}example.com", "www.".repeat(500_000));

    assert_eq!(site_host::normalize(&input).as_deref(), Some("example.com"));
    assert!(started.elapsed().as_secs_f64() < 1.0);
}

#[test]
fn sites_are_classified_as_local_staging_or_live() {
    for (input, expected) in KINDS {
        assert_eq!(kind_name(site_host::classify(input)), *expected, "{input:?}");
    }
}

#[test]
fn an_override_wins_except_over_a_local_site() {
    let cases = [
        ("shop.example.com", Some("staging"), "staging"),
        ("staging.example.com", Some("live"), "live"),
        ("dev2.shop.com", Some("live"), "live"),
        ("dev2.shop.com", None, "staging"),
        ("shop.example.com", None, "live"),
        ("192.168.1.5", Some("staging"), "local"),
        ("shop.test", Some("live"), "local"),
        ("shop.example.com", Some("local"), "live"),
    ];

    for (input, kind_override, expected) in cases {
        assert_eq!(
            kind_name(site_host::kind_for(input, kind_override)),
            expected,
            "{input:?}"
        );
    }
}

#[test]
fn a_license_gets_three_staging_sites_per_site() {
    assert_eq!(site_host::staging_allowance(1), 3);
    assert_eq!(site_host::staging_allowance(3), 9);
    assert_eq!(site_host::staging_allowance(0), 0);
}

#[test]
fn registrable_domains_come_from_the_icann_section_of_the_suffix_list() {
    for (host, expected) in REGISTRABLE {
        assert_eq!(site_host::registrable_domain(host).as_deref(), *expected, "{host:?}");
    }
}
