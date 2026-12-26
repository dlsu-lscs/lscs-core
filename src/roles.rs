//! Who gains and who loses a role when something changes.

use std::collections::BTreeSet;

use anyhow::Result;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::PgConnection;
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Options {
    /// Only show what would change, without saving it.
    #[serde(default)]
    pub preview: bool,
}

/// What a change does to people's roles today
#[derive(Debug, Serialize, ToSchema)]
pub struct Effect {
    /// The new item's ID. Empty in a preview, or when something was removed.
    pub id: Option<Uuid>,
    pub saved: bool,
    pub gained: Vec<HasRole>,
    pub lost: Vec<HasRole>,
    /// Allowed, but worth checking.
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, ToSchema, sqlx::FromRow)]
pub struct HasRole {
    pub full_name: String,
    pub app: String,
    pub role: String,
    pub person_id: Uuid,
}

/// Everyone's roles before a change, to compare with after it.
pub struct Before(BTreeSet<HasRole>);

impl Before {
    pub async fn load(db: &mut PgConnection, day: NaiveDate) -> Result<Self> {
        Ok(Self(everyone(db, day).await?))
    }

    pub async fn compare(self, db: &mut PgConnection, day: NaiveDate) -> Result<Effect> {
        let after = everyone(db, day).await?;
        Ok(Effect {
            id: None,
            saved: false,
            gained: after.difference(&self.0).cloned().collect(),
            lost: self.0.difference(&after).cloned().collect(),
            warnings: Vec::new(),
        })
    }
}

async fn everyone(db: &mut PgConnection, day: NaiveDate) -> Result<BTreeSet<HasRole>> {
    let found: Vec<HasRole> = sqlx::query_as(
        "select distinct p.full_name, a.name as app, r.role_code as role, r.person_id
         from roles_on($1) r join people p on p.id = r.person_id join apps a on a.id = r.app_id",
    )
    .bind(day)
    .fetch_all(db)
    .await?;
    Ok(found.into_iter().collect())
}
