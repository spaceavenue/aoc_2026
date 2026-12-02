use aoc_2026::{ProblemRes, get_input};

fn char_to_dist(c: char) -> i32 {
  match c {
    'r' => 0,
    'o' => 1,
    'y' => 2,
    'g' => 3,
    'b' => 4,
    'v' => 5,
    _ => -1,
  }
}

fn step(pos: i32, target: i32) -> i32 {
  (target - pos % 6 - 1).rem_euclid(6) + 1
}

fn their_greed_sickens_me(items: &mut [i32]) {
  let mut counts = [0usize; 6];
  items.iter().for_each(|&t| counts[t as usize] += 1);

  let mut pos = 0i32;
  let mut write_idx = 0usize;

  while let Some(g) = (0..6)
    .filter(|&g| counts[g] > 0)
    .max_by_key(|&g| step(pos, g as i32))
  {
    let count = counts[g];
    items[write_idx..write_idx + count].fill(g as i32);
    write_idx += count;
    pos = g as i32;
    counts[g] = 0;
  }
}

fn main() -> ProblemRes {
  let mut input = get_input("day2")?
    .chars()
    .map(char_to_dist)
    .filter(|&d| d >= 0)
    .collect::<Vec<i32>>();

  let dist = |input: &[i32]| input.iter().fold(0, |acc, &d| acc + step(acc, d));

  println!("part 1: {}", dist(&input));

  their_greed_sickens_me(&mut input);
  println!("part 2: {}", dist(&input));

  Ok(())
}
