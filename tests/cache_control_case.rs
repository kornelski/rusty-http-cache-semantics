//! Cache directives are compared case-insensitively (RFC 9111, 5.2).

use http::{Request, Response};
use http_cache_semantics::{CacheOptions, CachePolicy};
use std::time::{Duration, UNIX_EPOCH};

fn policy(cache_control: &str) -> CachePolicy {
    let req = Request::get("http://example.com/tile").body(()).unwrap();
    let res = Response::builder()
        .status(200)
        .header("cache-control", cache_control)
        .body(())
        .unwrap();
    let options = CacheOptions {
        shared: false,
        ..CacheOptions::default()
    };
    let now = UNIX_EPOCH + Duration::from_secs(1_000_000);
    CachePolicy::new_options(&req, &res, now, options)
}

#[test]
fn no_store_in_any_case_is_no_store() {
    for cc in ["no-store", "No-Store", "NO-STORE"] {
        assert!(!policy(cc).is_storable(), "{cc}");
    }
}

#[test]
fn max_age_in_any_case_is_a_lifetime() {
    let now = UNIX_EPOCH + Duration::from_secs(1_000_000);
    for cc in ["max-age=60", "Max-Age=60", "MAX-AGE=60"] {
        assert_eq!(policy(cc).time_to_live(now), Duration::from_secs(60), "{cc}");
    }
}

#[test]
fn no_cache_in_any_case_is_no_cache() {
    let now = UNIX_EPOCH + Duration::from_secs(1_000_000);
    for cc in ["max-age=60, no-cache", "max-age=60, No-Cache"] {
        assert!(policy(cc).is_stale(now), "{cc}");
    }
}
