//! The few pieces of the saved doctrine pages the parser tests need.
//!
//! A doctrine is an `<h4>` in a table cell, with its icon and a list of effects; a subdoctrine's
//! row comes after a row of headings naming its milestones.

pub fn heading(level: u8, title: &str) -> String {
    let anchor = title.replace(' ', "_");
    format!("<h{level}><span class=\"mw-headline\" id=\"{anchor}\">{title}</span></h{level}>\n")
}

/// A doctrine's cell; `before` goes above its icon, where the wiki puts a DLC notice.
pub fn doctrine_cell(name: &str, effects: &[&str], before: &str) -> String {
    let file = name.replace(' ', "_");
    let items: String = effects
        .iter()
        .map(|effect| format!("<li>{effect}</li>"))
        .collect();
    format!(
        "<td>{before}<div style=\"display:flex;\"><a href=\"/File:{file}.png\" class=\"image\">\
         <img alt=\"{name} icon\" src=\"/images/8/80/{file}.png\"></a><div>\
         <h4><span id=\"{file}.27\"></span><span class=\"mw-headline\" id=\"{file}\">{name}</span></h4>\
         <div class=\"plainlist\"><ul>{items}</ul></div></div></div>\
         <div style=\"font-style: italic;\">A description.</div></td>"
    )
}

/// The grand doctrines' table: one row of cells.
pub fn grand_table(cells: &[String]) -> String {
    format!(
        "<table class=\"wikitable\"><caption>Grand Doctrines</caption><tbody><tr>{}</tr></tbody></table>\n",
        cells.concat()
    )
}

/// A track's table: per subdoctrine, a row naming its milestones, then its own row.
pub fn track_table(subdoctrines: &[(String, &[&str])]) -> String {
    let bodies: String = subdoctrines
        .iter()
        .map(|(cell, milestones)| {
            let headings: String = milestones
                .iter()
                .enumerate()
                .map(|(at, name)| {
                    format!(
                        "<th>{} <a href=\"/Doctrine\"><img alt=\"Mastery\" src=\"/m.png\"></a> <br> {name}</th>",
                        (at + 1) * 100
                    )
                })
                .collect();
            format!("<tbody><tr><th>Subdoctrine</th>{headings}</tr><tr>{cell}<td>milestone</td></tr></tbody>")
        })
        .collect();
    format!("<table class=\"wikitable\">{bodies}</table>\n")
}

/// The starting doctrines' table: `(doctrine, 1936 countries, 1939 countries)`.
pub fn starting_table(rows: &[(&str, &str, &str)]) -> String {
    let body: String = rows
        .iter()
        .map(|(doctrine, countries, later)| {
            format!(
                "<tr><td><a href=\"#{doctrine}\">{doctrine}</a></td><td><ul><li>{countries}</li></ul></td>\
                 <td><ul><li>{later}</li></ul></td></tr>"
            )
        })
        .collect();
    format!(
        "<table class=\"mildtable\"><tbody><tr><th>Starting Doctrine</th><th>Countries</th>\
         <th>Countries (1939 Only)</th></tr>{body}</tbody></table>\n"
    )
}
