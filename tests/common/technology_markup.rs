//! The few rows of the saved research pages the parser tests need.
//!
//! A row is the technology, its year, its research time, its prerequisites and its effects. The
//! secret-tech tables only have the first, the fourth and the last.

pub fn heading(level: u8, title: &str) -> String {
    let anchor = title.replace(' ', "_");
    format!("<h{level}><span class=\"mw-headline\" id=\"{anchor}\">{title}</span></h{level}>\n")
}

pub fn notice(text: &str) -> String {
    format!(
        "<table class=\"metadata plainlinks ambox mbox-small-left ambox-notice\"><tbody><tr>\
         <td class=\"mbox-text\">{text}</td></tr></tbody></table>\n"
    )
}

pub fn community_notice() -> String {
    notice("This is a community maintained wiki. If you spot a mistake, please help.")
}

pub fn dlc_off(dlc: &str) -> String {
    notice(&format!("Available only with the {dlc} DLC disabled."))
}

pub fn dlc_on(dlc: &str) -> String {
    notice(&format!("Available only with the {dlc} DLC enabled."))
}

/// The name cell: `anchors` are the empty spans the wiki leaves, the last one beside the name.
pub fn name_cell(name: &str, anchors: &[&str]) -> String {
    let (beside, before) = anchors.split_last().expect("at least one anchor");
    let spare: String = before
        .iter()
        .map(|anchor| format!("<span id=\"{anchor}\"></span>"))
        .collect();
    let file = name.replace(' ', "_");
    format!(
        "<td><div style=\"display:flex; align-items:center;\">{spare}\
         <a href=\"/File:{file}.png\" class=\"image\" title=\"{name} icon\">\
         <img alt=\"{name} icon\" src=\"/images/9/94/{file}.png\"></a>\
         <div style=\"margin-left:5px;\"><div style=\"font-weight: bold; font-size:larger;\">\
         {name}<span id=\"{beside}\"></span></div></div></div></td>"
    )
}

/// A prerequisite as the wiki links it: the icon's file, then the anchor.
pub fn link_to(anchor: &str) -> String {
    link_on_page("", anchor)
}

pub fn link_on_page(page: &str, anchor: &str) -> String {
    let name = anchor.replace('_', " ");
    format!(
        "<span style=\"white-space:nowrap\"><a href=\"/File:{anchor}.png\" class=\"image\" \
         title=\"link= #{name}\"><img src=\"/images/thumb/1/11/{anchor}.png/22px-{anchor}.png\">\
         </a> <a href=\"{page}#{anchor}\">{name}</a></span>"
    )
}

pub fn excludes(anchor: &str) -> String {
    format!(
        "<br><span style=\"color: red;\"><b>Excludes</b></span> {}",
        link_to(anchor)
    )
}

pub fn one_of(anchors: &[&str]) -> String {
    let items: String = anchors
        .iter()
        .map(|anchor| format!("<li>{}</li>", link_to(anchor)))
        .collect();
    format!("One of:<div class=\"plainlist\"><ul>{items}</ul></div>")
}

pub fn row(name: &str, year: i64, prerequisites: &str) -> String {
    let anchor = name.replace(' ', "_");
    row_with_anchors(name, &[&anchor], year, prerequisites)
}

pub fn row_with_anchors(name: &str, anchors: &[&str], year: i64, prerequisites: &str) -> String {
    row_with_effects(name, anchors, year, prerequisites, "effects")
}

/// A row whose Effects cell holds `effects`, under its collapsed "Enables".
pub fn row_with_effects(
    name: &str,
    anchors: &[&str],
    year: i64,
    prerequisites: &str,
    effects: &str,
) -> String {
    format!(
        "<tr>\n{}\n<td>{year}\n</td>\n<td style=\"text-align: center;\">220 days\n</td>\n\
         <td>{prerequisites}\n</td>\n<td><div class=\"collapse-template mw-collapsible\">\
         <center><b>Enables</b></center>{effects}</div></td></tr>\n",
        name_cell(name, anchors)
    )
}

/// What a box shows: resources, picture, stats with the production cost among them.
fn box_body(resources: &str, picture: &str, stats: &str, cost: &str) -> String {
    format!(
        "<div style=\"z-index: 1;\">{resources}</div>\
         <div style=\"padding: 8px;\"><a href=\"/File:{picture}.png\" class=\"image\">\
         <img alt=\"{picture}.png\" src=\"/images/0/08/{picture}.png\"></a></div><hr>\
         <div style=\"float: left; width:50%;\">{stats}<hr>\
         <a href=\"/Production\" title=\"Production cost\"><img alt=\"Production cost\" \
         src=\"/images/4/4b/Production_Cost.png\"></a><a href=\"/Production\" \
         title=\"Production\">Production cost</a>:<div style=\"float:right;\">{cost}</div></div>"
    )
}

fn steel(amount: u32) -> String {
    format!(
        "{amount}<a href=\"/Production#Resources\" title=\"Steel\"><img alt=\"Steel\" \
         src=\"/images/thumb/c/c9/Steel.png/22px-Steel.png\"></a>"
    )
}

