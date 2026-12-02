pub mod edit;
pub mod index;
use serde::Deserialize;
#[derive(Clone, Deserialize)]
pub struct Invitation {
    pub id: i64,
    pub email: String,
    pub role: String,
    pub team_name: String,
}
