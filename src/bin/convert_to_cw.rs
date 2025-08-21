use std::{collections::HashMap, iter::zip};

use crossword_tools::{cw::types::{Cell, CellContent, CellStyle, Clue, Clues, Coords, Extension, Grid, Hint}, ipuz::{parse_clues_from_grid, read_ipuz::{IpuzCell, IpuzJson}, read_ipuz_file, types::CrosswordDocument}};
use serde_json::to_string_pretty;
use serde_xml_rs::{to_string};
use crossword_tools::cw::types::{Crossword, Metadata};

fn main() {
    let ipuz_text_file: String = std::fs::read_to_string("./test/j.ipuz".to_string()).unwrap();
    
    let ipuz = serde_json::from_str(&ipuz_text_file).unwrap();
    let IpuzJson {
        title: _,
        version: _,
        kind: _,
        copyright: _,
        author: _,
        notes: _,
        dimensions,
        block: _,
        empty: _,
        solution,
        puzzle: ipuz_cells,
        clues,
    } = ipuz;

    let cw_metadata = Metadata {
        author: "Ava Vu".into(),
        date: "0".into(),
        extension: Some(Extension {
            schema: "crossword.blue".into(),
            properties: HashMap::from([
                ("difficulty".into(), "5".into())
            ])
        })
    };

    let solution = solution
        .into_iter()
        .flat_map(|row| row.into_iter())
        .collect::<Vec<String>>();

    let ipuz_cells = ipuz_cells
        .into_iter()
        .flat_map(|row| row.into_iter())
        .collect::<Vec<IpuzCell>>();

    let zipped = zip(solution.clone(), ipuz_cells);

    let cells = zipped
        .map(|(string, cell)| 
            match cell {
                IpuzCell::Cell { cell: _, style } => Cell { 
                    content: CellContent::Text { 
                        solution: vec![string], 
                    },
                    style: match style {
                        Some(style) => Some(CellStyle {
                            gray: None,
                            circled: if style.shapebg == "circle" { Some(()) } else { None },
                        }),
                        None => None,
                    }
                },
                IpuzCell::Block(_) => 
                    Cell {
                        content: CellContent::Block,
                        style: None
                    }
                })
        .collect();

    let grid = Grid {
        width: dimensions.width,
        height: dimensions.height,
        cells: cells
    };

    let mut across_hints: Vec<String> = Vec::new();
    across_hints.extend(clues.across.into_iter().map(|(_, hint)| hint));

    let mut down_hints: Vec<String> = Vec::new();
    down_hints.extend(clues.down.into_iter().map(|(_, hint)| hint));

    let clues: Vec<crossword_tools::ipuz::Clue> = parse_clues_from_grid(
        &solution,
        dimensions.width,
        dimensions.height,
        &mut across_hints,
        &mut down_hints,
        "#",
    ).unwrap();

    let clues = Clues { 
        clues: clues.iter().map(|clue| Clue {
            is_horizontal: clue.is_horizontal,
            id: clue.id.clone(),
            word: clue.word.clone(),
            coords: Coords {
                coord: clue.coords.clone()
            },
            hint: vec![
                Hint {
                    content: clue.hint.clone(),
                    display: None
                }
            ]
        }).collect()
    };

    let cw_document = Crossword {
        version: "0.0.0".into(),
        metadata: cw_metadata,
        grid, clues
    };

    let json = to_string_pretty(&cw_document).unwrap();

    let _ = std::fs::write("./test/j.cw", json);
}
