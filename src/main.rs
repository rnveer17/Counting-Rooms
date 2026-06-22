use counting_rooms::scan_rooms_queue;

fn main() {
    let input = std::io::read_to_string(std::io::stdin()).unwrap();
    let mut lines = input.lines();

    let first_line = lines.next().unwrap();
    let mut dims = first_line.split_whitespace();
    let n: usize = dims.next().unwrap().parse().unwrap();
    let m: usize = dims.next().unwrap().parse().unwrap();

    let grid: Vec<Vec<char>> = lines
        .take(n)
        .map(|line| line.chars().collect())
        .collect();

    let result = scan_rooms_queue(&grid, n, m);
    println!("{}", result);
}