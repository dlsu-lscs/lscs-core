//! The divisions, committees, areas and positions an officer can have.

use anyhow::Result;
use serde::Serialize;
use sqlx::PgConnection;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, ToSchema, sqlx::FromRow)]
#[schema(as = CatalogEntry)]
pub struct Entry {
    pub code: String,
    pub name: String,
    /// The division of a committee, or the committee of an area.
    pub parent: Option<String>,
}

#[derive(Debug, Clone, Serialize, ToSchema, sqlx::FromRow)]
#[schema(as = CatalogPosition)]
pub struct Position {
    pub code: String,
    pub name: String,
    /// society, division, committee, or any.
    pub belongs_to: String,
    /// How many people usually hold it at once in the same place.
    pub usual_holders: Option<i16>,
}

#[derive(Serialize, ToSchema)]
pub struct Catalog {
    pub divisions: Vec<Entry>,
    pub committees: Vec<Entry>,
    pub areas: Vec<Entry>,
    /// Highest first.
    pub positions: Vec<Position>,
}

impl Catalog {
    pub async fn load(db: &mut PgConnection) -> Result<Self> {
        Ok(Self {
            divisions: sqlx::query_as(
                "select code, name, null as parent from divisions order by name",
            )
            .fetch_all(&mut *db)
            .await?,
            committees: sqlx::query_as(
                "select code, name, division_code as parent from committees order by name",
            )
            .fetch_all(&mut *db)
            .await?,
            areas: sqlx::query_as(
                "select code, name, committee_code as parent from areas order by name",
            )
            .fetch_all(&mut *db)
            .await?,
            positions: sqlx::query_as(
                "select code, name, belongs_to, usual_holders from positions order by rank",
            )
            .fetch_all(&mut *db)
            .await?,
        })
    }

    pub fn position(&self, text: &str) -> Option<&Position> {
        self.positions
            .iter()
            .find(|p| same(&p.code, text) || same(&p.name, text))
    }
}

pub fn find<'a>(entries: &'a [Entry], text: &str) -> Option<&'a Entry> {
    entries
        .iter()
        .find(|e| same(&e.code, text) || same(&e.name, text))
}

fn same(a: &str, b: &str) -> bool {
    simplify(a) == simplify(b)
}

/// Ignores case, spacing and punctuation, so "Publicity & Creatives" matches "Publicity and Creatives".
pub fn simplify(text: &str) -> String {
    text.to_lowercase()
        .replace('&', "and")
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}
