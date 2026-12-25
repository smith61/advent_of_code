use crate::utils::{Matrix2DBorrowed, Vector2};

fn is_square(grid: &Matrix2DBorrowed<'_, u8>, start_point: Vector2, offset: Vector2) -> bool {
    let test_offsets = [
        Vector2::new(offset.column(), offset.row()),
        Vector2::new(offset.row() + offset.column(), offset.row() - offset.column()),
        Vector2::new(offset.row(), -offset.column())
    ];

    for test_offset in test_offsets {
        let test_point = start_point + test_offset;
        if !grid.contains(test_point) {
            return false
        }

        if grid[test_point] != b'#' {
            return false
        }
    }

    true
}

pub fn part1(input: &str) -> u64 {
    let grid = Matrix2DBorrowed::from_input_lines(input);

    let mut square_count = 0;
    for start_point in grid.cell_iter() {
        if grid[start_point] != b'#' {
            continue;
        }

        let max_offset = {
            let remaining = grid.dimensions() - start_point;
            remaining.column().min(remaining.row())
        };

        for offset in 1..max_offset {
            if is_square(&grid, start_point, Vector2::new(0, offset)) {
                square_count += 1;
            }
        }
        
    }

    square_count
}

pub fn part2(input: &str) -> u64 {
    let grid = Matrix2DBorrowed::from_input_lines(input);
    let max_offset = grid.row_count().max(grid.col_count()) as isize;

    let mut square_count = 0;
    for start_point in grid.cell_iter() {
        if grid[start_point] != b'#' {
            continue;
        }

        for total_offset in 1..max_offset {
            for r_offset in 1..=total_offset {
                if is_square(&grid, start_point, Vector2::new(total_offset - r_offset, r_offset)) {
                    square_count += 1;
                }
            }
        }
    }

    square_count
}
