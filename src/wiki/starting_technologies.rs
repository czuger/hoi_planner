use std::collections::{HashMap, HashSet};

use crate::domain::Technology;
use crate::wiki::starting_research::StartingResearch;

/// The country page still names hulls after their generation, the research pages after their
/// year: « Basic Destroyer » is « 1936 Destroyer ».
const HULL_GENERATIONS: [(&str, &str); 4] = [
    ("early", "1922"),
    ("basic", "1936"),
    ("improved", "1940"),
    ("advanced", "1944"),
];

/// Flags the technologies each start date gives the country (`Technology::starting`), with
/// everything they need, as the country page lists only the latest of a line.
///
/// A name is matched against the catalog's names, ignoring case, spaces and punctuation; then
/// with a hull's generation turned into its year; then as the start of a single name, which is
/// how « Improved Light Tank » finds its chassis. Returns the names nothing matched, once each.
pub fn mark_starting(
    technologies: &mut [Technology],
    research: &[StartingResearch],
) -> Vec<String> {
    let mut unknown: Vec<String> = Vec::new();
    for start in research {
        let mut owned: HashSet<String> = HashSet::new();
        for name in &start.names {
            match find(technologies, name) {
                Some(id) => {
                    owned.insert(id);
                }
                None if !unknown.contains(name) => unknown.push(name.clone()),
                None => {}
            }
        }
        let owned = with_prerequisites(technologies, owned);
        for technology in technologies.iter_mut() {
            if owned.contains(&technology.id) && !technology.starting.contains(&start.year) {
                technology.starting.push(start.year);
            }
        }
    }
    unknown
}

/// Lowercase letters and digits only: « Inter-War Armored Car » is « Interwar Armored Car ».
fn key(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn find(technologies: &[Technology], name: &str) -> Option<String> {
    let exact = |wanted: &str| {
        technologies
            .iter()
            .find(|technology| key(&technology.name) == wanted)
            .map(|technology| technology.id.clone())
    };
    let wanted = key(name);
    if let Some(id) = exact(&wanted) {
        return Some(id);
    }
    if let Some(id) = by_year(name).and_then(|renamed| exact(&key(&renamed))) {
        return Some(id);
    }
    let mut starting_with = technologies
        .iter()
        .filter(|technology| key(&technology.name).starts_with(&wanted));
    match (starting_with.next(), starting_with.next()) {
        (Some(only), None) => Some(only.id.clone()),
        _ => None,
    }
}

/// « Basic Destroyer » as « 1936 Destroyer », or None when the name names no generation.
fn by_year(name: &str) -> Option<String> {
    let (first, rest) = name.split_once(' ')?;
    HULL_GENERATIONS
        .iter()
        .find(|(generation, _)| first.eq_ignore_ascii_case(generation))
        .map(|(_, year)| format!("{year} {rest}"))
}

/// What `owned` needs, all the way down. A « one of » group nothing owned meets is left
/// alone, as the page does not say which.
fn with_prerequisites(technologies: &[Technology], mut owned: HashSet<String>) -> HashSet<String> {
    let by_id: HashMap<&str, &Technology> = technologies
        .iter()
        .map(|technology| (technology.id.as_str(), technology))
        .collect();
    let mut pending: Vec<String> = owned.iter().cloned().collect();
    while let Some(id) = pending.pop() {
        let Some(technology) = by_id.get(id.as_str()) else {
            continue;
        };
        for group in &technology.requires {
            if group.iter().any(|member| owned.contains(member)) {
                continue;
            }
            if let [only] = group.as_slice()
                && owned.insert(only.clone())
            {
                pending.push(only.clone());
            }
        }
    }
    owned
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tech(id: &str, name: &str, requires: &[&[&str]]) -> Technology {
        Technology {
            id: id.to_string(),
            name: name.to_string(),
            icon: String::new(),
            icon_page: String::new(),
            domain: "Marine".to_string(),
            section: "Hulls".to_string(),
            position: 0,
            year: Some(1936),
            base_days: None,
            requires: requires
                .iter()
                .map(|group| group.iter().map(|id| id.to_string()).collect())
                .collect(),
            excludes: Vec::new(),
            starting: Vec::new(),
        }
    }

    fn start(year: i64, names: &[&str]) -> StartingResearch {
        StartingResearch {
            year,
            names: names.iter().map(|name| name.to_string()).collect(),
        }
    }

    fn starting(technologies: &[Technology], id: &str) -> Vec<i64> {
        technologies
            .iter()
            .find(|technology| technology.id == id)
            .map(|technology| technology.starting.clone())
            .unwrap_or_default()
    }

    #[test]
    fn a_listed_technology_brings_what_it_needs() {
        let mut techs = vec![
            tech("Basic", "Basic Infantry equipment", &[]),
            tech("One", "Infantry Equipment I", &[&["Basic"]]),
            tech("Two", "Infantry Equipment II", &[&["One"]]),
        ];
        let unknown = mark_starting(&mut techs, &[start(1936, &["Infantry Equipment I"])]);
        assert!(unknown.is_empty());
        assert_eq!(starting(&techs, "Basic"), vec![1936]);
        assert_eq!(starting(&techs, "One"), vec![1936]);
        assert!(starting(&techs, "Two").is_empty());
    }

    #[test]
    fn each_start_date_is_marked_on_its_own() {
        let mut techs = vec![
            tech("One", "Infantry Equipment I", &[]),
            tech("Two", "Infantry Equipment II", &[&["One"]]),
        ];
        mark_starting(
            &mut techs,
            &[
                start(1936, &["Infantry Equipment I"]),
                start(1939, &["Infantry Equipment II"]),
            ],
        );
        assert_eq!(starting(&techs, "One"), vec![1936, 1939]);
        assert_eq!(starting(&techs, "Two"), vec![1939]);
    }

    #[test]
    fn the_country_page_s_older_names_are_matched() {
        let mut techs = vec![
            tech("Interwar_Armored_Car", "Interwar Armored Car", &[]),
            tech("1936_Destroyer", "1936 Destroyer", &[]),
            tech(
                "Improved_Light_Tank_Chassis",
                "Improved Light Tank Chassis",
                &[],
            ),
            tech("panzerschiffe", "panzerschiffe", &[]),
        ];
        let unknown = mark_starting(
            &mut techs,
            &[start(
                1936,
                &[
                    "Inter-War Armored Car",
                    "Basic Destroyer",
                    "Improved Light Tank",
                    "Panzerschiff",
                    "Midget Submarine",
                ],
            )],
        );
        assert_eq!(unknown, vec!["Midget Submarine".to_string()]);
        assert!(
            techs
                .iter()
                .all(|technology| technology.starting == vec![1936])
        );
    }

    #[test]
    fn a_name_starting_several_others_matches_none() {
        let mut techs = vec![
            tech("A", "Basic Light Tank Chassis", &[]),
            tech("B", "Basic Light Battery", &[]),
        ];
        let unknown = mark_starting(&mut techs, &[start(1936, &["Basic Light"])]);
        assert_eq!(unknown, vec!["Basic Light".to_string()]);
    }

    #[test]
    fn a_one_of_group_nothing_meets_is_not_guessed() {
        let mut techs = vec![
            tech("A", "Option A", &[]),
            tech("B", "Option B", &[]),
            tech("C", "Either", &[&["A", "B"]]),
        ];
        mark_starting(&mut techs, &[start(1936, &["Either"])]);
        assert!(starting(&techs, "A").is_empty());
        assert!(starting(&techs, "B").is_empty());
    }
}
