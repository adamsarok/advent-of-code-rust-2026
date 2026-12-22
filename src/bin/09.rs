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
        if self == Self::Empty {
            Connection::Unknown
        } else if self.ends().contains(&side) {
            Connection::Required
        } else {
            Connection::Blocked
        }
    }

    fn ends(self) -> &'static [Direction] {
        use Direction::*;
        match self {
            Self::Empty | Self::Wall => &[],
            Self::Vertical => &[Up, Down],
            Self::Horizontal => &[Left, Right],
            Self::DownRight => &[Down, Right],
            Self::DownLeft => &[Down, Left],
            Self::UpRight => &[Up, Right],
            Self::UpLeft => &[Up, Left],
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

fn pipes(grid: &Grid, x: usize, y: usize) -> Vec<Cell> {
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
    Cell::PIPES
        .into_iter()
        .filter(|pipe| {
            constraints.iter().all(|&(side, required)| match required {
                Connection::Unknown => true,
                Connection::Required => pipe.connection(side) == Connection::Required,
                Connection::Blocked => pipe.connection(side) == Connection::Blocked,
            })
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid: Grid = input
        .lines()
        .map(|line| line.chars().map(Cell::from).collect())
        .collect();
    fill_forced_pipes(&mut grid);
    Some(score(grid))
}

fn fill_forced_pipes(grid: &mut Vec<Vec<Cell>>) {
    loop {
        let mut changed = false;
        //check in a cross pattern if there are any neighbours which restrict possible tiles
        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if grid[y][x] == Cell::Empty {
                    let fits = pipes(&*grid, x, y);
                    if fits.len() == 1 {
                        grid[y][x] = fits[0];
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid: Grid = input
        .lines()
        .map(|line| line.chars().map(Cell::from).collect())
        .collect();
    grid = solve(grid)?;
    Some(score(grid))
}

fn step(x: usize, y: usize, exit: Direction) -> ((usize, usize), Direction) {
    use Direction::*;
    match exit {
        Up => ((x, y - 1), Down),
        Right => ((x + 1, y), Left),
        Down => ((x, y + 1), Up),
        Left => ((x - 1, y), Right),
    }
}

fn closes_short_loop(grid: &Grid, start: (usize, usize), total: usize) -> bool {
    let (mut x, mut y) = start;
    let mut from = None;
    let mut count = 0;
    while let Some(&exit) = grid[y][x].ends().iter().find(|&&d| Some(d) != from) {
        let (next, incoming) = step(x, y, exit);
        count += 1;
        if next == start {
            return count < total;
        }
        (x, y) = next;
        from = Some(incoming);
    }
    false
}

// A failed placement invalidates this entire trial grid.
fn place(grid: &mut Grid, x: usize, y: usize, pipe: Cell, total: usize) -> bool {
    let mut pending = vec![(x, y, pipe)];
    while let Some((x, y, pipe)) = pending.pop() {
        if grid[y][x] != Cell::Empty {
            if grid[y][x] != pipe {
                return false; //conflicting requirement
            }
            continue; //duplicate requirement, already placed
        }
        grid[y][x] = pipe;
        if closes_short_loop(grid, (x, y), total) {
            return false;
        }
        for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
            let nx = x.wrapping_add_signed(dx);
            let ny = y.wrapping_add_signed(dy);
            if grid.get(ny).and_then(|row| row.get(nx)) != Some(&Cell::Empty) {
                continue;
            }
            match pipes(grid, nx, ny).as_slice() {
                [] => return false,                //0 candidates - contradiction
                [p] => pending.push((nx, ny, *p)), //1 candidate - mandatory placement
                _ => {} //1+ candidates - would need to guess, can only happen in outer loop
            }
        }
    }
    true
}

// Try each candidate with its forced consequences. Only commit a candidate if there is one valid candidate.
fn probe(grid: &mut Grid, total: usize) -> Option<()> {
    let mut trial = grid.clone();
    loop {
        let mut changed = false;
        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if grid[y][x] != Cell::Empty {
                    continue;
                }
                let mut valid = pipes(grid, x, y).into_iter().filter(|&p| {
                    trial.clone_from(grid);
                    place(&mut trial, x, y, p, total)
                });
                let first = valid.next()?;
                // Only commit a candidate if there is one valid candidate. Otherwise a better move exists.
                if valid.next().is_none() {
                    place(grid, x, y, first, total).then_some(())?;
                    changed = true;
                }
            }
        }
        if !changed {
            return Some(());
        }
    }
}

fn solve(mut grid: Grid) -> Option<Grid> {
    let full_loop_size = grid
        .iter()
        .flatten()
        .filter(|&&cell| cell != Cell::Wall)
        .count();
    fill_forced_pipes(&mut grid);
    probe(&mut grid, full_loop_size)?;
    Some(grid)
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
        assert_eq!(result, Some(2663193));
    }
}
