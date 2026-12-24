//! Reads the CSV files that officers export from a spreadsheet.

use std::io::Read;

use anyhow::{Result, anyhow, bail};

use crate::catalog::simplify;

pub struct Line<'a> {
    pub number: u64,
    headers: &'a [String],
    record: &'a csv::StringRecord,
}

impl Line<'_> {
    /// The text under a heading, or nothing if the file doesn't have that column.
    pub fn cell(&self, heading: &str) -> &str {
        let column = self.headers.iter().position(|h| *h == simplify(heading));
        column.and_then(|i| self.record.get(i)).unwrap_or("")
    }

    /// The full name and email.
    pub fn person(&self, problems: &mut Vec<String>) -> (String, String) {
        let words: Vec<_> = self.cell("Full name").split_whitespace().collect();
        if words.is_empty() {
            problems.push("the name is missing.".to_owned());
        }
        let email = self.cell("Email").to_lowercase();
        let is_dlsu = email
            .strip_suffix("@dlsu.edu.ph")
            .is_some_and(|user| !user.is_empty() && !user.contains([' ', '@', '<', ',']));
        if !is_dlsu {
            problems.push("the email has to end in @dlsu.edu.ph.".to_owned());
        }
        (words.join(" "), email)
    }
}

/// Reads every row and collects every mistake, so the file can be fixed in one go.
pub fn read<T>(
    file: impl Read,
    required: &[&str],
    mut parse: impl FnMut(&Line) -> std::result::Result<T, Vec<String>>,
) -> Result<(Vec<T>, Vec<String>)> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(file);
    // Excel marks the start of the file with an invisible character, which `simplify` drops.
    let headers: Vec<String> = reader
        .headers()
        .map_err(unreadable)?
        .iter()
        .map(|h| match simplify(h).as_str() {
            "dlsuemail" | "emailaddress" | "dlsuemailaddress" => "email".to_owned(),
            "name" => "fullname".to_owned(),
            other => other.to_owned(),
        })
        .collect();
    let missing: Vec<&str> = required
        .iter()
        .copied()
        .filter(|name| !headers.contains(&simplify(name)))
        .collect();
    if !missing.is_empty() {
        bail!("The file is missing these columns: {}.", missing.join(", "));
    }

    let (mut rows, mut problems) = (Vec::new(), Vec::new());
    for record in reader.records() {
        let record = record.map_err(unreadable)?;
        if record.iter().all(str::is_empty) {
            continue;
        }
        let number = record.position().map_or(0, |p| p.line());
        let line = Line {
            number,
            headers: &headers,
            record: &record,
        };
        match parse(&line) {
            Ok(row) => rows.push(row),
            Err(found) => problems.extend(found.iter().map(|p| format!("Line {number}: {p}"))),
        }
    }
    if rows.is_empty() && problems.is_empty() {
        bail!("The file has no one in it.");
    }
    Ok((rows, problems))
}

fn unreadable(error: csv::Error) -> anyhow::Error {
    match error.kind() {
        csv::ErrorKind::Utf8 { .. } => {
            anyhow!("Save the file as \"CSV UTF-8\", so names with ñ are read correctly.")
        }
        _ => anyhow!("Couldn't read the file as CSV: {error}"),
    }
}
