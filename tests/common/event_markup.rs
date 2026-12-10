//! The few boxes of the saved event and decision pages the parser tests need.

pub fn heading(level: u8, title: &str) -> String {
    let anchor = title.replace(' ', "_");
    format!("<h{level}><span class=\"mw-headline\" id=\"{anchor}\">{title}</span></h{level}>\n")
}

/// A box with its title, the game's id when there is one, and what goes inside.
pub fn event_box(id: Option<&str>, title: &str, inside: &str) -> String {
    let anchor = title.replace(' ', "_");
    let id = id
        .map(|id| {
            format!(
                "<span id=\"{id}\"></span><div style=\"float:right\"><abbr title=\"{id}\">id</abbr></div>"
            )
        })
        .unwrap_or_default();
    format!(
        "<div class=\"eu4box eu4box-inline\"><div class=\"heading\"><div>{id}\
         <h3><span class=\"mw-headline\" id=\"{anchor}\">{title}</span></h3></div></div>\
         <hr><div class=\"mw-collapsible\"><div class=\"mw-collapsible-content\">{inside}</div></div></div>\n"
    )
}

/// A subheading and its list, in a cell as the wiki lays them out.
pub fn listed(subheading: &str, items: &[String]) -> String {
    let items: String = items
        .iter()
        .map(|item| format!("<li>{item}</li>"))
        .collect();
    format!(
        "<table><tbody><tr><td><span class=\"subheading\">{subheading}</span> <ul>{items}</ul></td></tr></tbody></table>"
    )
}

pub fn option(words: &str) -> String {
    format!(
        "<div><div class=\"option_button\"><img src=\"/b.png\"></div>\
         <div class=\"option_title\"><b>{words}</b></div></div><ul><li>effect</li></ul>"
    )
}

pub fn focus_trigger(anchor: &str) -> String {
    let name = anchor.replace('_', " ");
    format!(
        "German focus <a href=\"/File:Goal.png\" class=\"image\"><img src=\"/g.png\"></a> \
         <a href=\"/German_national_focus_tree#{anchor}\" title=\"German national focus tree\">{name}</a>"
    )
}

pub fn event_trigger(id: &str, name: &str) -> String {
    format!(
        "German event <a href=\"/German_events#{id}\" title=\"German events\"><i>\"{name}\"</i></a>"
    )
}

pub fn cost(points: u32) -> String {
    format!(
        "This decision costs <b>{points}</b> <a href=\"/Government#Political_power\">Political Power</a> to take. "
    )
}
