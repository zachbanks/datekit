//! Groups: entries collected under a name, shown as one bordered section.

mod common;

use axum::http::StatusCode;
use common::Harness;
use serde_json::json;

#[tokio::test]
async fn quick_add_and_the_api_set_the_group() {
    let h = Harness::new();
    let e = h.add("Oil change 8/1/2026 /Car").await;
    assert_eq!(e["group"], "Car");
    let path = format!("/api/v1/entries/{}", e["id"]);

    let (_, e) = h.patch(&path, json!({ "group": "  Home repairs " })).await;
    assert_eq!(e["group"], "Home repairs");
    let (_, e) = h.patch(&path, json!({ "group": "" })).await;
    assert_eq!(e["group"], json!(null));

    let long = "x".repeat(41);
    let (status, _) = h.patch(&path, json!({ "group": long })).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (_, e) = h
        .post(
            "/api/v1/entries",
            json!({ "line": "Taxes 4/15/2027", "group": "Money" }),
        )
        .await;
    assert_eq!(e["group"], "Money");
}

#[tokio::test]
async fn the_board_shows_each_group_as_one_bordered_section() {
    let h = Harness::new();
    h.add("Loose 7/20/2026").await;
    h.add("Oil change 8/1/2026 /Car").await;
    h.add("Registration 9/1/2026 /Car").await;
    h.add("Furnace filter 7/30/2026 /Home").await;

    let html = h.html("/cards").await;
    let sections: Vec<&str> = html.split("<section class=\"group\"").collect();
    assert_eq!(sections.len(), 3, "two group sections: {html}");
    // Soonest first: each block sits where its first card falls.
    assert!(
        sections[0].contains("Loose"),
        "the soonest card is ungrouped"
    );
    assert!(!sections[0].contains("Oil change"));
    assert!(sections[1].contains(">Home<") && sections[1].contains("Furnace filter"));
    assert!(sections[2].contains(">Car<") && sections[2].contains("Oil change"));
    assert!(sections[2].contains("Registration") && !sections[2].contains("Furnace"));
}

#[tokio::test]
async fn the_entry_form_sets_the_group_and_offers_the_names() {
    let h = Harness::new();
    h.add("Oil change 8/1/2026 /Car").await;
    let e = h.add("Tires 10/1/2026").await;
    let path = format!("/entries/{}", e["id"]);

    let page = h.html(&format!("{path}/edit")).await;
    assert!(page.contains("name=\"group\" value=\"\" checked"), "{page}");
    assert!(page.contains("name=\"group\" value=\"Car\""), "{page}");

    let res = h
        .form(
            &path,
            &[("title", "Tires"), ("date", "10/1/2026"), ("group", "Car")],
        )
        .await;
    assert_eq!(res.status, StatusCode::SEE_OTHER, "{}", res.body);
    let e = h.get(&format!("/api/v1{path}")).await;
    assert_eq!(e["group"], "Car");
}

/// Where each title shows among the cards (not the banner's Next Up).
async fn board_order(h: &Harness, names: &[&str]) -> Vec<usize> {
    let html = h.html("/").await;
    let board = &html[html.find("class=\"cards").expect("cards")..];
    let at = |n: &&str| {
        board
            .find(&format!(">{n}<"))
            .unwrap_or_else(|| panic!("{n}: {board}"))
    };
    names.iter().map(at).collect()
}

#[tokio::test]
async fn groups_follow_the_sort_by_their_first_countdown() {
    let h = Harness::new();
    h.add("Far off 12/1/2030").await;
    h.add("Soon thing 1/1/2030 /Holidays").await;
    h.add("Middle thing 6/1/2030 /Bills").await;

    let at = board_order(&h, &["Soon thing", "Middle thing", "Far off"]).await;
    assert!(at[0] < at[1] && at[1] < at[2], "soonest: {at:?}");

    let res = h.form("/cards/sort", &[("sort", "latest")]).await;
    assert!(res.status.is_redirection(), "{} {}", res.status, res.body);
    let at = board_order(&h, &["Soon thing", "Middle thing", "Far off"]).await;
    assert!(at[2] < at[1] && at[1] < at[0], "latest: {at:?}");
}
