use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn Error>> {
    let path = env::args().nth(1).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Usage: day3 <chemin-vers-le-fichier-txt>",
        )
    })?;

    let file = File::open(&path)?;
    let reader = BufReader::new(file);
    let grid: Vec<Vec<char>> = reader
        .lines()
        .map(|line| line.unwrap().chars().collect())
        .collect();
    let square_count = part_1_square_finder(&grid);
    println!("Part 1 Number of squares found: {}", square_count);
    let square_count = part_2_square_finder(&grid);
    println!("Part 2 Number of squares found: {}", square_count);
    Ok(())
}

fn part_1_square_finder(grid: &[Vec<char>]) -> i32 {
    let mut rows: Vec<std::collections::HashSet<usize>> = Vec::new();
    let mut cols: Vec<std::collections::HashSet<usize>> = Vec::new();
    for (y, line) in grid.iter().enumerate() {
        if rows.len() <= y {
            rows.push(std::collections::HashSet::new());
        }
        for (x, char) in line.iter().enumerate() {
            if cols.len() <= x {
                cols.push(std::collections::HashSet::new());
            }
            if *char == '#' {
                rows[y].insert(x);
                cols[x].insert(y);
            }
        }
    }
    let mut square_count: i32 = 0;
    //x,y is upper left corner of square
    for (y, row) in rows.iter().enumerate() {
        for x in row {
            for x2 in &rows[y] {
                //x2 is upper right corner of square
                if *x2 > *x {
                    //lets find if there is a lower left corner of square and a lower right corner of square
                    for y2 in &cols[*x] {
                        //y2 is lower left corner of square
                        if *y2 > y {
                            //if there is a lower right corner of square
                            if rows[*y2].contains(x2) {
                                let width = x2 - x;
                                let height = y2 - y;

                                if width == height {
                                    square_count += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    square_count
}

fn part_2_square_finder(grid: &[Vec<char>]) -> i32 {
    let mut points: Vec<(usize, usize)> = Vec::new();
    for (y, line) in grid.iter().enumerate() {
        for (x, char) in line.iter().enumerate() {
            if *char == '#' {
                points.push((x, y));
            }
        }
    }
    let mut squares: std::collections::HashSet<[(usize, usize); 4]> =
        std::collections::HashSet::new();
    //x,y is upper left corner of square
    for i in 0..points.len() {
        let (x, y) = points[i];
        for j in (i + 1)..points.len() {
            let (x2, y2) = points[j];
            let dx = x2 as isize - x as isize;
            let dy = y2 as isize - y as isize;
            let p3 = (x as isize - dy, y as isize + dx);
            let p4 = (x2 as isize - dy, y2 as isize + dx);
            if p3.0 >= 0
                && p3.1 >= 0
                && p4.0 >= 0
                && p4.1 >= 0
                && points.contains(&(p3.0 as usize, p3.1 as usize))
                && points.contains(&(p4.0 as usize, p4.1 as usize))
            {
                let mut square = [
                    (x, y),
                    (x2, y2),
                    (p3.0 as usize, p3.1 as usize),
                    (p4.0 as usize, p4.1 as usize),
                ];
                square.sort_unstable();
                squares.insert(square);
            }
        }
    }
    squares.len() as i32
}

#[cfg(test)]
mod tests {
    use super::part_2_square_finder;

    fn grid(input: &str) -> Vec<Vec<char>> {
        input
            .lines()
            .map(|line| line.trim().chars().collect())
            .collect()
    }

    fn assert_square_count(input: &str, expected: i32) {
        assert_eq!(part_2_square_finder(&grid(input)), expected);
    }

    #[test]
    fn one_square_axis_aligned() {
        assert_square_count("#...#\n.....\n.....\n.....\n#...#", 1);
    }

    #[test]
    fn one_square_rotated() {
        assert_square_count(".#...\n....#\n.....\n#....\n...#.", 1);
    }

    #[test]
    fn one_square_diamond() {
        assert_square_count("..#..\n.....\n#...#\n.....\n..#..", 1);
    }

    #[test]
    fn one_square_large_rotated() {
        assert_square_count(
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....",
            1,
        );
    }

    #[test]
    fn six_squares() {
        assert_square_count(
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#",
            6,
        );
    }

    #[test]
    fn six_rotated_squares() {
        assert_square_count(
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
            6,
        );
    }

    #[test]
    fn five_squares() {
        assert_square_count("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5);
    }

    #[test]
    fn full_grid_196_squares() {
        assert_square_count(
            "#######\n#######\n#######\n#######\n#######\n#######\n#######",
            196,
        );
    }
}
