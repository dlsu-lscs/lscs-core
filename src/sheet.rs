//! Reads the CSV files that officers export from a spreadsheet.

use std::io::Read;

use anyhow::{Result, anyhow, bail};

use crate::catalog::simplify;

pub struct Line<'a> {
    /// The row number in the spreadsheet.
    pub number: u64,
    headings: &'a [String],
    record: &'a csv::StringRecord,
}

impl<'a> Line<'a> {
    /// One row that didn't come from a file.
    pub fn single(headings: &'a [String], record: &'a csv::StringRecord) -> Self {
        Self {
            number: 1,
            headings,
            record,
        }
    }
}

impl Line<'_> {
    /// The text under a heading, or nothing if it's empty, "N/A", or the file doesn't have that column.
    pub fn cell(&self, heading: &str) -> &str {
        let column = self.headings.iter().position(|h| *h == simplify(heading));
        match column.and_then(|i| self.record.get(i)) {
            Some(text) if !text.eq_ignore_ascii_case("n/a") => text,
            _ => "",
        }
    }

    /// The full name and email.
    pub fn person(&self, problems: &mut Vec<String>) -> (String, String) {
        let name = match self.cell("Full name") {
            "" => format!("{} {}", self.cell("First name"), self.cell("Surname")),
            name => name.to_owned(),
        };
        let words: Vec<_> = name.split_whitespace().collect();
        if words.is_empty() {
            problems.push("the name is missing.".to_owned());
        }
        let email = self.cell("Email").to_lowercase();
        if !is_dlsu(&email) {
            problems.push("the email has to end in @dlsu.edu.ph.".to_owned());
        }
        (words.join(" "), email)
    }
}

/// Whether a lowercase email is a DLSU one. Nobody can sign in with any other.
pub fn is_dlsu(email: &str) -> bool {
    email
        .strip_suffix("@dlsu.edu.ph")
        .is_some_and(|user| !user.is_empty() && !user.contains([' ', '@', '<', ',']))
}

/// Reads every row and collects every mistake, so the file can be fixed in one go.
/// Rows above the headings are skipped, because the CSO database puts totals there.
pub fn read<T>(
    file: impl Read,
    required: &[&str],
    mut parse: impl FnMut(&Line) -> std::result::Result<T, Vec<String>>,
) -> Result<(Vec<T>, Vec<String>)> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(file);
    let mut records = reader.records();
    let headings = loop {
        let Some(record) = records.next() else {
            bail!("Couldn't find the headings. The file needs a column called Email.");
        };
        let headings: Vec<String> = record.map_err(unreadable)?.iter().map(heading).collect();
        if headings.iter().any(|h| h == "email") {
            break headings;
        }
    };
    let missing: Vec<&str> = required
        .iter()
        .copied()
        .filter(|name| !headings.contains(&simplify(name)))
        .filter(|name| {
            // The CSO database splits the name in two.
            *name != "Full name"
                || !["firstname", "surname"]
                    .iter()
                    .all(|h| headings.iter().any(|x| x == h))
        })
        .collect();
    if !missing.is_empty() {
        bail!("The file is missing these columns: {}.", missing.join(", "));
    }

    let (mut rows, mut problems) = (Vec::new(), Vec::new());
    for record in records {
        let record = record.map_err(unreadable)?;
        if record.iter().all(str::is_empty) {
            continue;
        }
        let number = record.position().map_or(0, |p| p.record() + 1);
        let line = Line {
            number,
            headings: &headings,
            record: &record,
        };
        match parse(&line) {
            Ok(row) => rows.push(row),
            Err(found) => problems.extend(found.iter().map(|p| format!("Row {number}: {p}"))),
        }
    }
    if rows.is_empty() && problems.is_empty() {
        bail!("The file has no one in it.");
    }
    Ok((rows, problems))
}

/// Drops notes in brackets, such as "POSITION (AVP, VP, EVP, PRESIDENT)", and Excel's invisible
/// character at the start of the file.
fn heading(text: &str) -> String {
    match simplify(text.split('(').next().unwrap_or(text)).as_str() {
        "dlsuemail" | "emailaddress" | "dlsuemailaddress" => "email".to_owned(),
        "name" => "fullname".to_owned(),
        "lastname" => "surname".to_owned(),
        other => other.to_owned(),
    }
}

fn unreadable(error: csv::Error) -> anyhow::Error {
    match error.kind() {
        csv::ErrorKind::Utf8 { .. } => {
            anyhow!("Save the file as \"CSV UTF-8\", so names with ñ are read correctly.")
        }
        _ => anyhow!("Couldn't read the file as CSV: {error}"),
    }
}
