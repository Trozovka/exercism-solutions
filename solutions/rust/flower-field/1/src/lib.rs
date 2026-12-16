pub fn annotate(garden: &[&str]) -> Vec<String> {
    let grid: Vec<&[u8]> = garden.iter().map(|row| row.as_bytes()).collect();
    let mut result = Vec::new();

    for r in 0..grid.len() {
        let mut line = String::new();
        for c in 0..grid[r].len() {
            if grid[r][c] == b'*' {
                line.push('*');
                continue;
            }

            let mut count = 0;
            for nr in r.saturating_sub(1)..=(r + 1).min(grid.len() - 1) {
                for nc in c.saturating_sub(1)..=(c + 1).min(grid[r].len() - 1) {
                    if grid[nr][nc] == b'*' {
                        count += 1;
                    }
                }
            }

            if count == 0 {
                line.push(' ');
            } else {
                line.push_str(&count.to_string());
            }
        }
        result.push(line);
    }

    result
}
