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

#[derive(Clone)]
struct State {
    grid: Grid,
    last_x: usize,
    last_y: usize,
    steps: usize,
    next: (usize, usize),
    dir_from: Direction,
}

impl State {
    fn from_grid(grid: Grid) -> Self {
        let mut state = Self {
            grid,
            last_x: 0,
            last_y: 0,
            steps: 0,
            next: (0, 0),
            dir_from: Direction::Up,
        };
        state.advance();
        state
    }

    fn closed(&self) -> bool {
        self.steps > 0 && self.next == (0, 0)
    }

    fn invalid_neighbour(&self, x: usize, y: usize) -> bool {
        [(0, -1), (-1, 0), (1, 0), (0, 1)]
            .into_iter()
            .any(|(dx, dy)| {
                let nx = x.wrapping_add_signed(dx);
                let ny = y.wrapping_add_signed(dy);
                self.grid.get(ny).and_then(|row| row.get(nx)) == Some(&Cell::Empty)
                    && pipes(&self.grid, nx, ny).is_empty()
            })
    }

    fn advance(&mut self) {
        use Direction::*;
        while !self.closed() {
            let (x, y) = self.next;
            let Some(&exit) = self.grid[y][x].ends().iter().find(|&&d| d != self.dir_from) else {
                break;
            };
            self.last_x = x;
            self.last_y = y;
            self.steps += 1;
            (self.next, self.dir_from) = match exit {
                Up => ((x, y - 1), Down),
                Right => ((x + 1, y), Left),
                Down => ((x, y + 1), Up),
                Left => ((x - 1, y), Right),
            };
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
    let mut stack = vec![State::from_grid(grid)];
    let mut max = 0usize;
    while let Some(mut state) = stack.pop() {
        if state.steps > max {
            max = state.steps;
            println!("{max}/{full_loop_size}");
        }
        if state.closed() {
            if state.steps == full_loop_size {
                return Some(state.grid);
            }
            continue;
        }
        let (x, y) = state.next;
        if state.grid[y][x] != Cell::Empty {
            continue;
        }
        let next_pipes = pipes(&state.grid, x, y);
        if let [pipe] = next_pipes.as_slice() {
            state.grid[y][x] = *pipe;
            if !state.invalid_neighbour(x, y) {
                state.advance();
                stack.push(state); //short circuit without cloning
            }
            continue;
        }
        for pipe in next_pipes {
            let mut branch = state.clone();
            branch.grid[y][x] = pipe;
            if !branch.invalid_neighbour(x, y) {
                branch.advance();
                stack.push(branch);
            }
        }
    }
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
        assert_eq!(result, Some(2663193));
    }
}
