use std::collections::BTreeMap;

fn str_to_u64(s: &str) -> u64 {
    let bytes = s.as_bytes();
    if bytes.len() >= 8 {
        panic!("id is to long: '{}'", s);
    }

    let mut arr = [0u8; 8];
    arr[..bytes.len()].copy_from_slice(bytes);
    u64::from_le_bytes(arr)
}

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i64,
    y: i64,
}

impl Point {
    fn parse(input: &str) -> Self {
        let (x, y) = input.split_once(",").unwrap();

        Self {
            x: x.parse().unwrap(),
            y: y.parse().unwrap(),
        }
    }

    fn add(&self, other: &Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn between(&self, other: &Self) -> Self {
        Self {
            x: (self.x + other.x) / 2,
            y: (self.y + other.y) / 2,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Statement {
    At { id: u64, point: Point },
    Relative { id: u64, from: u64, offset: Point },
    Between { id: u64, a: u64, b: u64 },
}

impl Statement {
    fn parse(line: &str) -> Self {
        let mut parts = line.split(" ");

        let id = str_to_u64(parts.next().unwrap());
        assert_eq!(parts.next().unwrap(), "is");

        match parts.next().unwrap() {
            "at" => Self::At {
                id,
                point: Point::parse(parts.next().unwrap()),
            },
            "between" => {
                let a = str_to_u64(parts.next().unwrap());
                assert_eq!(parts.next().unwrap(), "and");
                let b = str_to_u64(parts.next().unwrap());

                Self::Between { id, a, b }
            }
            offset_str => {
                let offset = Point::parse(offset_str);

                if parts.next().is_some() {
                    Self::Relative {
                        id,
                        from: str_to_u64(parts.next().unwrap()),
                        offset,
                    }
                } else {
                    Self::At { id, point: offset }
                }
            }
        }
    }

    fn id(&self) -> u64 {
        match self {
            Self::At { id, .. } => *id,
            Self::Relative { id, .. } => *id,
            Self::Between { id, .. } => *id,
        }
    }

    fn is_at(&self) -> bool {
        matches!(self, Self::At { .. })
    }
}

type StatementMap = BTreeMap<u64, Vec<Statement>>;

fn build_statements(input: &str) -> StatementMap {
    let mut statements: StatementMap = BTreeMap::new();

    for st in input.lines().map(Statement::parse) {
        statements.entry(st.id()).or_default().push(st);
    }

    statements
}

fn set_is_at(statements: &mut StatementMap, id: u64, point: Point) {
    let stmts = statements.entry(id).or_default();
    stmts.clear();
    stmts.push(Statement::At { id, point });
}

fn get_is_at(stmts: &[Statement]) -> Option<Point> {
    if let Some(Statement::At { point, .. }) = stmts.iter().find(|s| s.is_at()).cloned() {
        return Some(point);
    }

    None
}

fn execute_statement_is_relative(statements: &mut StatementMap, id: u64, from: u64, offset: Point) {
    if let Some(stmts) = statements.get(&from)
        && let Some(point) = get_is_at(stmts)
    {
        set_is_at(statements, id, point.add(&offset));
    }
}

fn execute_statement_is_between(statements: &mut StatementMap, id: u64, a: u64, b: u64) {
    if let (Some(stmts_a), Some(stmts_b)) = (statements.get(&a), statements.get(&b))
        && let (Some(point_a), Some(point_b)) = (get_is_at(stmts_a), get_is_at(stmts_b))
    {
        let point = point_a.between(&point_b);
        set_is_at(statements, id, point);
    }
}

fn execute_statements(statements: &mut StatementMap, target_id: u64) {
    let ids: Vec<u64> = statements.keys().copied().collect();
    loop {
        if let Some(point) = get_is_at(&statements[&target_id]) {
            set_is_at(statements, target_id, point);

            break;
        }

        for id in &ids {
            for stmt in statements[id].clone() {
                match stmt {
                    Statement::At { id, point } => set_is_at(statements, id, point),
                    Statement::Relative { id, from, offset } => {
                        execute_statement_is_relative(statements, id, from, offset)
                    }
                    Statement::Between { id, a, b } => {
                        execute_statement_is_between(statements, id, a, b)
                    }
                }
            }
        }
    }
}

pub fn part1(input: &str) -> String {
    let target_id = str_to_u64("SHOVEL");
    let mut statements = build_statements(input);
    execute_statements(&mut statements, target_id);

    if let Some(point) = get_is_at(&statements[&target_id]) {
        format!("{},{}", point.x, point.y)
    } else {
        unreachable!()
    }
}

pub fn part2(_input: &str) -> String {
    "0,0".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
X is at 1,1";

    #[test]
    fn test_part1_example() {
        let part1_result = part1(INPUT);

        assert_eq!(part1_result, "10185,13797");
    }

    #[test]
    fn test_part2_example() {
        let part2_result = part2(INPUT);

        assert_eq!(part2_result, "0,0");
    }
}
