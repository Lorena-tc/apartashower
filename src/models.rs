use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Gift {
    pub id: String,
    pub name: String,
    pub color: String, 
    pub taken: bool, 
}