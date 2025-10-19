use gradient_descent::gradient_descent;

fn main() {
    let start_x = 0.0; // Starting point
    let learning_rate = 0.1; // Learning rate
    let max_iterations = 1000;
    let tolerance = 1e-6;

    // Define a parabolic function with a minimum at (10,10)
    const Y: f64 = 10.0;
    const X: f64 = 10.0;
    let f = |x: f64| -> f64 { (x - X) * (x - X) + Y };

    let (min_x, steps) = gradient_descent(start_x, learning_rate, max_iterations, tolerance, f);

    println!(
        "Minimum found at x = {:.6}, f(x) = {:.6} after {} iterations",
        min_x,
        f(min_x),
        steps
    );
}
