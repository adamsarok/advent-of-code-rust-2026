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

//1. get forced pipes
//2. find cell with least possible combinations
//3. place pipe - if illegal setup backtrack
pub fn part_two(input: &str) -> Option<u64> {
    let mut grid: Grid = input
        .lines()
        .map(|line| line.chars().map(Cell::from).collect())
        .collect();
    grid = solve(grid)?;
    Some(score(grid))
}

fn solve(grid: Grid) -> Option<Grid> {
    let mut stack = vec![grid];
    'search: while let Some(mut grid) = stack.pop() {
        //fill all mandatory pipes (again)
        fill_forced_pipes(&mut grid);
        //find cell with least possible combinations
        let mut min_combinations: Vec<Cell> = vec![];
        let mut candidate_x = 0usize;
        let mut candidate_y = 0usize;
        for y in 0..grid.len() {
            for x in 0..grid[y].len() {
                if grid[y][x] == Cell::Empty {
                    let comb = pipes(&grid, x, y);
                    if comb.len() == 0 {
                        //if combinations = 0 -> illegal configuration, backtrack
                        continue 'search;
                    }
                    if comb.len() < min_combinations.len() || min_combinations.len() == 0 {
                        min_combinations = comb;
                        candidate_x = x;
                        candidate_y = y
                    }
                }
            }
        }
        if min_combinations.is_empty() && continuous(&grid) {
            return Some(grid);
        }
        for c in min_combinations {
            let mut copy = grid.clone();
            copy[candidate_y][candidate_x] = c;
            stack.push(copy);
        }
    }
    None
}

fn continuous(grid: &Grid) -> bool {
    let count = grid
        .iter()
        .flatten()
        .filter(|&&cell| cell != Cell::Wall)
        .count();
    let mut x = 0usize;
    let mut y = 0usize;
    let mut i = 0usize;
    let mut dir_from = Direction::Up;
    loop {
        if i >= count {
            return true;
        }
        i += 1;
        let next: Vec<&Direction> = grid[y][x]
            .ends()
            .iter()
            .filter(|&&d| d != dir_from)
            .collect();
        if next.len() == 0 {
            return false;
        }
        match next.iter().next().unwrap() {
            //check that target cells matches our incoming direction
            Direction::Up => {
                y = y.wrapping_add_signed(-1);
                if y >= grid.len() || !grid[y][x].ends().contains(&Direction::Down) {
                    return false;
                }
                dir_from = Direction::Down;
            }
            Direction::Right => {
                x += 1;
                if x >= grid[y].len() || !grid[y][x].ends().contains(&Direction::Left) {
                    return false;
                }
                dir_from = Direction::Left;
            }
            Direction::Down => {
                y += 1;
                if y >= grid.len() || !grid[y][x].ends().contains(&Direction::Up) {
                    return false;
                }
                dir_from = Direction::Up;
            }
            Direction::Left => {
                x = x.wrapping_add_signed(-1);
                if x >= grid[y].len() || !grid[y][x].ends().contains(&Direction::Right) {
                    return false;
                }
                dir_from = Direction::Right;
            }
        }
        if x == 0 && y == 0 {
            return i == count;
        }
    }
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
