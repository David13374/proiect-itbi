use super::blocklist::Blocklist;

fn load_test_blocklist() -> Blocklist {
    Blocklist::load_from_file("blocklist.txt").expect("blocklist.txt should load")
}

#[test]
fn addresses_from_blocklist_are_blocked() {
    let blocklist = load_test_blocklist();
    let addresses: Vec<String> = std::fs::read_to_string("blocklist.txt")
        .expect("blocklist.txt should be readable")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| line.trim_end_matches('.').to_ascii_lowercase())
        .collect();

    assert!(!addresses.is_empty(), "the blocklist should contain addresses");

    for address in addresses {
        assert!(
            blocklist.is_blocked(&address),
            "{address} should be blocked"
        );
    }
}

#[test]
fn subdomains_of_blocked_addresses_are_blocked() {
    let blocklist = load_test_blocklist();
    let test_cases = [
        "www.example.com",
        "tracker.ads.google.com",
        "stats.doubleclick.net",
        "analytics.google-analytics.com",
        "subdomain.facebook.com",
    ];

    for address in test_cases {
        assert!(
            blocklist.is_blocked(address),
            "{address} should be blocked"
        );
    }
}

#[test]
fn hardcoded_unblocked_addresses_are_allowed() {
    let blocklist = load_test_blocklist();
    let allowed_addresses = [
        "google.com",
        "microsoft.com",
        "example.org",
        "rust-lang.org",
        "openai.com",
    ];

    for address in allowed_addresses {
        assert!(
            !blocklist.is_blocked(address),
            "{address} should not be blocked"
        );
    }
}

#[test]
fn matching_is_case_insensitive_and_ignores_trailing_dot() {
    let blocklist = load_test_blocklist();

    assert!(blocklist.is_blocked("EXAMPLE.COM."));
    assert!(blocklist.is_blocked("DoubleClick.NET."));
    assert!(blocklist.is_blocked("FACEBOOK.COM"));
}
