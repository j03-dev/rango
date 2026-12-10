use rusql_alchemy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Model, Clone, Deserialize, Serialize, Debug)]
pub struct User {
    #[field(primary_key = true, auto = true)]
    pub id: Option<Integer>,
    #[field(unique = true)]
    pub name: String,
    #[field(unique = true, size = 100)]
    pub email: String,
    pub password: String,
    #[field(default = "now")]
    pub created_at: Option<DateTime>,
    #[field(default = "now")]
    pub updated_at: Option<DateTime>,
}
