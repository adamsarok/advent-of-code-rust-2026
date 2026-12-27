pub mod template;

// Use this file to add helper functions and additional modules.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: isize,
    pub y: isize,
}

impl Point {
    pub fn manhattan(self, other: Self) -> usize {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }
}

pub fn print_weights(grid: &[Vec<usize>]) {
    for row in grid {
        for &v in row {
            match v {
                usize::MAX => print!("  ."),
                _ => print!("{v:3}"),
            }
        }
        println!();
    }
    println!();
}