fn land_box(name: &str, body: &str) -> String {
    anchored_box(name, &name.replace(' ', "_"), body)
}

fn anchored_box(name: &str, anchor: &str, body: &str) -> String {
    format!(
        "<div style=\"width:31em;\" class=\"eu4box eu4box-inline\"><div class=\"heading\">\
         <div style=\"; text-align:left\"><div style=\"font-weight: bold;\" \
         id=\"{anchor}\">{name}</div></div></div>{body}</div>"
    )
}

fn listed_anchor(name: &str) -> String {
    format!("{}_(Equipment)", name.replace(' ', "_"))
}

/// An item as the artillery page lists it, in a section of its own outside the tables.
pub fn listed_item_box(name: &str, cost: &str) -> String {
    let picture = name.replace(' ', "_");
    anchored_box(
        name,
        &listed_anchor(name),
        &box_body(
            &steel(2),
            &picture,
            "Reliability:<div style=\"float:right;\">80%</div>",
            cost,
        ),
    )
}

/// What a row's Effects cell shows instead of a listed item's box: a link down to it.
pub fn link_to_listed(name: &str) -> String {
    format!("<a href=\"#{}\">{name}</a>", listed_anchor(name))
}

/// An item a factory produces, as a land or air technology shows it.
pub fn item_box(name: &str, cost: &str) -> String {
    let picture = name.replace(' ', "_");
    land_box(
        name,
        &box_body(
            &steel(2),
            &picture,
            "Reliability:<div style=\"float:right;\">90%</div>",
            cost,
        ),
    )
}

/// A module of a design: it takes resources, but changes the stats of what it is fitted to.
pub fn module_box(name: &str, cost: &str) -> String {
    let picture = name.replace(' ', "_");
    let stats = "Reliability:<div style=\"float:right;\"><span style=\"color: red;\">\
                 <b>-35%</b></span></div>";
    land_box(name, &box_body(&steel(5), &picture, stats, cost))
}

/// A unit a technology unlocks: no resources, no cost.
pub fn unit_box(name: &str) -> String {
    land_box(
        name,
        "<div style=\"padding: 8px;\"><a href=\"/File:Unit.png\" class=\"image\">\
         <img src=\"/images/1/11/Unit.png\"></a></div>Manpower:<div>1000</div>",
    )
}

/// A ship's part as a naval technology shows it, in a collapsed table; a hull has a crew.
fn naval_table(name: &str, cost: &str, crew: bool) -> String {
    let file = name.replace(' ', "_");
    let crew = if crew {
        "<tr><td><b>Service manpower:</b> <span style=\"float:right;\">325</span></td></tr>"
    } else {
        "<tr><td><b>Heavy attack:</b> <span style=\"float:right;\">18.0</span></td></tr>"
    };
    format!(
        "<table class=\"wikitable mw-collapsible innercollapse mw-collapsed\"><tbody>\
         <tr><th colspan=\"2\"></th></tr>\
         <tr><td colspan=\"2\"><b>2</b> <a href=\"/Production#Resources\" title=\"Steel\">\
         <img alt=\"Steel\" src=\"/images/thumb/c/c9/Steel.png/22px-Steel.png\"></a></td></tr>\
         <tr><td colspan=\"2\"><a href=\"/File:{file}.png\" class=\"image\" title=\"{name}\">\
         <img alt=\"{name}\" src=\"/images/2/26/{file}.png\"></a> \
         <a href=\"/Ship_designer#{file}\" title=\"Ship designer\">{name}</a></td></tr>\
         {crew}<tr><td><b>Production cost:</b> <span style=\"float:right;\">{cost}</span>\
         </td></tr></tbody></table>"
    )
}

/// A hull, which dockyards build.
pub fn hull_box(name: &str, cost: &str) -> String {
    naval_table(name, cost, true)
}

/// A ship's module, which has no crew.
pub fn battery_box(name: &str, cost: &str) -> String {
    naval_table(name, cost, false)
}

/// A row of a secret-tech table.
pub fn secret_row(name: &str, cell: &str) -> String {
    let anchor = name.replace(' ', "_");
    format!(
        "<tr>\n{}\n<td>{cell}\n</td>\n<td>effects</td></tr>\n",
        name_cell(name, &[&anchor])
    )
}

/// A table in the shape of the page, under the class the page gives it.
pub fn table(class: &str, rows: &[String]) -> String {
    format!(
        "<table class=\"{class}\">\n<tbody><tr>\n<th>Technology\n</th>\n<th>Year\n</th>\n\
         <th><span style=\"white-space:nowrap\">Base time</span>\n</th>\n<th>Prerequisites\n</th>\n\
         <th>Effects\n</th></tr>\n{}</tbody></table>\n",
        rows.concat()
    )
}

pub fn wikitable(rows: &[String]) -> String {
    table("wikitable", rows)
}

pub fn secret_table(rows: &[String]) -> String {
    format!(
        "<table class=\"wikitable\">\n<tbody><tr>\n<th>Technology\n</th>\n<th>Prerequisites\n</th>\n\
         <th>Effects\n</th></tr>\n{}</tbody></table>\n",
        rows.concat()
    )
}
