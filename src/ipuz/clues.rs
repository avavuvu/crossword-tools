use std::{collections::HashMap, error::Error};

use crate::ipuz::Clue;
use anyhow::{bail, Result};

fn check_adjacent(
    index: u16,
    offset: i16,
    boundary_condition: bool,
    completed_grid: &Vec<String>,
    solid_char: &str,
) -> bool {
    if boundary_condition {
        return true;
    }

    let adjacent_index = (index as i16) + offset;
    if adjacent_index < 0 || adjacent_index >= completed_grid.len() as i16 {
        return true;
    }

    completed_grid[adjacent_index as usize] == solid_char
}

pub fn parse_clues_from_grid(
    completed_grid: &Vec<String>,
    width: u8,
    height: u8,
    across_hints: &mut Vec<String>,
    down_hints: &mut Vec<String>,
    solid_char: &str,
) -> Result<Vec<Clue>> {
    struct StartingOrientaions {
        starts_horizontally: bool,
        starts_vertically: bool,
        order_index: u16,
    }
    let mut indexes_that_start_words: HashMap<u16, StartingOrientaions> = HashMap::new();

    let width = width as u16;
    let height = height as u16;

    let mut order_index = 1;
    for (index, _) in completed_grid.iter().enumerate() {
        if completed_grid[index] == solid_char {
            continue;
        }

        let index = index as u16;

        let is_left_solid_or_wall =
            check_adjacent(index, -1, index % width == 0, &completed_grid, solid_char);
        let is_right_solid_or_wall = check_adjacent(
            index,
            1,
            index % width == width - 1,
            &completed_grid,
            solid_char,
        );
        let is_top_solid_or_wall = check_adjacent(
            index,
            -(width as i16),
            index < width,
            &completed_grid,
            solid_char,
        );
        let is_bottom_solid_or_wall = check_adjacent(
            index,
            width as i16,
            index >= width * height - height,
            &completed_grid,
            solid_char,
        );

        let starts_horizontally = is_left_solid_or_wall && !is_right_solid_or_wall;
        let starts_vertically = is_top_solid_or_wall && !is_bottom_solid_or_wall;

        if starts_horizontally || starts_vertically {
            indexes_that_start_words.insert(
                index,
                StartingOrientaions {
                    starts_horizontally,
                    starts_vertically,
                    order_index,
                },
            );

            order_index += 1;
        }
    }

    let mut across_clues: Vec<Clue> = Vec::new();
    let mut down_clues: Vec<Clue> = Vec::new();

    for (index, orientations) in indexes_that_start_words {
        if orientations.starts_horizontally {
            let x = index % width;
            let range_to_check = width - x;

            across_clues.push(find_clue(
                range_to_check,
                |n| index + n,
                completed_grid,
                true,
                orientations.order_index,
                solid_char,
            ))
        }

        if orientations.starts_vertically {
            let y = index / width;
            let range_to_check = height - y;

            down_clues.push(find_clue(
                range_to_check,
                |n| index + (n * width),
                &completed_grid,
                false,
                orientations.order_index,
                solid_char,
            ));
        }
    }

    across_clues.extend(down_clues);
    let mut merged_clues = across_clues;

    match_clue_with_hint(&mut merged_clues, across_hints, down_hints)?;

    Ok(merged_clues)
}

fn match_clue_with_hint(
    clues: &mut Vec<Clue>,
    across_hints: &mut Vec<String>,
    down_hints: &mut Vec<String>,
) -> Result<()> {
    if clues.iter().any(|clue| clue.coords.is_empty()) {
        bail!("Clue with no indexes found");
    }

    clues.sort_by(|clue_a, clue_b| {
        let first_index_a = clue_a.coords.first().unwrap();
        let first_index_b = clue_b.coords.first().unwrap();

        first_index_a.cmp(first_index_b)
    });

    let mut across_index = 0;
    let mut down_index = 0;
    for clue in clues {
        match clue.is_horizontal {
            true => {
                let hint = &across_hints[across_index];
                clue.hint = hint.to_string();
                across_index += 1;
            }
            false => {
                let hint = &down_hints[down_index];
                clue.hint = hint.to_string();
                down_index += 1;
            }
        }
    }

    Ok(())
}

fn find_clue<F>(
    range_to_check: u16,
    incrementor: F,
    completed_grid: &Vec<String>,
    is_horizontal: bool,
    order: u16,
    solid_char: &str,
) -> Clue
where
    F: Fn(u16) -> u16,
{
    let mut clue_indexes: Vec<u16> = Vec::new();
    for n in 0..range_to_check {
        let clue_index = incrementor(n);
        if completed_grid[(clue_index) as usize] == solid_char {
            break;
        }

        clue_indexes.push(clue_index);
    }

    construct_clue(clue_indexes, is_horizontal, order, &completed_grid)
}

fn construct_clue(
    indexes: Vec<u16>,
    is_horizontal: bool,
    order: u16,
    completed_grid: &Vec<String>,
) -> Clue {
    let word = indexes
        .iter()
        .map(|i: &u16| completed_grid[i.clone() as usize].clone())
        .collect::<String>();

    let orientation_code = if is_horizontal { "A" } else { "D" };

    let id = format!("{}{}", order, orientation_code);

    Clue {
        coords: indexes,
        word,
        is_horizontal,
        id,
        word_boundaries: None,
        hint: "".to_string(),
    }
}
