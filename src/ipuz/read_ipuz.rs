use serde::{Deserialize, Deserializer};
use crate::ipuz::{parse_clues_from_grid, types::CrosswordDocument, CrosswordContent, CrosswordMetadata, Puzzle};
use anyhow::Result;

fn deserialize_empty_to_none<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s: String = Deserialize::deserialize(deserializer)?;
    if s.is_empty() {
        Ok(None)
    } else {
        Ok(Some(s))
    }
}

#[derive(serde::Deserialize, Debug)]
pub struct IpuzDimensions {
    pub height: u8,
    pub width: u8,
}

#[derive(serde::Deserialize, Debug)]
pub struct IpuzCellStyle {
    #[allow(unused)]
    pub shapebg: String
}

#[derive(serde::Deserialize, Debug)]
#[serde(untagged)]
pub enum IpuzCell {
    #[allow(unused)]
    Cell { 
        cell: u16,
        style: Option<IpuzCellStyle>,
    },
    #[allow(unused)]
    Block(String),
}

#[derive(serde::Deserialize, Debug)]
pub struct IpuzClues {
    #[serde(rename = "Across")]
    pub across: Vec<(u32, String)>,
    #[serde(rename = "Down")]
    pub down: Vec<(u32, String)>,
}

#[derive(serde::Deserialize, Debug)]
pub struct IpuzJson {
    #[allow(unused)]
    pub version: String,
    #[allow(unused)]
    pub kind: Vec<String>,

    #[serde(deserialize_with = "deserialize_empty_to_none")]
    pub title: Option<String>,

    #[allow(unused)]
    pub copyright: String,

    #[serde(deserialize_with = "deserialize_empty_to_none")]
    pub author: Option<String>,

    #[allow(unused)]
    pub notes: String,
    pub dimensions: IpuzDimensions,
    #[allow(unused)]
    pub block: String,
    #[allow(unused)]
    pub empty: u32,
    pub solution: Vec<Vec<String>>,
    #[allow(unused)]
    pub puzzle: Vec<Vec<IpuzCell>>,
    pub clues: IpuzClues,
}

pub fn read_ipuz_file(path: std::path::PathBuf) -> Result<CrosswordDocument> {
    let ipuz_text_file = std::fs::read_to_string(path)?;
    let IpuzJson {
        title,
        version: _,
        kind: _,
        copyright: _,
        author,
        notes: _,
        dimensions,
        block: _,
        empty: _,
        solution,
        puzzle: _,
        clues: ipuz_clues,
    } = serde_json::from_str(&ipuz_text_file)?;

    let grid = solution
        .into_iter()
        .flat_map(|row| row.into_iter())
        .map(|string| 
            if string == "#" {
                ".".to_string()
            } else {
                string
            })
        .collect();

    let mut across_hints: Vec<String> = Vec::new();
    across_hints.extend(ipuz_clues.across.into_iter().map(|(_, hint)| hint));

    let mut down_hints: Vec<String> = Vec::new();
    down_hints.extend(ipuz_clues.down.into_iter().map(|(_, hint)| hint));

    let clues = parse_clues_from_grid(
        &grid,
        dimensions.width,
        dimensions.height,
        &mut across_hints,
        &mut down_hints,
        ".",
    )?;

    let content = CrosswordContent {
        clues: clues,
        width: dimensions.width,
        height: dimensions.height,
        grid: grid,
    };

    let date = chrono::Local::now();
    let id = date.format("%Y-%m-%d").to_string();
    let date_string = date.to_rfc3339();
    
    let metadata = CrosswordMetadata {
        name: title,
        author: author.unwrap_or("Ava Vu".to_string()),
        date: date_string,
        id,
        difficulty: 3,
    };

    Ok(CrosswordDocument {
        content,
        metadata,
    })
}
