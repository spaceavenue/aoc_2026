use aoc_2026::{ProblemRes, get_input_lines};

fn part1(grid: &[Vec<char>]) -> i32 {
  let mut hashes = Vec::new();
  let rows = grid.len();
  let mut squares = 0;

  for r in 0..rows.saturating_sub(1) {
    hashes.clear();
    for (c, &char) in grid[r].iter().enumerate() {
      if char == '#' {
        hashes.push(c);
      }
    }
    for i in 0..hashes.len() {
      let c1 = hashes[i];
      for &c2 in &hashes[i + 1..] {
        let r2 = r + (c2 - c1);
        if r2 >= rows {
          break;
        }
        if grid[r2][c1] == '#' && grid[r2][c2] == '#' {
          squares += 1;
        }
      }
    }
  }
  squares
}

fn part2(grid: &[Vec<char>]) -> i32 {
  let rows = grid.len();
  let mut squares = 0;
  let mut points = Vec::new();
  for (r, row) in grid.iter().enumerate() {
    for (c, &col) in row.iter().enumerate() {
      if col == '#' {
        points.push((r, c));
      }
    }
  }

  for i in 0..points.len() {
    let (r1, c1) = points[i];
    for &(r2, c2) in &points[i + 1..] {
      if c2 <= c1 {
        continue;
      }
      let dr = r2 - r1;
      let dc = c2 - c1;

      let r3 = r1 + dc;
      let r4 = r2 + dc;
      if r4 < rows && c1 >= dr {
        let c3 = c1 - dr;
        let c4 = c2 - dr;
        if grid[r3][c3] == '#' && grid[r4][c4] == '#' {
          squares += 1;
        }
      }
    }
  }
  squares
}

fn main() -> ProblemRes {
  let grid = get_input_lines("day3")?
    .into_iter()
    .map(|s| s.into_chars().collect::<Vec<char>>())
    .collect::<Vec<Vec<char>>>();

  println!("part 1: {}", part1(&grid));
  println!("part 2: {}", part2(&grid));
  Ok(())
}
