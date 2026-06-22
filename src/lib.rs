use std::collections::VecDeque;

// ============================================================
// Approach 1: Queue-based BFS
// ============================================================
// Uses a queue to explore each room level by level.
// Visits each floor cell once and counts connected components.
//
// Time complexity: O(n * m) | Space complexity: O(n * m)
// ============================================================
pub fn scan_rooms_queue(grid: &[Vec<char>], rows: usize, cols: usize) -> usize {
    let mut visited = vec![vec![false; cols]; rows];
    let mut rooms = 0;

    let directions = [(0, 1), (0, -1), (1, 0), (-1, 0)];

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == '.' && !visited[r][c] {
                rooms += 1;
                visited[r][c] = true;

                let mut queue = VecDeque::new();
                queue.push_back((r, c));

                while let Some((cr, cc)) = queue.pop_front() {
                    for &(dr, dc) in &directions {
                        let nr = cr as isize + dr;
                        let nc = cc as isize + dc;

                        if nr >= 0 && nr < rows as isize && nc >= 0 && nc < cols as isize {
                            let nr = nr as usize;
                            let nc = nc as usize;
                            if grid[nr][nc] == '.' && !visited[nr][nc] {
                                visited[nr][nc] = true;
                                queue.push_back((nr, nc));
                            }
                        }
                    }
                }
            }
        }
    }

    rooms
}

// ============================================================
// Approach 2: Stack-based DFS
// ============================================================
// Uses a stack to explore each room depth-first.
// Visits each floor cell once and counts connected components.
//
// Time complexity: O(n * m) | Space complexity: O(n * m)
// ============================================================
pub fn scan_rooms_stack(grid: &[Vec<char>], rows: usize, cols: usize) -> usize {
    let mut visited = vec![vec![false; cols]; rows];
    let mut rooms = 0;

    let directions = [(0, 1), (0, -1), (1, 0), (-1, 0)];

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == '.' && !visited[r][c] {
                rooms += 1;
                visited[r][c] = true;

                let mut stack = Vec::new();
                stack.push((r, c));

                while let Some((cr, cc)) = stack.pop() {
                    for &(dr, dc) in &directions {
                        let nr = cr as isize + dr;
                        let nc = cc as isize + dc;

                        if nr >= 0 && nr < rows as isize && nc >= 0 && nc < cols as isize {
                            let nr = nr as usize;
                            let nc = nc as usize;
                            if grid[nr][nc] == '.' && !visited[nr][nc] {
                                visited[nr][nc] = true;
                                stack.push((nr, nc));
                            }
                        }
                    }
                }
            }
        }
    }

    rooms
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        let grid = vec![
            "########".chars().collect(),
            "#..#...#".chars().collect(),
            "####.#.#".chars().collect(),
            "#..#...#".chars().collect(),
            "########".chars().collect(),
        ];

        assert_eq!(scan_rooms_queue(&grid, 5, 8), 3);
        assert_eq!(scan_rooms_stack(&grid, 5, 8), 3);
    }

    #[test]
    fn test_single_room() {
        let grid = vec![
            ".#.".chars().collect(),
            ".#.".chars().collect(),
            "...".chars().collect(),
        ];

        assert_eq!(scan_rooms_queue(&grid, 3, 3), 1);
    }

    #[test]
    fn test_no_rooms() {
        let grid = vec![
            "###".chars().collect(),
            "###".chars().collect(),
            "###".chars().collect(),
        ];

        assert_eq!(scan_rooms_queue(&grid, 3, 3), 0);
    }

    #[test]
    fn both_algorithms_give_same_result() {
        let grid = vec![
            "########".chars().collect(),
            "#..#...#".chars().collect(),
            "####.#.#".chars().collect(),
            "#..#...#".chars().collect(),
            "########".chars().collect(),
        ];

        let queue = scan_rooms_queue(&grid, 5, 8);
        let stack = scan_rooms_stack(&grid, 5, 8);
        assert_eq!(queue, stack);
    }
}