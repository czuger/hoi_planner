//! The few pieces of the saved Construction page and list of states the parser tests need.
//!
//! A building is a row of one of the page's tables, its anchor on the `<tr>`; a state is a row
//! of the list's one table, whose counts are headed by pictures.

pub fn heading(title: &str) -> String {
    let anchor = title.replace(' ', "_");
    format!("<h2><span class=\"mw-headline\" id=\"{anchor}\">{title}</span></h2>\n")
}

/// A table of buildings, headed the way the page heads them, a footnote on the cost.
pub fn building_table(rows: &[String]) -> String {
    format!(
        "<table class=\"wikitable\"><tbody><tr><th>Icon</th><th>Name</th>\
         <th>Cost<sup>[1]</sup></th><th>Max level</th><th>Effects</th></tr>{}</tbody></table>\n",
        rows.concat()
    )
}

/// One building's row.
pub fn building_row(name: &str, cost: &str, max_level: &str) -> String {
    let id = name.replace(' ', "_");
    format!(
        "<tr id=\"{id}\"><td><a href=\"/File:{id}.png\" class=\"image\">\
         <img alt=\"{name}.png\" src=\"/images/3/37/{id}.png\"></a></td>\
         <td>{name}</td><td>{cost}</td><td>{max_level}</td><td>Some effect</td></tr>"
    )
}

/// The list of states: a heading row, the counts headed by pictures, and a row per state.
pub fn state_table(rows: &[String]) -> String {
    let picture = |title: &str| {
        format!(
            "<th><a href=\"/{title}\" title=\"{title}\"><img src=\"/images/{title}.png\"></a></th>"
        )
    };
    format!(
        "<table class=\"wikitable sortable\"><tbody><tr><th>ID</th><th>Name</th>\
         <th>State category</th><th>Country (Owner)</th>{}{}{}{}{}</tr>{}</tbody></table>",
        picture("Infrastructure"),
        picture("Building slot"),
        picture("Military factory"),
        picture("Naval dockyard"),
        picture("Civilian factory"),
        rows.concat()
    )
}

/// One state's row, its counts in the heading's order: infrastructure, slots, military,
/// dockyards, civilian.
pub fn state_row(id: &str, name: &str, owner: &str, counts: [i64; 5]) -> String {
    let counts: String = counts.iter().map(|n| format!("<td>{n}</td>")).collect();
    format!(
        "<tr><td>{id}</td><td>{name}</td><td>city</td>\
         <td><a href=\"/{owner}\">{owner}</a></td>{counts}</tr>"
    )
}
