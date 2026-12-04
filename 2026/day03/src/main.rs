#[derive(Debug)]
struct Point {
    x: usize,
    y: usize,
}

struct Map {
    points: Vec<Point>,
    grid: Vec<bool>,
    width: usize,
    height: usize,
}

impl Map {
    fn from_input(input: &str) -> Self {
        let char_grid: Vec<Vec<_>> = input.lines().map(|l| l.chars().collect()).collect();
        let width = char_grid.first().expect("map is empty").len();
        let height = char_grid.len();
        let mut points: Vec<Point> = Vec::new();
        let mut grid: Vec<bool> = vec![false; width * height];

        for (y, row) in char_grid.iter().enumerate() {
            for (x, &cell) in row.iter().enumerate() {
                if cell == '#' {
                    points.push(Point { x, y });
                    grid[width * y + x] = true;
                }
            }
        }

        Self {
            points,
            grid,
            width,
            height,
        }
    }

    fn has_point(&self, x: usize, y: usize) -> bool {
        if x >= self.width || y >= self.height {
            false
        } else {
            self.grid[x + self.width * y]
        }
    }
}

fn part1(map: &Map) -> usize {
    let mut points: &[Point] = &map.points;
    let mut pairs: Vec<(&Point, &Point)> = Vec::new();

    while let Some((p1, rest)) = points.split_first() {
        for p2 in rest {
            if p1.x <= p2.x && p1.y <= p2.y && p2.x - p1.x == p2.y - p1.y {
                pairs.push((p1, p2));
            }
        }
        points = rest;
    }

    pairs
        .iter()
        .map(|(p1, p2)| map.has_point(p1.x, p2.y) && map.has_point(p2.x, p1.y))
        .filter(|&b| b)
        .count()
}

fn part2(map: &Map) -> usize {
    let mut points: &[Point] = &map.points;
    let mut pairs: Vec<(&Point, &Point)> = Vec::new();

    while let Some((p1, rest)) = points.split_first() {
        for p2 in rest {
            if p1.x < p2.x && p1.y <= p2.y {
                pairs.push((p1, p2));
            }
        }
        points = rest;
    }

    pairs
        .iter()
        .map(|(p1, p2)| {
            let v = (
                (p2.y as i64 - p1.y as i64),
                -(p2.x as i64 - p1.x as i64),
            );
            let p3 = (p1.x as i64 + v.0, p1.y as i64 + v.1);
            let p4 = (p2.x as i64 + v.0, p2.y as i64 + v.1);

            p3.0 >= 0
                && p3.1 >= 0
                && p4.0 >= 0
                && p4.1 >= 0
                && map.has_point(p3.0 as usize, p3.1 as usize)
                && map.has_point(p4.0 as usize, p4.1 as usize)
        })
        .filter(|&b| b)
        .count()
}

fn main() {
    let input = aoc::input(2026, 3);
    let input = input.as_str();

    let map = Map::from_input(input);

    println!("Part 1: {}", part1(&map));
    println!("Part 2: {}", part2(&map));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cleanup(s: &str) -> String {
        s.lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect::<Vec<_>>()
            .join("\n")
    }

    macro_rules! grid_tests {
        ($part:ident { $($name:ident: $expected:expr => $input:expr,)* }) => {$(
            #[test]
            fn $name() {
                let map = Map::from_input(&cleanup($input));
                assert_eq!($part(&map), $expected);
            }
        )*};
    }

    mod part1 {
        use super::*;

        grid_tests!(part1 {
            one_square_corners: 1 => "
                #...#
                .....
                .....
                .....
                #...#
            ",
            one_square_offset: 1 => "
                .#..#
                .....
                .....
                .#..#
                .....
            ",
            one_square_small: 1 => "
                .....
                .....
                .##..
                .##..
                .....
            ",
            one_square_dense: 1 => "
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            ",
            two_squares_nested: 2 => "
                #..#
                .##.
                .##.
                #..#
            ",
            two_squares_shared_corner: 2 => "
                #...#
                .....
                ..#.#
                .....
                #.#.#
            ",
            two_squares_disjoint: 2 => "
                #...#..
                .......
                ..#...#
                .......
                #...#..
                .......
                ..#...#
            ",
            two_squares_small: 2 => "
                .##..
                .##.#
                .....
                #.##.
                ..##.
            ",
            five_squares: 5 => "
                #.#.#
                .....
                #.#.#
                .....
                #.#.#
            ",
            full_grid: 30 => "
                #####
                #####
                #####
                #####
                #####
            ",
        });
    }

    mod part2 {
        use super::*;

        grid_tests!(part2 {
            one_square_corners: 1 => "
                #...#
                .....
                .....
                .....
                #...#
            ",
            one_square_tilted: 1 => "
                .#...
                ....#
                .....
                #....
                ...#.
            ",
            one_square_diamond: 1 => "
                ..#..
                .....
                #...#
                .....
                ..#..
            ",
            one_square_tilted_large: 1 => "
                ....#..
                .......
                #......
                .......
                ......#
                .......
                ..#....
            ",
            six_squares_axis_aligned: 6 => "
                #..#..#
                .......
                .......
                #..#..#
                .......
                .......
                #..#..#
            ",
            six_squares_tilted: 6 => "
                ..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#..
            ",
            five_squares: 5 => "
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            ",
            full_grid: 196 => "
                #######
                #######
                #######
                #######
                #######
                #######
                #######
            ",
        });
    }
}
