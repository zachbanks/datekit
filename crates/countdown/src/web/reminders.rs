//! Reminders shown once per reminder time. Each time has one alert per
//! channel; cards and the entry page show them together.

use super::layout::{offset_text, title_case};
use crate::model::AlertStatus;
use crate::view::{AlertView, EntryView};
use maud::{Markup, html};

/// The alerts grouped by reminder time (one per channel in each), in
/// order.
pub fn by_time(alerts: &[AlertView]) -> Vec<Vec<&AlertView>> {
    let mut groups: Vec<Vec<&AlertView>> = Vec::new();
    for alert in alerts {
        match groups.iter_mut().find(|g| g[0].offset == alert.offset) {
            Some(group) => group.push(alert),
            None => groups.push(vec![alert]),
        }
    }
    groups
}

/// The status a reminder time shows: a problem on any channel first,
/// then anything still to send, else the first channel's.
fn status(same: &[&AlertView]) -> AlertStatus {
    let has = |s: AlertStatus| same.iter().any(|a| a.status == s);
    [
        AlertStatus::Failed,
        AlertStatus::Missed,
        AlertStatus::Pending,
    ]
    .into_iter()
    .find(|s| has(*s))
    .unwrap_or(same[0].status)
}

/// "Home Assistant: Failed (401) · Pushover: Sent".
fn per_channel(same: &[&AlertView]) -> String {
    let one = |a: &&AlertView| {
        let error = a
            .last_error
            .as_ref()
            .map(|e| format!(" ({e})"))
            .unwrap_or_default();
        format!("{}: {}{error}", a.channel.display_name(), a.status.label())
    };
    same.iter().map(one).collect::<Vec<_>>().join(" · ")
}

/// One chip for a reminder time; the title gives each channel's status.
pub fn chip(same: &[&AlertView]) -> Markup {
    let first = same[0];
    html! {
        span class={ "chip " (status(same).as_str()) }
            title={ (title_case(&first.label)) " · " (first.fire_at_home) " · " (per_channel(same)) } {
            (offset_text(&first.offset))
        }
    }
}

/// The entry page's Alerts table: one row per reminder time. The status
/// is one word when every channel agrees, else each channel's.
pub fn table(entry: &EntryView) -> Markup {
    html! {
        h2.section-label { "Alerts" }
        @if entry.alerts.is_empty() { p.help { "No alerts." } }
        table.alerts {
            @for same in by_time(&entry.alerts) {
                @let first = same[0];
                @let agree = same.iter().all(|a| a.status == first.status && a.last_error.is_none());
                @let channels: Vec<&str> = same.iter().map(|a| a.channel.display_name()).collect();
                tr {
                    td { (chip(&same)) }
                    td { (title_case(&first.label)) }
                    td { (first.fire_at_home) }
                    td { (channels.join(", ")) }
                    td {
                        @if agree { (first.status.label()) } @else { (per_channel(&same)) }
                    }
                }
            }
        }
    }
}
