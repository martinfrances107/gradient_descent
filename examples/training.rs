use std::fs::File;
use std::io::BufWriter;
use std::io::Write;

use gradient_descent::gradient_descent;

#[cfg(feature = "tracing")]
fn main() {
    let start_x = 0.0; // Starting point

    let max_iterations = 10_000;
    let tolerance = 1e-6;

    // Define a parabolic function with a minimum at (10,10)
    const Y: f64 = 10.0;
    const X: f64 = 10.0;
    let f = |x: f64| -> f64 { (x - X) * (x - X) + Y };

    let learning_rates = [1_f64, 0.1, 0.01, 0.001];
    for &learning_rate in &learning_rates {
        let lr_str = format!("{learning_rate}").replace('.', "_");
        let path = format!("lr{lr_str}.csv");

        let mut output = File::create(path).expect("Unable to create file");
        let mut writer = BufWriter::new(&mut output);
        writeln!(writer, "Iteration x f").expect("Unable to write header");

        let (min_x, steps) =
            gradient_descent(start_x, learning_rate, max_iterations, tolerance, f, writer);

        println!(
            "Given lr of {} - Minimum found at x = {:.6}, f(x) = {:.6} after {} iterations",
            learning_rate,
            min_x,
            f(min_x),
            steps
        );
    }
}
