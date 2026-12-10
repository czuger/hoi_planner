use crate::data_files::DataFiles;
use crate::error::AppError;
use crate::service::data_file::{read_file, write_json};
use crate::wiki::{DoctrinePageSource, parse_doctrine_pages};

/// Reads the saved doctrine pages into `data/doctrines.json`, which the binary compiles in.
///
/// # Returns
/// How many doctrines were read.
///
/// # Errors
/// Fails when a page is missing or unreadable, the pages hold no doctrine, or the JSON cannot
/// be written.
pub fn parse_doctrines(files: &DataFiles) -> Result<usize, AppError> {
    let pages: Vec<(&str, String)> = files
        .doctrine_pages
        .iter()
        .map(|page| Ok((page.folder, read_file(&page.path)?)))
        .collect::<Result<_, AppError>>()?;
    let sources: Vec<DoctrinePageSource<'_>> = pages
        .iter()
        .map(|(folder, markup)| DoctrinePageSource { folder, markup })
        .collect();
    let doctrines = parse_doctrine_pages(&sources);
    if doctrines.is_empty() {
        return Err(AppError::NothingParsed {
            what: "Aucune doctrine",
        });
    }
    write_json(&files.doctrines_json, &doctrines)?;
    Ok(doctrines.len())
}
