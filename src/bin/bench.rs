use std::time::Instant;
use std::hint::black_box;
use counting_rooms::{scan_rooms_queue, scan_rooms_stack};
use std::fs;

fn main() {
    let test_dir = "tests/inout";
    let mut test_cases = Vec::new();

    if let Ok(entries) = fs::read_dir(test_dir) {
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("in") {
                let output_file = path.with_extension("out");
                if output_file.exists() {
                    test_cases.push(path);
                }
            }
        }
    }

    if test_cases.is_empty() {
        println!("No test cases found. Run `cargo build` first.");
        return;
    }

    test_cases.sort();

    println!("{:>10} | {:>15} | {:>15} | {:>15}",
             "n*m", "Queue (ms)", "Stack (ms)", "Diff (ms)");
    println!("{:-<10}-+-{:-<15}-+-{:-<15}-+-{:-<15}", "", "", "", "");

    for input_file in &test_cases {
        let content = fs::read_to_string(input_file).unwrap();
        let mut lines = content.lines();

        let first_line = lines.next().unwrap();
        let mut dims = first_line.split_whitespace();
        let n: usize = dims.next().unwrap().parse().unwrap();
        let m: usize = dims.next().unwrap().parse().unwrap();

        let grid: Vec<Vec<char>> = lines
            .take(n)
            .map(|line| line.chars().collect())
            .collect();

        if grid.is_empty() {
            continue;
        }

        let start = Instant::now();
        let _ = black_box(scan_rooms_queue(&grid, n, m));
        let dur_queue = start.elapsed();

        let start = Instant::now();
        let _ = black_box(scan_rooms_stack(&grid, n, m));
        let dur_stack = start.elapsed();

        let queue_ms = dur_queue.as_secs_f64() * 1000.0;
        let stack_ms = dur_stack.as_secs_f64() * 1000.0;
        let diff_ms = queue_ms - stack_ms;

        println!(
            "{:>10} | {:>15.2} | {:>15.2} | {:>15.2}",
            n * m, queue_ms, stack_ms, diff_ms
        );
    }
}