advent_of_code::solution!(9);

type Grid = Vec<Vec<Cell>>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Connection {
    Required,
    Blocked,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cell {
    Empty,
    Wall,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '.' => Self::Empty,
            '#' => Self::Wall,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::DownRight,
            '7' => Self::DownLeft,
            'L' => Self::UpRight,
            'J' => Self::UpLeft,
            _ => panic!("Unknown cell {c:?}"),
        }
    }
}

impl Cell {
    const PIPES: [Self; 6] = [
        Self::Vertical,
        Self::Horizontal,
        Self::DownRight,
        Self::DownLeft,
        Self::UpRight,
        Self::UpLeft,
    ];

    fn connection(self, side: Direction) -> Connection {
        use Direction::*;
        let ends = match self {
            Self::Empty => return Connection::Unknown,
            Self::Wall => return Connection::Blocked,
            Self::Vertical => [Up, Down],
            Self::Horizontal => [Left, Right],
            Self::DownRight => [Down, Right],
            Self::DownLeft => [Down, Left],
            Self::UpRight => [Up, Right],
            Self::UpLeft => [Up, Left],
        };
        if ends.contains(&side) {
            Connection::Required
        } else {
            Connection::Blocked
        }
    }

    fn score(self) -> u64 {
        match self {
            Self::Empty | Self::Wall => 0,
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::DownRight => 5,
            Self::DownLeft => 7,
            Self::UpRight => 11,
            Self::UpLeft => 13,
        }
    }
}

fn forced_pipe(grid: &Grid, x: usize, y: usize) -> Option<Cell> {
    use Direction::*;

    // wrapping_add_signed allows adding negative offsets without panicking on underflow
    let at = |dx, dy| {
        grid.get(y.wrapping_add_signed(dy))
            .and_then(|row| row.get(x.wrapping_add_signed(dx)))
            .copied()
            .unwrap_or(Cell::Wall) // returns a grid cell or a wall if outside the grid
    };
    let constraints = [
        (Up, at(0, -1).connection(Down)),
        (Right, at(1, 0).connection(Left)),
        (Down, at(0, 1).connection(Up)),
        (Left, at(-1, 0).connection(Right)),
    ];
    let mut fits = Cell::PIPES.into_iter().filter(|pipe| {
        constraints.iter().all(|&(side, required)| match required {
            Connection::Unknown => true,
            Connection::Required => pipe.connection(side) == Connection::Required,
            Connection::Blocked => pipe.connection(side) == Connection::Blocked,
        })
    });
    let first = fits.next()?;
    fits.next().is_none().then_some(first)
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid: Grid = input
        .lines()
        .map(|line| line.chars().map(Cell::from).collect())
        .collect();
    loop {
        let mut changed = false;
        //check in a cross pattern if there are any neighbours which restrict possible tiles
        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if grid[y][x] == Cell::Empty
                    && let Some(pipe) = forced_pipe(&grid, x, y)
                {
                    grid[y][x] = pipe;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    Some(score(grid))
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

fn score(grid: Grid) -> u64 {
    let mut score = 0u64;
    for (y, row) in grid.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            score += cell.score() * (1 + y + x * 1000) as u64;
        }
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
