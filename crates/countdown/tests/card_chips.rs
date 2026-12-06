//! Reminder chips on board cards: one chip per reminder time, however
//! many channels send it.

mod common;

use common::{Harness, utc};
use countdown::sender::SendOutcome;
use serde_json::json;

/// The chips in the first card on the board, as (class, title, text).
async fn chips(h: &Harness) -> Vec<(String, String, String)> {
    let html = h.html("/cards").await;
    let start = html.find("<div class=\"chips\">").expect("chips");
    let block = &html[start..start + html[start..].find("</div>").expect("end")];
    block
        .split("<span class=\"chip ")
        .skip(1)
        .map(|c| {
            let class = c[..c.find('"').unwrap()].to_string();
            let title = c[c.find("title=\"").unwrap() + 7..]
                .split('"')
                .next()
                .unwrap()
                .to_string();
            let text = c[c.find('>').unwrap() + 1..c.find("</span>").unwrap()].to_string();
            (class, title, text)
        })
        .collect()
}

async fn both_channels() -> Harness {
    let h = Harness::new();
    h.patch(
        "/api/v1/settings",
        json!({ "default_channels": "ha,pushover" }),
    )
    .await;
    h
}

#[tokio::test]
async fn each_reminder_shows_once_with_every_channel_in_its_title() {
    let h = both_channels().await;
    h.add("Trip 7/10/2026 @7d,0").await;
    let chips = chips(&h).await;
    let texts: Vec<&str> = chips.iter().map(|c| c.2.as_str()).collect();
    assert_eq!(texts, ["7d", "Due"], "{chips:?}");
    let title = &chips[0].1;
    assert!(
        title.contains("Home Assistant") && title.contains("Pushover"),
        "{title}"
    );
}

#[tokio::test]
async fn a_failed_channel_marks_the_chip_failed() {
    let h = both_channels().await;
    h.add("Trip 7/10/2026 @0").await;
    h.ha.queue([SendOutcome::Permanent("401".into())]);
    h.tick_at(utc(2026, 7, 10, 13, 0)).await;
    let chips = chips(&h).await;
    assert_eq!(chips.len(), 1, "{chips:?}");
    assert_eq!(chips[0].0, "failed", "{chips:?}");
    assert!(chips[0].1.contains("Pushover: Sent"), "{chips:?}");
    assert!(chips[0].1.contains("Home Assistant: Failed"), "{chips:?}");
}
