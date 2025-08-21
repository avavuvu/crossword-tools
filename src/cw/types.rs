use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct Metadata {
    #[serde(rename = "author")]
    pub author: String,
    #[serde(rename = "date")]
    pub date: String,

    #[serde(flatten)]
    pub extension: Option<Extension>
}

#[derive(Serialize, Deserialize)]
#[serde(rename = "extension")]
pub struct Extension {
    #[serde(flatten)]
    pub properties: HashMap<String, serde_json::Value>,
    pub schema: String,
}


#[derive(Deserialize, Serialize)]
pub struct MetadataExtension {
    #[serde(rename = "@schema")]
    pub schema: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename = "crossword")]
pub struct Crossword {
    #[serde(rename = "@version")]
    pub version: String,

    #[serde(rename = "metadata")]
    pub metadata: Metadata,

    #[serde(rename = "grid")]
    pub grid: Grid,

    #[serde(rename = "clues")]
    pub clues: Clues
}

#[derive(Deserialize, Serialize)]
pub struct Clues {
    #[serde(rename = "clue")]
    pub clues: Vec<Clue>,
}

#[derive(Deserialize, Serialize)]
pub struct CellStyle {
    #[serde(rename = "gray")]
    pub gray: Option<()>,
    #[serde(rename = "circled")]
    pub circled: Option<()>,
}


#[derive(Deserialize, Serialize)]
#[serde(rename = "cell")]
pub struct  Cell {
    #[serde(rename = "#content")]
    pub content: CellContent,
    #[serde(rename = "style")]
    pub style: Option<CellStyle>,
}

#[derive(Deserialize, Serialize)]
pub enum CellContent {
    #[serde(rename = "block")]
    Block,
    #[serde(rename = "text")]
    Text {
        #[serde(rename = "#content")]
        solution: Vec<String>,
    }
}


#[derive(Deserialize, Serialize)]
pub struct Grid {
    #[serde(rename = "@width")]
    pub width: u8,
    #[serde(rename = "@height")]
    pub height: u8,
    #[serde(rename = "#content")]
    pub cells: Vec<Cell>
}

#[derive(Deserialize, Serialize)]
pub struct Clue {
    #[serde(rename = "@isHorizontal")]
    pub is_horizontal: bool,

    #[serde(rename = "@id")]
    pub id: String,

    #[serde(rename = "word")]
    pub word: String,

    #[serde(rename = "hint")]
    pub hint: Vec<Hint>,

    #[serde(rename = "coords")]
    pub coords: Coords,
}

#[derive(Deserialize, Serialize)]
pub enum HintDisplay {
    #[serde(rename = "markdown")]
    Markdown,
    #[serde(rename = "plaintext")]
    PlainText
}

impl Default for HintDisplay {
    fn default() -> Self {
        HintDisplay::PlainText
    }
}

#[derive(Deserialize, Serialize)]
pub struct Hint {
    #[serde(rename = "@display")]
    #[serde(default)]
    pub display: Option<HintDisplay>,

    #[serde(rename = "#text")]
    pub content: String
}

#[derive(Deserialize, Serialize)]
pub struct Coords {
    #[serde(rename = "c")]
    pub coord: Vec<u16>
}
