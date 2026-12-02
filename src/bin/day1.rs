use std::collections::HashMap;
use std::error::Error;

use aoc_2026::get_input_lines;

fn main() -> Result<(), Box<dyn Error>> {
  let mut counts = HashMap::new();
  for line in get_input_lines("day1")? {
    let num = line.parse::<u64>().unwrap_or_default();
    *counts.entry(num).or_insert(0) += 1;
  }
  let mut pairs = counts.into_iter().collect::<Vec<(u64, usize)>>();
  pairs.sort_by_key(|&(_, count)| count);

  let least_mult = pairs.iter().take(3).fold(1, |acc, item| acc * item.0);
  let most_mult = pairs.iter().rev().take(3).fold(1, |acc, item| acc * item.0);

  println!("most: {most_mult}");
  println!("least: {least_mult}");

  Ok(())
}
