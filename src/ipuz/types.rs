use serde::{Deserialize, Serialize};


// cargo test export_bindings

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrosswordDocument {
    pub content: CrosswordContent,
    pub metadata: CrosswordMetadata
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrosswordContent {
    pub clues: Vec<Clue>,
    pub width: u8,
    pub height: u8,
    pub grid: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrosswordMetadata {
    pub name: Option<String>,
    pub author: String,
    pub date: String,
    pub id: String,
    pub difficulty: u8,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Puzzle {
    pub width: u8,
    pub height: u8,
    pub grid: Vec<String>,
    pub clues: Vec<Clue>,
    pub title: Option<String>,
    pub author: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Clue {
    pub coords: Vec<u16>,
    pub word: String,
    pub hint: String,
    pub is_horizontal: bool,
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word_boundaries: Option<Vec<u8>>,
}