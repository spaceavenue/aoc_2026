pub type ProblemRes = Result<(), Box<dyn std::error::Error>>;

pub fn get_input(file: &str) -> Result<String, std::io::Error> {
  let file = format!("/home/sanya/pjr/aoc_2026/inputs/{file}");
  std::fs::read_to_string(file)
}

pub fn get_input_lines(file: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
  let input = get_input(file)?
    .lines()
    .map(String::from)
    .collect::<Vec<String>>();

  Ok(input)
}
