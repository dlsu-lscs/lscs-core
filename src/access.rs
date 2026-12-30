//! What a signed-in person may do in LSCS Core, from the positions they hold today.
//!
//! Every rule about who can do something goes here. The web app gets the answers from `/auth/me`,
//! so it doesn't repeat them.

use axum::http::StatusCode;
use serde::Serialize;
use utoipa::ToSchema;

use crate::app::Problem;
use crate::auth::Actor;

/// What the web app shows someone. The API still checks on every request.
#[derive(Debug, Serialize, ToSchema)]
pub struct Permissions {
    /// Import lists, and change officers, connected tools and roles.
    manage_directory: bool,
    /// See the officer and member lists.
    see_people: bool,
    /// Set Deputy VPs for at least one committee.
    set_deputies: bool,
}

impl Actor {
    pub fn permissions(&self) -> Permissions {
        Permissions {
            manage_directory: self.is_directory_admin(),
            see_people: self.can_see_people(),
            set_deputies: self.leads(),
        }
    }

    /// The President, EVPs, and the Technology VPs and their deputies.
    pub fn is_directory_admin(&self) -> bool {
        self.positions
            .iter()
            .any(|held| match held.position.as_str() {
                "PRES" | "EVP" => true,
                "VP" | "DVP" => held.division.as_deref() == Some("TECH"),
                _ => false,
            })
    }

    /// Refuses anyone else, such as "Only ... can import lists."
    pub fn require_admin(&self, what: &str) -> Result<(), Problem> {
        if self.is_directory_admin() {
            return Ok(());
        }
        Err(Problem::new(
            StatusCode::FORBIDDEN,
            format!(
                "Only the President, EVPs, and the Technology VPs and their deputies can {what}."
            ),
        ))
    }

    /// The President, EVPs and VPs, and the directory admins.
    pub fn can_see_people(&self) -> bool {
        self.leads() || self.is_directory_admin()
    }

    /// The President sets deputies anywhere, an EVP in their division, and a VP in their committee.
    pub fn can_set_deputies(&self, committee: &str, division: &str) -> bool {
        self.positions
            .iter()
            .any(|held| match held.position.as_str() {
                "PRES" => true,
                "EVP" => held.division.as_deref() == Some(division),
                "VP" => held.committee.as_deref() == Some(committee),
                _ => false,
            })
    }

    /// The President, EVPs and VPs. Each of them has at least one committee to set deputies for.
    fn leads(&self) -> bool {
        self.positions
            .iter()
            .any(|held| ["PRES", "EVP", "VP"].contains(&held.position.as_str()))
    }
}
