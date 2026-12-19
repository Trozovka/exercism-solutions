const NUMBERS: [&str; 11] = [
    "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
];

fn bottles(n: u32) -> String {
    let word = if n == 1 { "bottle" } else { "bottles" };
    format!("{} green {}", NUMBERS[n as usize], word)
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

fn verse(n: u32) -> String {
    let line = capitalize(&bottles(n)) + " hanging on the wall,\n";
    format!(
        "{line}{line}And if one green bottle should accidentally fall,\nThere'll be {} hanging on the wall.\n",
        bottles(n - 1)
    )
}

pub fn recite(start_bottles: u32, take_down: u32) -> String {
    let mut verses = Vec::new();
    for n in (start_bottles - take_down + 1..=start_bottles).rev() {
        verses.push(verse(n));
    }
    verses.join("\n")
}
