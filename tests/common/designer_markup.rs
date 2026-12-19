//! The few pieces of the saved Tank, Aircraft and Ship designer pages the parser tests need.
//!
//! A section is an `<h3>` (or `<h2>`) headline; a chassis or module is a row of its table, its
//! anchor on the `<tr>`, its prerequisites links to the research pages.

pub fn heading(id: &str) -> String {
    format!(
        "<h3><span class=\"mw-headline\" id=\"{id}\">{}</span></h3>\n",
        id.replace('_', " ")
    )
}

/// A table headed by `columns` (the icon column's heading is empty), holding `rows`.
pub fn table(columns: &[&str], rows: &[String]) -> String {
    let headings: String = columns.iter().map(|c| format!("<th>{c}</th>")).collect();
    format!(
        "<table class=\"wikitable\"><tbody><tr>{headings}</tr>{}</tbody></table>\n",
        rows.concat()
    )
}

/// One row, its anchor from the name, the icon first and then `cells`.
pub fn row(name: &str, cells: &[&str]) -> String {
    let id = name.replace(' ', "_");
    let cells: String = cells.iter().map(|c| format!("<td>{c}</td>")).collect();
    format!(
        "<tr id=\"{id}\"><td><a href=\"/File:{id}.png\" class=\"image\">\
         <img alt=\"{name}.png\" src=\"/images/1/11/{id}.png\"></a></td><td>{name} </td>{cells}</tr>"
    )
}

/// A link to a technology, as a Prerequisites cell writes it.
pub fn tech(page: &str, id: &str) -> String {
    format!(
        "<span style=\"white-space:nowrap\"><a href=\"/{page}#{id}\" title=\"{id}\">{id}</a></span>"
    )
}

/// A cost cell, `+20%` written as the page colours it.
pub fn cost(text: &str) -> String {
    format!(
        "<span style=\"color: red;\"><b>{text}</b></span><a href=\"/Production\" title=\"Production cost\">\
         <img alt=\"Production cost\" src=\"/images/4/4b/Production_Cost.png\"></a>"
    )
}

/// An upgrade table: each tier's levels and prerequisites, the effects spanning them all.
pub fn upgrade_table(kind: &str, per_level: &str, tiers: &[(&str, String)]) -> String {
    let rows: String = tiers
        .iter()
        .enumerate()
        .map(|(at, (levels, requires))| {
            let effects = if at == 0 {
                format!(
                    "<td rowspan=\"{}\"><ul><li>Production Cost: <b>+{per_level}</b></li></ul></td>",
                    tiers.len()
                )
            } else {
                String::new()
            };
            format!("<tr><td>{levels} </td>{effects}<td>{requires} </td></tr>")
        })
        .collect();
    format!(
        "<table class=\"wikitable plainlist\"><tbody><tr><th>{kind} Upgrade Levels </th>\
         <th>Effects per Upgrade Level </th><th>Prerequisites </th></tr>{rows}</tbody></table>\n"
    )
}

/// One row of the Aircraft designer page, its anchor on a mark in its name cell rather than on
/// the `<tr>`.
pub fn marked_row(name: &str, cells: &[&str]) -> String {
    let id = name.replace(' ', "_");
    let cells: String = cells.iter().map(|c| format!("<td>{c}</td>")).collect();
    format!(
        "<tr><td><a href=\"/File:{id}.png\" class=\"image\">\
         <img alt=\"{name}.png\" src=\"/images/1/11/{id}.png\"></a></td>\
         <td><span id=\"{id}\"></span>{name} </td>{cells}</tr>"
    )
}

/// An *Eligible Frames* cell: one item per airframe rule.
pub fn frames(items: &[&str]) -> String {
    let items: String = items.iter().map(|i| format!("<li>{i}</li>")).collect();
    format!("<ul>{items}</ul>")
}

/// One row of a Ship designer hull table: its name cell says only `short` (`Early` under
/// *Destroyer*), its full name being its picture's words.
pub fn hull_row(name: &str, short: &str, cells: &[&str]) -> String {
    let id = name.replace(' ', "_");
    let cells: String = cells.iter().map(|c| format!("<td>{c}</td>")).collect();
    format!(
        "<tr><td><a href=\"/File:{id}.png\" class=\"image\" title=\"{name}\">\
         <img alt=\"{name}\" src=\"/images/thumb/1/11/{id}.png/150px-{id}.png\"></a></td>\
         <td><span id=\"{id}\"></span>{short} </td>{cells}</tr>"
    )
}

/// A link to a hull or a class of hulls on the Ship designer page, as an *Eligible Hulls* item
/// writes it.
pub fn hull_link(anchor: &str, words: &str) -> String {
    format!("<a href=\"#{anchor}\">{words}</a>")
}
